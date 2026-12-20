// bzip2 compression.

#import "../utility.typ": level-arg, plugin, to-bytes

/// Compresses bytes (or a string). `level`: 1–9, default 9.
#let encode(data, level: auto) = plugin.compress(bytes("bzip2"), to-bytes(data), level-arg(level))

/// Decompresses bytes.
#let decode(data) = plugin.decompress(bytes("bzip2"), to-bytes(data))
