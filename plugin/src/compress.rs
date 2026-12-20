use std::io::{Read, Write};

const FORMATS: &str = "gzip, zlib, deflate, bzip2, xz, zstd";

fn check(level: Option<i32>, min: i32, max: i32, default: i32, format: &str) -> Result<i32, String> {
    let level = level.unwrap_or(default);
    if level < min || level > max {
        return Err(format!("{format} level must be between {min} and {max}, got {level}"));
    }
    Ok(level)
}

pub fn compress(format: &str, data: &[u8], level: Option<i32>) -> Result<Vec<u8>, String> {
    let err = |e: std::io::Error| e.to_string();
    match format {
        "gzip" | "zlib" | "deflate" => {
            let level = flate2::Compression::new(check(level, 0, 9, 6, format)? as u32);
            match format {
                // No file name and modification time 0: the output only depends on the data.
                "gzip" => {
                    let mut e = flate2::GzBuilder::new().mtime(0).write(Vec::new(), level);
                    e.write_all(data).map_err(err)?;
                    e.finish().map_err(err)
                }
                "zlib" => {
                    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), level);
                    e.write_all(data).map_err(err)?;
                    e.finish().map_err(err)
                }
                _ => {
                    let mut e = flate2::write::DeflateEncoder::new(Vec::new(), level);
                    e.write_all(data).map_err(err)?;
                    e.finish().map_err(err)
                }
            }
        }
        "bzip2" => {
            let level = bzip2::Compression::new(check(level, 1, 9, 9, format)? as u32);
            let mut e = bzip2::write::BzEncoder::new(Vec::new(), level);
            e.write_all(data).map_err(err)?;
            e.finish().map_err(err)
        }
        "xz" => {
            let level = check(level, 0, 9, 6, format)? as u32;
            let mut options = lzma_rust2::XzOptions::with_preset(level);
            options.set_check_sum_type(lzma_rust2::CheckType::Crc64);
            let mut e = lzma_rust2::XzWriter::new(Vec::new(), options).map_err(err)?;
            e.write_all(data).map_err(err)?;
            e.finish().map_err(err)
        }
        "zstd" => zstd::bulk::compress(data, check(level, 1, 22, 3, format)?).map_err(err),
        other => Err(format!("unknown compression format `{other}` ({FORMATS})")),
    }
}

pub fn decompress(format: &str, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let result = match format {
        "gzip" => flate2::read::MultiGzDecoder::new(data).read_to_end(&mut out),
        "zlib" => flate2::read::ZlibDecoder::new(data).read_to_end(&mut out),
        "deflate" => flate2::read::DeflateDecoder::new(data).read_to_end(&mut out),
        "bzip2" => bzip2::read::MultiBzDecoder::new(data).read_to_end(&mut out),
        "xz" => lzma_rust2::XzReader::new(data, true).read_to_end(&mut out),
        "zstd" => zstd::stream::read::Decoder::new(data).and_then(|mut d| d.read_to_end(&mut out)),
        other => return Err(format!("unknown compression format `{other}` ({FORMATS})")),
    };
    result.map_err(|e| format!("invalid {format} data: {e}"))?;
    Ok(out)
}
