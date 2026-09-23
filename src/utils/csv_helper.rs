use csv::{ReaderBuilder, WriterBuilder, StringRecord};
use serde_json::Value;
use std::io::Cursor;

pub fn parse_csv(content: &str) -> crate::error::AppResult<Vec<StringRecord>> {
    let content = content.trim_start_matches('\u{feff}');
    let mut reader = ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(Cursor::new(content));
    
    let records: Result<Vec<_>, _> = reader.records().collect();
    records.map_err(Into::into)
}

pub fn csv_to_json(content: &str) -> crate::error::AppResult<Vec<serde_json::Value>> {
    let records = parse_csv(content)?;
    if records.is_empty() {
        return Ok(vec![]);
    }
    
    let headers = records[0].clone();
    let mut results = Vec::new();
    
    for record in records.into_iter().skip(1) {
        let mut obj = serde_json::Map::new();
        for (i, header) in headers.iter().enumerate() {
            let value = record.get(i).unwrap_or("");
            obj.insert(header.to_string(), serde_json::Value::String(value.to_string()));
        }
        results.push(serde_json::Value::Object(obj));
    }
    Ok(results)
}

pub fn export_to_csv(headers: &[&str], rows: Vec<Vec<String>>) -> crate::error::AppResult<String> {
    let mut writer = WriterBuilder::new()
        .from_writer(vec![]);
    
    writer.write_record(headers)?;
    for row in rows {
        writer.write_record(&row)?;
    }
    writer.flush()?;
    let data = String::from_utf8(writer.into_inner()?)?;
    Ok(format!("\u{feff}{}", data))
}