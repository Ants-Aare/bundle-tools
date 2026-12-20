// tar archives. Files are a dictionary `name: data` (bytes or strings), or an
// array of `(name: .., data: ..)` dictionaries. Combine with `gzip` etc. for `.tar.gz`.

#import "../utility.typ": encode as cbor-arg, plugin, to-bytes

/// Creates a tar archive.
/// - modified: datetime of all files (none: 1970-01-01).
#let encode(files, modified: none) = plugin.tar_encode(cbor-arg(files), cbor-arg((modified: modified)))

/// The files of a tar archive, as a dictionary `name: bytes`.
#let decode(data) = cbor(plugin.tar_decode(to-bytes(data)))
