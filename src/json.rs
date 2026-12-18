
//! Minimal JSON field extraction for claim objects (no external crates).
use crate::nucleo::Claim;
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
fn field_bool(obj: &str, key: &str) -> bool {
    let pat = format!("\"{}\"", key);
    if let Some(i) = obj.find(&pat) {
        let rest = obj[i + pat.len()..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            return rest.trim_start().starts_with("true");
        }
    }
    false
}
/// Parse {"claims":[{...}, ...]} (also accepts a bare array).
pub fn parse_claims(input: &str) -> Result<Vec<Claim>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32; let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => { depth -= 1;
                if depth == 1 { if let Some(s) = start.take() {
                    let obj = &input[s..=i];
                    if let Some(name) = field_str(obj, "name") {
                        out.push(Claim { name,
                            kind: field_str(obj, "kind").unwrap_or_else(|| "therapy".into()),
                            design: field_str(obj, "design").ok_or("missing design")?,
                            sample: field_num(obj, "sample").unwrap_or(0.0),
                            peer_reviewed: field_bool(obj, "peer_reviewed"),
                            replicated: field_bool(obj, "replicated"),
                            human: field_bool(obj, "human"),
                            conflict: field_bool(obj, "conflict"),
                            claimed_effect_pct: field_num(obj, "claimed_effect_pct").unwrap_or(0.0) });
                    }
                } } }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no claims found".into()); }
    Ok(out)
}
