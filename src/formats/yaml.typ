// YAML, with Typst's encoder.

#import "../utility.typ": prepare, to-bytes

/// YAML bytes of a value. Datetimes become dictionaries, decimals floats.
#let encode(value) = bytes(std.yaml.encode(prepare(value)))

/// Reads YAML (Typst's `yaml`).
#let decode(data) = std.yaml(to-bytes(data))
