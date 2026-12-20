//! vCard 4.0 (RFC 6350) and 3.0 (RFC 2426).

use crate::calendar::{escape, line};
use crate::value;
use base64::Engine;
use ciborium::Value;

fn typed(v: &Value) -> Result<Vec<(Option<String>, String)>, String> {
    let one = |v: &Value| -> Result<(Option<String>, String), String> {
        if v.is_map() {
            Ok((value::get_str(v, "type")?, value::get_str(v, "value")?.ok_or("needs a `value`")?))
        } else {
            Ok((None, value::display(v)?))
        }
    };
    match v {
        Value::Array(items) => items.iter().map(one).collect(),
        other => Ok(vec![one(other)?]),
    }
}

fn component(card: &Value, key: &str) -> Result<String, String> {
    Ok(value::get_str(card, key)?.map(|s| escape(&s)).unwrap_or_default())
}

pub fn encode(cards: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let version = value::get_str(opts, "version")?.unwrap_or_else(|| "4.0".into());
    if version != "4.0" && version != "3.0" {
        return Err("vCard version must be \"4.0\" or \"3.0\"".into());
    }
    let v4 = version == "4.0";
    let cards = cards.as_array().ok_or("contacts must be an array of dictionaries")?;
    let mut out = String::new();
    for (i, card) in cards.iter().enumerate() {
        let ctx = |e: String| format!("contact {}: {e}", i + 1);
        let full = match value::get_str(card, "name").map_err(ctx)? {
            Some(name) => name,
            None => {
                let parts: Vec<String> = ["prefix", "given", "additional", "family", "suffix"]
                    .iter()
                    .filter_map(|k| value::get_str(card, k).ok().flatten())
                    .collect();
                if parts.is_empty() { return Err(ctx("needs a `name` or `given`/`family`".into())); }
                parts.join(" ")
            }
        };
        line(&mut out, "BEGIN:VCARD");
        line(&mut out, &format!("VERSION:{version}"));
        line(&mut out, &format!("FN:{}", escape(&full)));
        let n: Vec<String> = ["family", "given", "additional", "prefix", "suffix"].iter().map(|k| component(card, k)).collect::<Result<_, _>>().map_err(ctx)?;
        line(&mut out, &format!("N:{}", n.join(";")));
        for (key, prop) in [("nickname", "NICKNAME"), ("title", "TITLE"), ("role", "ROLE"), ("note", "NOTE")] {
            if let Some(v) = value::get_str(card, key).map_err(ctx)? {
                line(&mut out, &format!("{prop}:{}", escape(&v)));
            }
        }
        if let Some(org) = value::get_str(card, "org").map_err(ctx)? {
            line(&mut out, &format!("ORG:{}", escape(&org)));
        }
        for (key, prop) in [("email", "EMAIL"), ("phone", "TEL"), ("url", "URL")] {
            if let Some(v) = value::get(card, key) {
                for (kind, val) in typed(v).map_err(|e| ctx(format!("`{key}`: {e}")))? {
                    let param = kind.map(|t| format!(";TYPE={}", t.to_lowercase())).unwrap_or_default();
                    let val = if prop == "URL" { val } else { escape(&val) };
                    line(&mut out, &format!("{prop}{param}:{val}"));
                }
            }
        }
        if let Some(addresses) = value::get(card, "address") {
            let list: Vec<&Value> = match addresses { Value::Array(a) => a.iter().collect(), other => vec![other] };
            for adr in list {
                let kind = value::get_str(adr, "type").map_err(ctx)?.map(|t| format!(";TYPE={}", t.to_lowercase())).unwrap_or_default();
                let parts: Vec<String> = ["po-box", "extended", "street", "city", "region", "postcode", "country"]
                    .iter()
                    .map(|k| component(adr, k))
                    .collect::<Result<_, _>>()
                    .map_err(ctx)?;
                line(&mut out, &format!("ADR{kind}:{}", parts.join(";")));
            }
        }
        if let Some(bday) = value::get(card, "birthday").and_then(value::datetime) {
            let date = if v4 { format!("{:04}{:02}{:02}", bday.year, bday.month, bday.day) } else { format!("{:04}-{:02}-{:02}", bday.year, bday.month, bday.day) };
            line(&mut out, &format!("BDAY:{date}"));
        }
        if let Some(cats) = value::get(card, "categories") {
            let cats: Vec<String> = typed(cats).map_err(ctx)?.into_iter().map(|(_, c)| escape(&c)).collect();
            line(&mut out, &format!("CATEGORIES:{}", cats.join(",")));
        }
        if let Some(Value::Bytes(photo)) = value::get(card, "photo") {
            let mime = value::get_str(card, "photo-type").map_err(ctx)?.unwrap_or_else(|| "image/jpeg".into());
            let data = base64::engine::general_purpose::STANDARD.encode(photo);
            if v4 {
                line(&mut out, &format!("PHOTO:data:{mime};base64,{data}"));
            } else {
                let kind = mime.rsplit('/').next().unwrap_or("jpeg").to_uppercase();
                line(&mut out, &format!("PHOTO;ENCODING=b;TYPE={kind}:{data}"));
            }
        }
        if let Some(uid) = value::get_str(card, "uid").map_err(ctx)? {
            line(&mut out, &format!("UID:{}", escape(&uid)));
        }
        line(&mut out, "END:VCARD");
    }
    Ok(out.into_bytes())
}
