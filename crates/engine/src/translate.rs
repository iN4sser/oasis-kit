//! Sends text to Google Translate. Only runs when the person presses Translate.
use crate::{Result, components};

pub fn translate(text: &str, from: &str, to: &str) -> Result<String> {
    let code = |c: &str| (2..=8).contains(&c.len()) && c.bytes().all(|b| b.is_ascii_alphabetic() || b == b'-');
    if text.trim().is_empty() {
        return Err("empty".into());
    }
    if !code(from) || !code(to) {
        return Err("option".into());
    }
    let agent = components::agent();
    let mut out = String::new();
    for part in pieces(text, 1500) {
        let mut r = agent
            .post("https://translate.googleapis.com/translate_a/single")
            .send_form([("client", "gtx"), ("sl", from), ("tl", to), ("dt", "t"), ("q", part.as_str())])
            .map_err(|_| "network")?;
        let data: serde_json::Value = r.body_mut().read_json().map_err(|_| "network")?;
        for row in data[0].as_array().ok_or("network")? {
            out += row[0].as_str().unwrap_or_default();
        }
        if part.ends_with('\n') && !out.ends_with('\n') {
            out.push('\n');
        }
    }
    Ok(out.trim_end().to_owned())
}
/// Splits long text after a line or a sentence, so meaning stays together.
fn pieces(text: &str, max: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for s in text.split_inclusive(['\n', '.', '؟', '?', '!']) {
        if out.last().unwrap().chars().count() + s.chars().count() > max && !out.last().unwrap().is_empty() {
            out.push(String::new());
        }
        for c in s.chars() {
            if out.last().unwrap().chars().count() >= max {
                out.push(String::new());
            }
            out.last_mut().unwrap().push(c);
        }
    }
    out
}
#[test]
fn long_text_is_split_without_loss() {
    let text = "جملة أولى. Second one? ".repeat(300) + &"x".repeat(4000);
    let p = pieces(&text, 1500);
    assert!(p.len() > 3 && p.iter().all(|p| p.chars().count() <= 1500));
    assert_eq!(p.concat(), text);
}
