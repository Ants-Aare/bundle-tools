use crate::value::{self, get};
use crate::Out;
use ciborium::Value;
use rusqlite::types::{Value as SqlValue, ValueRef};
use rusqlite::{params_from_iter, Connection, MAIN_DB};

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

fn sql_value(v: &Value) -> Result<SqlValue, String> {
    Ok(match v {
        Value::Null => SqlValue::Null,
        Value::Bool(b) => SqlValue::Integer(*b as i64),
        Value::Integer(i) => SqlValue::Integer(i64::try_from(*i).map_err(|_| "integer too large for SQLite")?),
        Value::Float(f) => SqlValue::Real(*f),
        Value::Text(s) => SqlValue::Text(s.clone()),
        Value::Bytes(b) => SqlValue::Blob(b.clone()),
        Value::Map(_) if get(v, "__datetime").is_some() => {
            let n = |k: &str| get(v, k).and_then(|x| x.as_integer()).map(|i| i128::from(i) as i64);
            let date = format!("{:04}-{:02}-{:02}", n("year").unwrap_or(0), n("month").unwrap_or(0), n("day").unwrap_or(0));
            SqlValue::Text(match (n("hour"), n("minute"), n("second")) {
                (Some(h), Some(m), Some(s)) => format!("{date} {h:02}:{m:02}:{s:02}"),
                _ => date,
            })
        }
        _ => return Err("SQL values must be none, booleans, numbers, strings, bytes or datetimes".into()),
    })
}

fn quote(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn run(conn: &Connection, statements: &Value) -> Result<(), String> {
    match statements {
        Value::Null => Ok(()),
        Value::Text(script) => conn.execute_batch(script).map_err(err),
        Value::Array(items) => {
            for item in items {
                match item {
                    Value::Text(script) => conn.execute_batch(script).map_err(err)?,
                    Value::Array(pair) if pair.len() == 2 => {
                        let sql = pair[0].as_text().ok_or("a statement must be (sql, params)")?;
                        let params: Vec<SqlValue> = match &pair[1] {
                            Value::Array(p) => p.iter().map(sql_value).collect::<Result<_, _>>()?,
                            other => vec![sql_value(other)?],
                        };
                        conn.execute(sql, params_from_iter(params)).map_err(|e| format!("{sql}: {e}"))?;
                    }
                    _ => return Err("statements must be strings or (sql, params) pairs".into()),
                }
            }
            Ok(())
        }
        _ => Err("statements must be a string or an array".into()),
    }
}

fn open(data: Option<&[u8]>) -> Result<Connection, String> {
    let mut conn = Connection::open_in_memory().map_err(err)?;
    if let Some(bytes) = data {
        conn.deserialize_read_exact(MAIN_DB, bytes, bytes.len(), false).map_err(|e| format!("invalid SQLite database: {e}"))?;
    }
    // Keep everything in memory: the plugin has no file system.
    conn.execute_batch("PRAGMA temp_store = MEMORY;").map_err(err)?;
    Ok(conn)
}

fn finish(mut conn: Connection) -> Out {
    conn.execute_batch("VACUUM;").map_err(err)?;
    let data = conn.serialize(MAIN_DB).map_err(err)?.to_vec();
    Ok(data)
}

pub fn encode(tables: &Value, options: &Value) -> Out {
    let conn = open(None)?;
    if let Some(size) = get(options, "page-size").and_then(|v| v.as_integer()) {
        conn.execute_batch(&format!("PRAGMA page_size = {};", i128::from(size))).map_err(err)?;
    }
    conn.execute_batch("BEGIN;").map_err(err)?;
    run(&conn, get(options, "before").unwrap_or(&Value::Null))?;
    for (name, rows) in tables.as_map().ok_or("tables must be a dictionary from table name to rows")? {
        let name = name.as_text().ok_or("table names must be strings")?;
        let rows = rows.as_array().ok_or_else(|| format!("table `{name}`: rows must be an array of dictionaries"))?;
        // Columns: the keys of all rows, in order of appearance.
        let mut columns: Vec<String> = Vec::new();
        for row in rows {
            for (k, _) in row.as_map().ok_or_else(|| format!("table `{name}`: rows must be dictionaries"))? {
                let k = k.as_text().ok_or("column names must be strings")?.to_string();
                if !columns.contains(&k) {
                    columns.push(k);
                }
            }
        }
        let exists: bool = conn
            .query_row("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?1", [name], |r| r.get::<_, i64>(0))
            .map_err(err)?
            > 0;
        if !exists {
            let types: Vec<&str> = columns
                .iter()
                .map(|c| {
                    let first = rows.iter().filter_map(|r| get(r, c)).next();
                    match first.map(sql_value) {
                        Some(Ok(SqlValue::Integer(_))) => "INTEGER",
                        Some(Ok(SqlValue::Real(_))) => "REAL",
                        Some(Ok(SqlValue::Blob(_))) => "BLOB",
                        Some(Ok(SqlValue::Text(_))) => "TEXT",
                        _ => "",
                    }
                })
                .collect();
            let defs: Vec<String> = columns.iter().zip(&types).map(|(c, t)| format!("{} {t}", quote(c)).trim_end().to_string()).collect();
            conn.execute_batch(&format!("CREATE TABLE {} ({});", quote(name), defs.join(", "))).map_err(err)?;
        }
        if columns.is_empty() {
            continue;
        }
        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({})",
            quote(name),
            columns.iter().map(|c| quote(c)).collect::<Vec<_>>().join(", "),
            (1..=columns.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", ")
        );
        let mut insert = conn.prepare(&sql).map_err(err)?;
        for (i, row) in rows.iter().enumerate() {
            let values: Vec<SqlValue> = columns
                .iter()
                .map(|c| get(row, c).map(sql_value).unwrap_or(Ok(SqlValue::Null)))
                .collect::<Result<_, _>>()
                .map_err(|e| format!("table `{name}`, row {}: {e}", i + 1))?;
            insert.execute(params_from_iter(values)).map_err(|e| format!("table `{name}`, row {}: {e}", i + 1))?;
        }
    }
    run(&conn, get(options, "after").unwrap_or(&Value::Null))?;
    conn.execute_batch("COMMIT;").map_err(err)?;
    finish(conn)
}

pub fn decode(data: &[u8]) -> Out {
    let conn = open(Some(data))?;
    let names: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY rowid")
        .map_err(err)?
        .query_map([], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut tables = Vec::new();
    for name in names {
        let mut stmt = conn.prepare(&format!("SELECT * FROM {}", quote(&name))).map_err(err)?;
        let columns: Vec<String> = stmt.column_names().into_iter().map(String::from).collect();
        let mut rows = stmt.query([]).map_err(err)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().map_err(err)? {
            let mut entries = Vec::new();
            for (i, column) in columns.iter().enumerate() {
                let value = match row.get_ref(i).map_err(err)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(n) => Value::Integer(n.into()),
                    ValueRef::Real(f) => Value::Float(f),
                    ValueRef::Text(t) => Value::Text(String::from_utf8_lossy(t).into_owned()),
                    ValueRef::Blob(b) => Value::Bytes(b.to_vec()),
                };
                entries.push((Value::Text(column.clone()), value));
            }
            out.push(Value::Map(entries));
        }
        tables.push((Value::Text(name), Value::Array(out)));
    }
    value::encode(&Value::Map(tables))
}
