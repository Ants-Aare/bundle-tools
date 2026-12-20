// Base64.

#import "../utility.typ": plugin, to-bytes

/// Base64 text of bytes; `url: true` uses the URL-safe alphabet without padding.
#let encode(data, url: false) = str(plugin.base64_encode(to-bytes(data), bytes(if url { "true" } else { "false" })))

/// Bytes of base64 text (standard or URL-safe; whitespace is ignored).
#let decode(text) = plugin.base64_decode(to-bytes(text))
