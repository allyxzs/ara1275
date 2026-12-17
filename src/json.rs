//! Minimal JSON helpers (no external crates).
use crate::nucleo::{Item, Result_, Track};
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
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
pub fn parse_tracks(input: &str) -> Result<Vec<Track>, String> {
    let mut out = Vec::new(); let mut depth = 0i32; let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => { depth -= 1;
                if depth == 1 { if let Some(s) = start.take() {
                    let obj = &input[s..=i];
                    if let Some(team) = field_str(obj, "team") {
                        out.push(Track { team,
                            course: field_str(obj, "course").ok_or("missing course")?,
                            enrolled: field_num(obj, "enrolled").ok_or("missing enrolled")?,
                            completed: field_num(obj, "completed").ok_or("missing completed")?,
                            hours: field_num(obj, "hours").ok_or("missing hours")?,
                            due_days: field_num(obj, "due_days").ok_or("missing due_days")? });
                    } } } }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no tracks found".into()); }
    Ok(out)
}
fn num(v: f64) -> String { if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{:.1}", v) } }
pub fn result_json(r: &Result_) -> String {
    let items: Vec<String> = r.items.iter().map(|it: &Item| format!(
        "{{\"name\":\"{}\",\"detail\":\"{}\",\"score\":{},\"status\":\"{}\"}}",
        escape(&it.name), escape(&it.detail), num(it.score), it.status)).collect();
    format!("{{\"agent\":\"ara1275\",\"summary\":{{\"m1\":{},\"m2\":{},\"m3\":{},\"m4\":{}}},\"items\":[{}]}}",
        num(r.m1), num(r.m2), num(r.m3), num(r.m4), items.join(","))
}
