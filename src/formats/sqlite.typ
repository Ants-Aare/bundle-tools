// SQLite databases, written and read by the real SQLite library.

#import "../utility.typ": encode as cbor-arg, plugin, to-bytes


/// Creates a database from tables.
/// - tables: dictionary from table name to rows (dictionaries). Columns are the
///   keys of the rows; their types follow the first value (INTEGER, REAL, TEXT
///   or BLOB). Datetimes are stored as ISO 8601 text, booleans as 0 and 1.
/// - before: SQL run first, e.g. `CREATE TABLE` with constraints; existing
///   tables are filled instead of created.
/// - after: SQL run after filling the tables, e.g. indexes and views.
///   Both are a string, or an array of strings and `(sql, params)` pairs.
#let encode(tables, before: none, after: none, page-size: none) = plugin.sqlite_encode(
  cbor-arg(tables),
  cbor-arg((before: before, after: after, page-size: page-size)),
)

/// All tables of a database: dictionary from table name to rows (dictionaries).
#let decode(data) = std.cbor(plugin.sqlite_decode(to-bytes(data)))
