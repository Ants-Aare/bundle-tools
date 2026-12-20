use crate::value::{self, DateTime};
use ciborium::Value;
use std::io::{Cursor, Read, Write};

fn files(v: &Value) -> Result<Vec<(String, Vec<u8>)>, String> {
    match v {
        Value::Map(entries) => entries
            .iter()
            .map(|(k, v)| Ok((k.as_text().ok_or("file names must be strings")?.to_string(), value::file_data(v)?)))
            .collect(),
        Value::Array(items) => items
            .iter()
            .map(|item| {
                let name = value::get_str(item, "name")?.ok_or("each file needs a `name`")?;
                let data = value::get(item, "data").ok_or_else(|| format!("file `{name}` needs `data`"))?;
                Ok((name, value::file_data(data)?))
            })
            .collect(),
        _ => Err("files must be a dictionary (name: data) or an array of (name: .., data: ..)".into()),
    }
}

pub fn unix_time(d: &DateTime) -> i64 {
    let (y, m) = if d.month <= 2 { (d.year as i64 - 1, d.month as i64 + 9) } else { (d.year as i64, d.month as i64 - 3) };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d.day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let (h, mi, s) = d.time.unwrap_or((0, 0, 0));
    days * 86400 + h as i64 * 3600 + mi as i64 * 60 + s as i64
}

fn to_map(files: Vec<(String, Vec<u8>)>) -> Result<Vec<u8>, String> {
    value::encode(&Value::Map(files.into_iter().map(|(n, d)| (Value::Text(n), Value::Bytes(d))).collect()))
}

pub fn zip_encode(files_value: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let method = match value::get_str(opts, "compression")?.as_deref().unwrap_or("deflate") {
        "deflate" => zip::CompressionMethod::Deflated,
        "stored" => zip::CompressionMethod::Stored,
        other => return Err(format!("zip compression must be \"deflate\" or \"stored\", got \"{other}\"")),
    };
    let modified = match value::get(opts, "modified").and_then(value::datetime) {
        Some(d) => {
            let (h, m, s) = d.time.unwrap_or((0, 0, 0));
            zip::DateTime::from_date_and_time(d.year as u16, d.month, d.day, h, m, s)
                .map_err(|_| "zip can only store dates from 1980 to 2107")?
        }
        None => zip::DateTime::DEFAULT,
    };
    let mut options = zip::write::SimpleFileOptions::default()
        .compression_method(method)
        .last_modified_time(modified)
        .unix_permissions(0o644);
    if let Some(level) = value::get_int(opts, "level")? {
        if !(0..=9).contains(&level) {
            return Err(format!("zip level must be between 0 and 9, got {level}"));
        }
        options = options.compression_level(Some(level));
    }
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files(files_value)? {
        writer.start_file(name, options).map_err(|e| e.to_string())?;
        writer.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(writer.finish().map_err(|e| e.to_string())?.into_inner())
}

pub fn zip_decode(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| format!("invalid zip: {e}"))?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if file.is_dir() {
            continue;
        }
        let mut content = Vec::new();
        file.read_to_end(&mut content).map_err(|e| e.to_string())?;
        let name = file.name().map_err(|e| e.to_string())?.into_owned();
        files.push((name, content));
    }
    to_map(files)
}

pub fn tar_encode(files_value: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let mtime = value::get(opts, "modified").and_then(value::datetime).map(|d| unix_time(&d)).unwrap_or(0);
    let mut builder = tar::Builder::new(Vec::new());
    builder.mode(tar::HeaderMode::Deterministic);
    for (name, data) in files(files_value)? {
        let mut header = tar::Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_mtime(mtime.max(0) as u64);
        header.set_entry_type(tar::EntryType::Regular);
        builder.append_data(&mut header, &name, data.as_slice()).map_err(|e| format!("{name}: {e}"))?;
    }
    builder.into_inner().map_err(|e| e.to_string())
}

pub fn tar_decode(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut archive = tar::Archive::new(data);
    let mut files = Vec::new();
    for entry in archive.entries().map_err(|e| format!("invalid tar: {e}"))? {
        let mut entry = entry.map_err(|e| format!("invalid tar: {e}"))?;
        if entry.header().entry_type() != tar::EntryType::Regular {
            continue;
        }
        let name = entry.path().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
        let mut content = Vec::new();
        entry.read_to_end(&mut content).map_err(|e| e.to_string())?;
        files.push((name, content));
    }
    to_map(files)
}
