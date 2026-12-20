// zip archives. Files are a dictionary `name: data` (bytes or strings), or an
// array of `(name: .., data: ..)` dictionaries.

#import "../utility.typ": encode as cbor-arg, plugin, to-bytes

/// Creates a zip archive.
/// - compression: "deflate" (default) or "stored".
/// - level: deflate level 0–9 (auto: 6).
/// - modified: datetime of all files (none: 1980-01-01, so the archive only depends on its files).
#let encode(files, compression: "deflate", level: auto, modified: none) = plugin.zip_encode(
  cbor-arg(files),
  cbor-arg((compression: compression, level: if level == auto { none } else { level }, modified: modified)),
)

/// The files of a zip archive, as a dictionary `name: bytes`.
#let decode(data) = cbor(plugin.zip_decode(to-bytes(data)))
