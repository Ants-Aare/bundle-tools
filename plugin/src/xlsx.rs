use crate::value;
use ciborium::Value;
use rust_xlsxwriter::{Color, DocProperties, ExcelDateTime, Format, Workbook, Worksheet};

fn excel_datetime(d: &value::DateTime) -> Result<ExcelDateTime, String> {
    let date = ExcelDateTime::from_ymd(d.year as u16, d.month, d.day).map_err(|e| e.to_string())?;
    match d.time {
        Some((h, m, s)) => date.and_hms(h as u16, m, s as f64).map_err(|e| e.to_string()),
        None => Ok(date),
    }
}

fn color(v: &str) -> Result<Color, String> {
    let hex = v.trim_start_matches('#');
    u32::from_str_radix(hex, 16).ok().filter(|_| hex.len() == 6).map(Color::RGB).ok_or_else(|| format!("colors must be like \"#ff8800\", got {v:?}"))
}

fn write_cell(ws: &mut Worksheet, row: u32, col: u16, cell: &Value, base: &Format) -> Result<(), String> {
    let err = |e: rust_xlsxwriter::XlsxError| e.to_string();
    let mut format = base.clone();
    let mut value = cell;
    let styled = cell.is_map() && value::datetime(cell).is_none();
    if styled {
        if value::get_bool(cell, "bold")? == Some(true) { format = format.set_bold(); }
        if value::get_bool(cell, "italic")? == Some(true) { format = format.set_italic(); }
        if let Some(c) = value::get_str(cell, "color")? { format = format.set_font_color(color(&c)?); }
        if let Some(c) = value::get_str(cell, "fill")? { format = format.set_background_color(color(&c)?); }
        if let Some(f) = value::get_str(cell, "number-format")? { format = format.set_num_format(f); }
        if let Some(f) = value::get_str(cell, "formula")? {
            ws.write_formula_with_format(row, col, f.as_str(), &format).map_err(err)?;
            return Ok(());
        }
        value = value::get(cell, "value").unwrap_or(&Value::Null);
    }
    match value {
        Value::Null => {}
        Value::Text(s) => { ws.write_string_with_format(row, col, s, &format).map_err(err)?; }
        Value::Integer(i) => { ws.write_number_with_format(row, col, i128::from(*i) as f64, &format).map_err(err)?; }
        Value::Float(f) => { ws.write_number_with_format(row, col, *f, &format).map_err(err)?; }
        Value::Bool(b) => { ws.write_boolean_with_format(row, col, *b, &format).map_err(err)?; }
        other => match value::datetime(other) {
            Some(d) => {
                if !styled || value::get(cell, "number-format").is_none() {
                    format = format.set_num_format(if d.time.is_some() { "yyyy-mm-dd hh:mm:ss" } else { "yyyy-mm-dd" });
                }
                ws.write_datetime_with_format(row, col, excel_datetime(&d)?, &format).map_err(err)?;
            }
            None => return Err("cells must be text, numbers, booleans, datetimes or none".into()),
        },
    }
    Ok(())
}

pub fn encode(sheets: &Value, opts: &Value) -> Result<Vec<u8>, String> {
    let err = |e: rust_xlsxwriter::XlsxError| e.to_string();
    let sheets = value::entries(sheets).ok_or("sheets must be a dictionary from sheet name to rows")?;
    let mut workbook = Workbook::new();
    let created = value::get(opts, "created").and_then(value::datetime).unwrap_or(value::DateTime { year: 1980, month: 1, day: 1, time: None });
    workbook.set_properties(&DocProperties::new().set_creation_datetime(&excel_datetime(&created)?));
    let header_format = Format::new().set_bold();
    let plain = Format::new();
    let freeze = value::get_bool(opts, "freeze-header")?.unwrap_or(true);
    let autofit = value::get_bool(opts, "autofit")?.unwrap_or(true);
    for (name, rows) in sheets {
        let name = name.as_text().ok_or("sheet names must be strings")?;
        let rows = rows.as_array().ok_or_else(|| format!("sheet `{name}`: rows must be an array"))?;
        let ws = workbook.add_worksheet();
        ws.set_name(name).map_err(err)?;
        let mut r: u32 = 0;
        let mut keys: Vec<String> = Vec::new();
        for row in rows {
            for (k, _) in value::entries(row).into_iter().flatten() {
                let k = k.as_text().unwrap_or_default().to_string();
                if !keys.contains(&k) { keys.push(k); }
            }
        }
        if !keys.is_empty() {
            for (c, k) in keys.iter().enumerate() {
                ws.write_string_with_format(0, c as u16, k, &header_format).map_err(err)?;
            }
            if freeze { ws.set_freeze_panes(1, 0).map_err(err)?; }
            r = 1;
        }
        for (i, row) in rows.iter().enumerate() {
            let cells: Vec<&Value> = match row {
                Value::Array(cells) => cells.iter().collect(),
                Value::Map(_) => keys.iter().map(|k| value::get(row, k).unwrap_or(&Value::Null)).collect(),
                _ => return Err(format!("sheet `{name}`, row {}: rows must be arrays or dictionaries", i + 1)),
            };
            for (c, cell) in cells.into_iter().enumerate() {
                write_cell(ws, r, c as u16, cell, &plain).map_err(|e| format!("sheet `{name}`, row {}: {e}", i + 1))?;
            }
            r += 1;
        }
        if autofit { ws.autofit(); }
    }
    workbook.save_to_buffer().map_err(err)
}
