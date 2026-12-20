// JSON, with Typst's encoder.

#import "../utility.typ": prepare, to-bytes

/// JSON bytes of a value. Datetimes become dictionaries, decimals floats.
#let encode(value, pretty: true) = bytes(std.json.encode(prepare(value), pretty: pretty))

/// Reads JSON (Typst's `json`).
#let decode(data) = std.json(to-bytes(data))
