// Hexadecimal text.

#import "../utility.typ": plugin, to-bytes

/// Lowercase hex text of bytes.
#let encode(data) = str(plugin.hex_encode(to-bytes(data)))

/// Bytes of hex text.
#let decode(text) = plugin.hex_decode(to-bytes(text))
