// CSV.

#import "../utility.typ": encode as cbor-arg, plugin, to-bytes

/// CSV from rows.
/// - rows: array of arrays, or of dictionaries (their keys become the columns).
/// - header: auto (the keys of dictionary rows), an array of names, or false.
/// - line-ending: "\n" or "\r\n".
/// - bom: start with a UTF-8 byte order mark (helps Excel detect UTF-8).
#let encode(rows, delimiter: ",", header: auto, line-ending: "\n", bom: false) = plugin.csv_encode(
  cbor-arg(rows),
  cbor-arg((delimiter: delimiter, header: if header == auto { none } else { header }, line-ending: line-ending, bom: bom)),
)

/// Reads CSV (Typst's `csv`).
#let decode(data, ..args) = std.csv(to-bytes(data), ..args)
