use ciborium::Value;

pub fn decode(data: &[u8]) -> Result<Value, String> {
    ciborium::from_reader(data).map_err(|e| format!("invalid argument: {e}"))
}

pub fn get<'a>(map: &'a Value, key: &str) -> Option<&'a Value> {
    match map {
        Value::Map(entries) => entries.iter().find(|(k, _)| k.as_text() == Some(key)).map(|(_, v)| v).filter(|v| !v.is_null()),
        _ => None,
    }
}

pub fn get_str(map: &Value, key: &str) -> Result<Option<String>, String> {
    match get(map, key) {
        None => Ok(None),
        Some(v) => display(v).map(Some).map_err(|_| format!("`{key}` must be text")),
    }
}

pub fn get_int(map: &Value, key: &str) -> Result<Option<i64>, String> {
    match get(map, key) {
        None => Ok(None),
        Some(Value::Integer(i)) => i64::try_from(*i).map(Some).map_err(|_| format!("`{key}` is too large")),
        Some(_) => Err(format!("`{key}` must be an integer")),
    }
}

pub fn get_bool(map: &Value, key: &str) -> Result<Option<bool>, String> {
    match get(map, key) {
        None => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(format!("`{key}` must be true or false")),
    }
}

pub fn entries(v: &Value) -> Option<&Vec<(Value, Value)>> {
    match v {
        Value::Map(m) => Some(m),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DateTime {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub time: Option<(u8, u8, u8)>,
}

pub fn datetime(v: &Value) -> Option<DateTime> {
    if get(v, "__datetime").is_none() {
        return None;
    }
    let num = |k: &str| match get(v, k) {
        Some(Value::Integer(i)) => i64::try_from(*i).ok(),
        _ => None,
    };
    let (year, month, day) = (num("year")?, num("month")?, num("day")?);
    let time = match (num("hour"), num("minute"), num("second")) {
        (Some(h), Some(m), Some(s)) => Some((h as u8, m as u8, s as u8)),
        _ => None,
    };
    Some(DateTime { year: year as i32, month: month as u8, day: day as u8, time })
}

pub fn display(v: &Value) -> Result<String, String> {
    Ok(match v {
        Value::Text(s) => s.clone(),
        Value::Integer(i) => i128::from(*i).to_string(),
        Value::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 { format!("{f:.1}") } else { f.to_string() }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => match datetime(other) {
            Some(d) => match d.time {
                Some((h, m, s)) => format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", d.year, d.month, d.day, h, m, s),
                None => format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
            },
            None => return Err("expected text, a number, a boolean or a datetime".into()),
        },
    })
}

pub fn file_data(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Bytes(b) => Ok(b.clone()),
        Value::Text(s) => Ok(s.clone().into_bytes()),
        _ => Err("file contents must be bytes or a string".into()),
    }
}

pub fn encode(v: &Value) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    ciborium::into_writer(v, &mut out).map_err(|e| e.to_string())?;
    Ok(out)
}
