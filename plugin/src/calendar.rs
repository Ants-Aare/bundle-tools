
use crate::value::{self, DateTime};
use ciborium::Value;
use sha1::Digest;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace("\r\n", "\\n").replace('\n', "\\n")
}

pub fn line(out: &mut String, content: &str) {
    let mut width = 0;
    for c in content.chars() {
        if width + c.len_utf8() > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += c.len_utf8();
    }
    out.push_str("\r\n");
}

fn date_value(d: &DateTime, tz: Option<&str>) -> (String, String) {
    match d.time {
        None => (";VALUE=DATE".into(), format!("{:04}{:02}{:02}", d.year, d.month, d.day)),
        Some((h, m, s)) => {
            let stamp = format!("{:04}{:02}{:02}T{:02}{:02}{:02}", d.year, d.month, d.day, h, m, s);
            match tz {
                Some("UTC") => (String::new(), stamp + "Z"),
                Some(zone) => (format!(";TZID={zone}"), stamp),
                None => (String::new(), stamp),
            }
        }
    }
}

fn text_list(v: &Value) -> Result<Vec<String>, String> {
    match v {
        Value::Array(items) => items.iter().map(value::display).collect(),
        other => Ok(vec![value::display(other)?]),
    }
}

pub fn encode(calendar: &Value) -> Result<Vec<u8>, String> {
    let tz = value::get_str(calendar, "timezone")?;
    let stamp = value::get(calendar, "stamp").and_then(value::datetime).ok_or("`stamp` must be a datetime")?;
    let (h, m, s) = stamp.time.unwrap_or((0, 0, 0));
    let dtstamp = format!("{:04}{:02}{:02}T{:02}{:02}{:02}Z", stamp.year, stamp.month, stamp.day, h, m, s);
    let mut out = String::new();
    line(&mut out, "BEGIN:VCALENDAR");
    line(&mut out, "VERSION:2.0");
    let prodid = value::get_str(calendar, "prodid")?.unwrap_or_else(|| "-//bundle-tools//Typst//EN".into());
    line(&mut out, &format!("PRODID:{}", escape(&prodid)));
    line(&mut out, "CALSCALE:GREGORIAN");
    if let Some(name) = value::get_str(calendar, "name")? {
        line(&mut out, &format!("X-WR-CALNAME:{}", escape(&name)));
    }
    if let Some(zone) = tz.as_deref().filter(|z| *z != "UTC") {
        line(&mut out, &format!("X-WR-TIMEZONE:{}", escape(zone)));
    }
    let events = value::get(calendar, "events").and_then(|e| e.as_array()).ok_or("`events` must be an array")?;
    for (i, event) in events.iter().enumerate() {
        let ctx = |e: String| format!("event {}: {e}", i + 1);
        let summary = value::get_str(event, "summary").map_err(ctx)?.ok_or_else(|| ctx("needs a `summary`".into()))?;
        let start = value::get(event, "start").and_then(value::datetime).ok_or_else(|| ctx("needs a `start` datetime".into()))?;
        let uid = match value::get_str(event, "uid").map_err(ctx)? {
            Some(uid) => uid,
            None => {
                let key = format!("{summary}\u{1f}{start:?}\u{1f}{i}");
                let hash: String = sha1::Sha1::digest(key.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
                format!("{hash}@bundle-tools")
            }
        };
        line(&mut out, "BEGIN:VEVENT");
        line(&mut out, &format!("UID:{}", escape(&uid)));
        line(&mut out, &format!("DTSTAMP:{dtstamp}"));
        let (param, val) = date_value(&start, tz.as_deref());
        line(&mut out, &format!("DTSTART{param}:{val}"));
        if let Some(end) = value::get(event, "end").and_then(value::datetime) {
            if end.time.is_some() != start.time.is_some() {
                return Err(ctx("`start` and `end` must both be dates or both have a time".into()));
            }
            let (param, val) = date_value(&end, tz.as_deref());
            line(&mut out, &format!("DTEND{param}:{val}"));
        }
        line(&mut out, &format!("SUMMARY:{}", escape(&summary)));
        for (key, prop) in [("description", "DESCRIPTION"), ("location", "LOCATION"), ("status", "STATUS")] {
            if let Some(v) = value::get_str(event, key).map_err(ctx)? {
                line(&mut out, &format!("{prop}:{}", escape(&v)));
            }
        }
        if let Some(url) = value::get_str(event, "url").map_err(ctx)? {
            line(&mut out, &format!("URL:{url}"));
        }
        if let Some(cats) = value::get(event, "categories") {
            let cats = text_list(cats).map_err(ctx)?;
            line(&mut out, &format!("CATEGORIES:{}", cats.iter().map(|c| escape(c)).collect::<Vec<_>>().join(",")));
        }
        if let Some(rule) = value::get_str(event, "rrule").map_err(ctx)? {
            line(&mut out, &format!("RRULE:{rule}"));
        }
        if let Some(minutes) = value::get_int(event, "alarm").map_err(ctx)? {
            line(&mut out, "BEGIN:VALARM");
            line(&mut out, "ACTION:DISPLAY");
            line(&mut out, &format!("DESCRIPTION:{}", escape(&summary)));
            line(&mut out, &format!("TRIGGER:-PT{minutes}M"));
            line(&mut out, "END:VALARM");
        }
        line(&mut out, "END:VEVENT");
    }
    line(&mut out, "END:VCALENDAR");
    Ok(out.into_bytes())
}
