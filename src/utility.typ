#let plugin = plugin("plugin.wasm")

/// Bytes of data given as bytes or a string.
#let to-bytes(data, name: "data") = {
  if type(data) == bytes { return data }
  if type(data) == str { return bytes(data) }
  panic("`" + name + "` must be bytes or a string, got " + str(type(data)))
}

/// Converts a Typst value into plain data the plugin can read: datetimes become
/// tagged dictionaries, decimals floats
#let prepare(value) = {
  let t = type(value)
  if t == dictionary { return value.pairs().map(((k, v)) => (k, prepare(v))).to-dict() }
  if t == array { return value.map(prepare) }
  if t == datetime {
    return (
      __datetime: true,
      year: value.year(),
      month: value.month(),
      day: value.day(),
      hour: value.hour(),
      minute: value.minute(),
      second: value.second(),
    )
  }
  if t == decimal { return float(value) }
  if t in (str, int, float, bool, bytes) or value == none { return value }
  if t == content {
    panic("content cannot be written to a file; convert it to a string first, e.g. with `str`")
  }
  panic("cannot write a value of type " + str(t) + " to a file")
}

#let encode(value) = cbor.encode(prepare(value))

#let level-arg(value, name: "level") = {
  if value == auto { return bytes("") }
  assert(type(value) == int, message: "`" + name + "` must be an integer or auto")
  bytes(str(value))
}
