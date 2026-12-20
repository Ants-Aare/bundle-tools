use crate::value;
use ciborium::Value;
use quick_xml::escape::escape;

fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_alphabetic() || c == '_' || c == ':')
        && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.'))
}

fn write(node: &Value, out: &mut String, indent: Option<usize>, depth: usize, parent_ns: Option<&str>) -> Result<(), String> {
    match node {
        Value::Text(text) => out.push_str(&escape(text.as_str())),
        Value::Map(_) => {
            let tag = value::get_str(node, "tag")?.ok_or("an element needs a `tag`")?;
            if !valid_name(&tag) {
                return Err(format!("invalid element name `{tag}`"));
            }
            out.push('<');
            out.push_str(&tag);
            let ns = value::get_str(node, "namespace")?;
            if ns.as_deref() != parent_ns {
                out.push_str(&format!(" xmlns=\"{}\"", escape(ns.as_deref().unwrap_or(""))));
            }
            for (k, v) in value::get(node, "attrs").and_then(value::entries).into_iter().flatten() {
                let name = k.as_text().ok_or("attribute names must be strings")?;
                if !valid_name(name) {
                    return Err(format!("invalid attribute name `{name}`"));
                }
                out.push_str(&format!(" {name}=\"{}\"", escape(value::display(v)?.as_str())));
            }
            let children = match value::get(node, "children") {
                Some(Value::Array(c)) => c.as_slice(),
                Some(_) => return Err(format!("`children` of <{tag}> must be an array")),
                None => &[],
            };
            if children.is_empty() {
                out.push_str("/>");
                return Ok(());
            }
            out.push('>');
            let pretty = indent.filter(|_| children.iter().all(|c| !matches!(c, Value::Text(t) if !t.trim().is_empty())));
            for child in children {
                if matches!(child, Value::Text(t) if pretty.is_some() && t.trim().is_empty()) {
                    continue;
                }
                if let Some(n) = pretty {
                    out.push('\n');
                    out.push_str(&" ".repeat(n * (depth + 1)));
                }
                write(child, out, indent, depth + 1, ns.as_deref())?;
            }
            if let Some(n) = pretty {
                out.push('\n');
                out.push_str(&" ".repeat(n * depth));
            }
            out.push_str(&format!("</{tag}>"));
        }
        _ => return Err("XML nodes must be strings or dictionaries with a `tag`".into()),
    }
    Ok(())
}

pub fn encode(nodes: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let indent = value::get_int(opts, "indent")?.map(|n| n.max(0) as usize);
    let nodes: Vec<Value> = match nodes {
        Value::Array(n) => n.clone(),
        other => vec![other.clone()],
    };
    let mut out = String::new();
    if value::get_bool(opts, "declaration")?.unwrap_or(true) {
        out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }
    for node in &nodes {
        if matches!(node, Value::Text(t) if t.trim().is_empty()) {
            continue;
        }
        write(node, &mut out, indent, 0, None)?;
        out.push('\n');
    }
    Ok(out.into_bytes())
}
