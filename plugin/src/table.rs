use crate::value;
use ciborium::Value;

pub fn csv_encode(rows: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let rows = rows.as_array().ok_or("rows must be an array")?;
    let delimiter = value::get_str(opts, "delimiter")?.unwrap_or_else(|| ",".into());
    if delimiter.len() != 1 {
        return Err("the delimiter must be a single ASCII character".into());
    }
    let terminator = match value::get_str(opts, "line-ending")?.as_deref().unwrap_or("\n") {
        "\n" => csv::Terminator::Any(b'\n'),
        "\r\n" => csv::Terminator::CRLF,
        other => return Err(format!("line-ending must be \"\\n\" or \"\\r\\n\", got {other:?}")),
    };
    let mut writer = csv::WriterBuilder::new()
        .delimiter(delimiter.as_bytes()[0])
        .terminator(terminator)
        .flexible(true)
        .from_writer(Vec::new());

    let dict_rows = rows.iter().any(|r| r.is_map());
    let header: Option<Vec<String>> = match value::get(opts, "header") {
        Some(Value::Array(names)) => Some(names.iter().map(value::display).collect::<Result<_, _>>()?),
        _ if dict_rows => {
            let mut keys: Vec<String> = Vec::new();
            for row in rows {
                for (k, _) in value::entries(row).into_iter().flatten() {
                    let k = k.as_text().unwrap_or_default().to_string();
                    if !keys.contains(&k) {
                        keys.push(k);
                    }
                }
            }
            Some(keys)
        }
        _ => None,
    };
    if let Some(names) = header.as_ref().filter(|_| value::get_bool(opts, "header").ok().flatten() != Some(false)) {
        writer.write_record(names).map_err(|e| e.to_string())?;
    }
    for (i, row) in rows.iter().enumerate() {
        let cells: Vec<String> = match row {
            Value::Array(cells) => cells.iter().map(value::display).collect::<Result<_, _>>(),
            Value::Map(_) => {
                let names = header.as_ref().ok_or("dictionary rows need a header")?;
                names.iter().map(|n| value::get(row, n).map(value::display).unwrap_or(Ok(String::new()))).collect()
            }
            _ => Err("each row must be an array or a dictionary".into()),
        }
        .map_err(|e| format!("row {}: {e}", i + 1))?;
        writer.write_record(&cells).map_err(|e| e.to_string())?;
    }
    let mut out = writer.into_inner().map_err(|e| e.to_string())?;
    if value::get_bool(opts, "bom")? == Some(true) {
        out.splice(0..0, [0xEF, 0xBB, 0xBF]);
    }
    Ok(out)
}
