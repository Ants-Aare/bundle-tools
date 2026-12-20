// Hashes of bytes (or strings). Digests are lowercase hex text.

#import "../utility.typ": plugin, to-bytes

#let _digest(name, data) = str(plugin.hex_encode(plugin.digest(bytes(name), to-bytes(data))))

/// SHA-256 digest.
#let sha256(data) = _digest("sha256", data)
/// SHA-512 digest.
#let sha512(data) = _digest("sha512", data)
/// SHA-1 digest (not for security).
#let sha1(data) = _digest("sha1", data)
/// MD5 digest (not for security).
#let md5(data) = _digest("md5", data)
/// CRC-32 checksum as an integer.
#let crc32(data) = int.from-bytes(plugin.digest(bytes("crc32"), to-bytes(data)), endian: "big", signed: false)
