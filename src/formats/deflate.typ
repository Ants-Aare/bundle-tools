// deflate compression.

#import "../utility.typ": level-arg, plugin, to-bytes

/// Compresses bytes (or a string). `level`: 0–9, default 6.
#let encode(data, level: auto) = plugin.compress(bytes("deflate"), to-bytes(data), level-arg(level))

/// Decompresses bytes.
#let decode(data) = plugin.decompress(bytes("deflate"), to-bytes(data))
