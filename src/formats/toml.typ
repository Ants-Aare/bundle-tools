// TOML, with Typst's encoder.

#import "../utility.typ": prepare, to-bytes

/// TOML bytes of a value. Datetimes become dictionaries, decimals floats.
#let encode(value, pretty: true) = bytes(std.toml.encode(prepare(value), pretty: pretty))

/// Reads TOML (Typst's `toml`).
#let decode(data) = std.toml(to-bytes(data))
