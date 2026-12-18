//! Minimal JSON helpers (no external crates).
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
pub fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => { if let Some(n) = chars.next() { out.push(n); } }
            _ => out.push(c),
        }
    }
    None
}
pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
/// Objects nested one level inside the top-level object/array.
pub fn nested_objects(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut prev = ' ';
    for (i, c) in input.char_indices() {
        if in_str {
            if c == '"' && prev != '\\' { in_str = false; }
        } else {
            match c {
                '"' => in_str = true,
                '{' => { if depth == 1 { start = Some(i); } depth += 1; }
                '}' => { depth -= 1; if depth == 1 { if let Some(s) = start.take() { out.push(input[s..=i].to_string()); } } }
                _ => {}
            }
        }
        prev = c;
    }
    out
}

use crate::nucleo::{search, Summary};
pub fn parse_input(input: &str) -> Result<Summary, String> {
    let query = field_str(input, "query").unwrap_or_default();
    let lang = field_str(input, "lang").unwrap_or_default();
    Ok(search(&query, &lang))
}
