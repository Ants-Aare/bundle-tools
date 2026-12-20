use wasm_minimal_protocol::*;

mod archive;
mod calendar;
mod compress;
mod contacts;
mod sqlite;
mod table;
mod value;
mod xlsx;
mod xml;

initiate_protocol!();

pub(crate) type Out = Result<Vec<u8>, String>;

fn text(arg: &[u8], name: &str) -> Result<String, String> {
    String::from_utf8(arg.to_vec()).map_err(|_| format!("`{name}` must be valid UTF-8"))
}

// --- Compression --------------------------------------------------------------

#[wasm_func]
pub fn compress(format: &[u8], data: &[u8], level: &[u8]) -> Out {
    let level = text(level, "level")?;
    let level = if level.is_empty() { None } else { Some(level.parse::<i32>().map_err(|_| "`level` must be an integer")?) };
    compress::compress(&text(format, "format")?, data, level)
}

#[wasm_func]
pub fn decompress(format: &[u8], data: &[u8]) -> Out {
    compress::decompress(&text(format, "format")?, data)
}

// --- Archives -----------------------------------------------------------------

#[wasm_func]
pub fn zip_encode(files: &[u8], options: &[u8]) -> Out {
    archive::zip_encode(&value::decode(files)?, &value::decode(options)?)
}

#[wasm_func]
pub fn zip_decode(data: &[u8]) -> Out {
    archive::zip_decode(data)
}

#[wasm_func]
pub fn tar_encode(files: &[u8], options: &[u8]) -> Out {
    archive::tar_encode(&value::decode(files)?, &value::decode(options)?)
}

#[wasm_func]
pub fn tar_decode(data: &[u8]) -> Out {
    archive::tar_decode(data)
}

// --- Data formats -------------------------------------------------------------

#[wasm_func]
pub fn csv_encode(rows: &[u8], options: &[u8]) -> Out {
    table::csv_encode(&value::decode(rows)?, &value::decode(options)?)
}

#[wasm_func]
pub fn xml_encode(nodes: &[u8], options: &[u8]) -> Out {
    xml::encode(&value::decode(nodes)?, &value::decode(options)?)
}

#[wasm_func]
pub fn xlsx_encode(sheets: &[u8], options: &[u8]) -> Out {
    xlsx::encode(&value::decode(sheets)?, &value::decode(options)?)
}

#[wasm_func]
pub fn ics_encode(calendar: &[u8]) -> Out {
    calendar::encode(&value::decode(calendar)?)
}

#[wasm_func]
pub fn vcard_encode(cards: &[u8], options: &[u8]) -> Out {
    contacts::encode(&value::decode(cards)?, &value::decode(options)?)
}

// --- SQLite -------------------------------------------------------------------

#[wasm_func]
pub fn sqlite_encode(tables: &[u8], options: &[u8]) -> Out {
    sqlite::encode(&value::decode(tables)?, &value::decode(options)?)
}

#[wasm_func]
pub fn sqlite_decode(data: &[u8]) -> Out {
    sqlite::decode(data)
}

// --- Hashes and encodings -----------------------------------------------------

#[wasm_func]
pub fn digest(algorithm: &[u8], data: &[u8]) -> Out {
    use sha2::Digest;
    Ok(match text(algorithm, "algorithm")?.as_str() {
        "sha256" => sha2::Sha256::digest(data).to_vec(),
        "sha512" => sha2::Sha512::digest(data).to_vec(),
        "sha1" => sha1::Sha1::digest(data).to_vec(),
        "md5" => md5::Md5::digest(data).to_vec(),
        "crc32" => crc32fast::hash(data).to_be_bytes().to_vec(),
        other => return Err(format!("unknown hash algorithm `{other}` (sha256, sha512, sha1, md5, crc32)")),
    })
}

#[wasm_func]
pub fn base64_encode(data: &[u8], url: &[u8]) -> Out {
    use base64::Engine;
    let engine = if url == b"true" { base64::engine::general_purpose::URL_SAFE_NO_PAD } else { base64::engine::general_purpose::STANDARD };
    Ok(engine.encode(data).into_bytes())
}

#[wasm_func]
pub fn base64_decode(data: &[u8]) -> Out {
    use base64::Engine;
    let cleaned: Vec<u8> = data.iter().copied().filter(|b| !b.is_ascii_whitespace()).collect();
    let url = cleaned.iter().any(|b| *b == b'-' || *b == b'_');
    let engine = if url { base64::engine::general_purpose::URL_SAFE_NO_PAD } else { base64::engine::general_purpose::STANDARD };
    let trimmed: Vec<u8> = if url { cleaned.into_iter().filter(|b| *b != b'=').collect() } else { cleaned };
    engine.decode(trimmed).map_err(|e| format!("invalid base64: {e}"))
}

#[wasm_func]
pub fn hex_encode(data: &[u8]) -> Out {
    Ok(data.iter().map(|b| format!("{b:02x}")).collect::<String>().into_bytes())
}

#[wasm_func]
pub fn hex_decode(data: &[u8]) -> Out {
    let text: Vec<u8> = data.iter().copied().filter(|b| !b.is_ascii_whitespace()).collect();
    if text.len() % 2 != 0 {
        return Err("hex text must have an even number of digits".into());
    }
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8).ok_or_else(|| format!("invalid hex digit `{}`", c as char));
    text.chunks(2).map(|p| Ok(digit(p[0])? * 16 + digit(p[1])?)).collect()
}
