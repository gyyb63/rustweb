pub fn clean_text(text: &str) -> String {
    text.trim()
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\r' || *c == '\t')
        .collect::<String>()
        .replace('<', "<")
        .replace('>', ">")
        .replace('"', """)
        .replace('\'', "'")
        .replace('&', "&")
}

pub fn clean_text_len(text: &str, max_len: usize) -> String {
    let cleaned = clean_text(text);
    if cleaned.len() > max_len {
        cleaned[..max_len].to_string()
    } else {
        cleaned
    }
}

pub fn is_safe_text(text: &str) -> bool {
    !text.contains('<') && !text.contains('>') && !text.contains("script")
}