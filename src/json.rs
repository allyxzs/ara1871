//! Minimal flat-JSON number extraction (std only).

pub fn extract_number(body: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let start = body.find(&pat)? + pat.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .unwrap_or(rest.len());
    if end == 0 { return None; }
    rest[..end].parse::<f64>().ok()
}

pub fn values_from_json(body: &str, keys: &[&str]) -> Result<Vec<f64>, String> {
    keys.iter().map(|k| extract_number(body, k)
        .ok_or_else(|| format!("missing_or_invalid:{}", k))).collect()
}
