// CBOR, with Typst's encoder.

#import "../utility.typ": prepare, to-bytes

/// CBOR bytes of a value. Datetimes become dictionaries, decimals floats.
#let encode(value) = std.cbor.encode(prepare(value))

/// Reads CBOR (Typst's `cbor`).
#let decode(data) = std.cbor(to-bytes(data))
