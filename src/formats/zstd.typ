// zstd compression.

#import "../utility.typ": level-arg, plugin, to-bytes

/// Compresses bytes (or a string). `level`: 1–22, default 3.
#let encode(data, level: auto) = plugin.compress(bytes("zstd"), to-bytes(data), level-arg(level))

/// Decompresses bytes.
#let decode(data) = plugin.decompress(bytes("zstd"), to-bytes(data))
