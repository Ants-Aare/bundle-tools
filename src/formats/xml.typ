// XML

#import "../utility.typ": encode as cbor-arg, plugin, to-bytes

/// XML from nodes.
/// - declaration: start with `<?xml version="1.0" encoding="UTF-8"?>`.
/// - indent: none, or the number of spaces to indent elements that contain no text.
#let encode(nodes, declaration: true, indent: none) = plugin.xml_encode(
  cbor-arg(nodes),
  cbor-arg((declaration: declaration, indent: indent)),
)

/// Reads XML (Typst's `xml`).
#let decode(data) = std.xml(to-bytes(data))
