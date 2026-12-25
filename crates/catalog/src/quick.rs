//! Text tools. They run inside the interface and never leave the computer.
use crate::{Lang, Tx, text};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::collections::{BTreeMap, HashMap, HashSet};

type Options = BTreeMap<String, String>;

/// Keeps what JavaScript's encodeURIComponent keeps.
const URL_CHARS: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-').remove(b'.').remove(b'~').remove(b'_').remove(b'!')
    .remove(b'(').remove(b')').remove(b'*').remove(b'\'');

/// Uniform random number below `n`, without modulo bias.
fn below(n: u32) -> u32 {
    assert!(n > 0);
    let limit = u32::MAX - u32::MAX % n;
    loop {
        let mut b = [0; 4];
        getrandom::getrandom(&mut b).expect("system random source");
        let x = u32::from_le_bytes(b);
        if x < limit {
            return x % n;
        }
    }
}

/// Runs one text tool. An error is a code for [`text::error`].
pub fn run(id: &str, input: &str, options: &Options, lang: Lang) -> Result<String, &'static str> {
    let opt = |k: &str| options.get(k).map(String::as_str).unwrap_or_default();
    let count = |k: &str, max: usize| {
        opt(k).parse::<f64>().ok().filter(|n| *n >= 1.).map(|n| (n as usize).min(max)).ok_or("number")
    };
    let trimmed = || input.lines().map(str::trim).filter(|s| !s.is_empty()).collect::<Vec<_>>();
    Ok(match id {
        "count" => {
            let words = input.split_whitespace().count();
            let row = |t: Tx, n: usize| format!("{}: {n}", t.get(lang));
            [
                row(Tx("Characters", "الأحرف"), input.chars().count()),
                row(Tx("Without spaces", "بدون مسافات"), input.chars().filter(|c| !c.is_whitespace()).count()),
                row(Tx("Words", "الكلمات"), words),
                row(Tx("Lines", "الأسطر"), if input.is_empty() { 0 } else { 1 + input.matches('\n').count() }),
                row(Tx("Minutes to read", "دقائق القراءة"), words.div_ceil(200)),
            ]
            .join("\n")
        }
        "case" => match opt("mode") {
            "upper" => input.to_uppercase(),
            "lower" => input.to_lowercase(),
            "sentence" => capital(input, false),
            _ => capital(input, true),
        },
        "unique" => {
            let key = |s: &str| if opt("case") == "yes" { s.to_lowercase() } else { s.to_owned() };
            let list = trimmed();
            let mut times: HashMap<String, usize> = HashMap::new();
            list.iter().for_each(|l| *times.entry(key(l)).or_default() += 1);
            let mut seen = HashSet::new();
            let keep = |l: &&str| {
                let k = key(l);
                match opt("keep") {
                    "none" => times[&k] == 1,
                    "only" => times[&k] > 1 && seen.insert(k),
                    _ => seen.insert(k),
                }
            };
            list.into_iter().filter(keep).collect::<Vec<_>>().join("\n")
        }
        "numbers" => {
            let mode = opt("mode");
            let rows = input.lines().map(|l| match mode {
                "apart" => numbers(l).join(" "),
                "each" => numbers(l).join("\n"),
                _ => l.chars().filter(|c| is_digit(*c)).collect(),
            });
            rows.filter(|r| opt("empty") == "keep" || !r.is_empty()).collect::<Vec<_>>().join("\n")
        }
        "lines" => {
            let mut l = trimmed();
            if opt("unique") == "yes" {
                let mut seen = HashSet::new();
                l.retain(|v| seen.insert(*v));
            }
            match opt("order") {
                "az" => l.sort_by_key(|s| s.to_lowercase()),
                "za" => l.sort_by_key(|s| std::cmp::Reverse(s.to_lowercase())),
                _ => {}
            }
            l.join("\n")
        }
        "tashkeel" => {
            let mut s: String = input.chars().filter(|c| !text::is_diacritic(*c)).collect();
            if opt("tatweel") == "yes" {
                s = s.replace('\u{0640}', "");
            }
            s
        }
        "digits" => input
            .chars()
            .map(|c| match (opt("to"), c) {
                ("arabic", '0'..='9') => char::from_u32(c as u32 - 0x30 + 0x660).unwrap(),
                ("western", '\u{660}'..='\u{669}') => char::from_u32(c as u32 - 0x660 + 0x30).unwrap(),
                ("western", '\u{6F0}'..='\u{6F9}') => char::from_u32(c as u32 - 0x6F0 + 0x30).unwrap(),
                _ => c,
            })
            .collect(),
        "json" => {
            serde_json::from_str::<serde::de::IgnoredAny>(input).map_err(|_| "json")?;
            json(input, opt("mode") != "minify")
        }
        "base64" => {
            if opt("mode") == "decode" {
                let raw: String = input.split_whitespace().collect();
                String::from_utf8(STANDARD.decode(raw).map_err(|_| "decode")?).map_err(|_| "decode")?
            } else {
                STANDARD.encode(input)
            }
        }
        "url" => {
            if opt("mode") == "decode" {
                percent_encoding::percent_decode_str(input).decode_utf8().map_err(|_| "decode")?.into_owned()
            } else {
                percent_encoding::utf8_percent_encode(input, URL_CHARS).to_string()
            }
        }
        "password" => {
            // Characters that look alike (l, I, O, 0, 1) are left out.
            let mut set = String::from("abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789");
            if opt("symbols") != "no" {
                set.push_str("!@#$%&*-_+=?");
            }
            let set = set.as_bytes();
            let n = count("length", 256)?;
            let one = || (0..n).map(|_| set[below(set.len() as u32) as usize] as char).collect::<String>();
            (0..count("count", 50)?).map(|_| one()).collect::<Vec<_>>().join("\n")
        }
        "uuid" => (0..count("count", 100)?).map(|_| uuid()).collect::<Vec<_>>().join("\n"),
        "draw" => {
            let mut l = trimmed();
            if l.is_empty() {
                return Err("empty");
            }
            for i in (1..l.len()).rev() {
                l.swap(i, below(i as u32 + 1) as usize);
            }
            l.truncate(count("count", 1000)?);
            l.join("\n")
        }
        "epoch" => epoch(input.trim(), lang)?,
        "units" => {
            let x = number(input)?;
            if x < 0. {
                return Err("number");
            }
            let bytes = x * power(opt("unit"));
            let row = |base: f64, names: [&str; 5]| {
                names.iter().enumerate().map(|(i, u)| format!("{} {u}", neat(bytes / base.powi(i as i32)))).collect::<Vec<_>>()
            };
            let (a, b) = (row(1000., ["B", "KB", "MB", "GB", "TB"]), row(1024., ["B", "KiB", "MiB", "GiB", "TiB"]));
            a.into_iter().chain(b.into_iter().skip(1)).collect::<Vec<_>>().join("\n")
        }
        "percent" => {
            let (x, n) = (number(input)?, opt("percent").parse::<f64>().map_err(|_| "number")?);
            let y = x * n / 100.;
            format!(
                "{}: {}\n{}: {}\n{}: {}",
                Tx("Amount", "القيمة").get(lang), neat(y),
                Tx("After discount", "بعد الخصم").get(lang), neat(x - y),
                Tx("After increase", "بعد الزيادة").get(lang), neat(x + y)
            )
        }
        "vat" => {
            let (x, r) = (number(input)?, opt("rate").parse::<f64>().map_err(|_| "number")?);
            let net = if opt("mode") == "remove" { x / (1. + r / 100.) } else { x };
            format!(
                "{}: {:.2}\n{}: {:.2}\n{}: {:.2}",
                Tx("Before VAT", "قبل الضريبة").get(lang), net,
                Tx("VAT", "الضريبة").get(lang), net * r / 100.,
                Tx("Total", "الإجمالي").get(lang), net * (1. + r / 100.)
            )
        }
        "color" => {
            let c = parse_color(input).ok_or("color")?;
            let (h, s, l) = hsl(c);
            format!("{}\nrgb({}, {}, {})\nhsl({h:.0}, {:.0}%, {:.0}%)", hex(c), c[0], c[1], c[2], s * 100., l * 100.)
        }
        _ => return Err("tool"),
    })
}

fn capital(s: &str, every_word: bool) -> String {
    let mut start = true;
    let mut out = String::with_capacity(s.len());
    for c in s.to_lowercase().chars() {
        if start && c.is_alphabetic() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        if every_word {
            // An apostrophe inside a word does not start a new one.
            if !matches!(c, '\'' | '’') {
                start = !c.is_alphanumeric();
            }
        } else if matches!(c, '.' | '!' | '?' | '\n') {
            start = true;
        } else if c.is_alphanumeric() {
            start = false;
        }
    }
    out
}

/// Changes only the space between values, so key order and long numbers stay as written.
fn json(s: &str, pretty: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut depth, mut text, mut escaped) = (0usize, false, false);
    let line = |out: &mut String, depth: usize| {
        if pretty {
            out.push('\n');
            out.push_str(&"  ".repeat(depth));
        }
    };
    for c in s.chars() {
        if text {
            out.push(c);
            text = escaped || c != '"';
            escaped = !escaped && c == '\\';
            continue;
        }
        if c.is_ascii_whitespace() {
            continue;
        }
        let opened = out.ends_with(['{', '[']);
        if matches!(c, '}' | ']') {
            depth = depth.saturating_sub(1);
            if !opened {
                line(&mut out, depth);
            }
        } else if opened {
            line(&mut out, depth);
        }
        out.push(c);
        match c {
            '"' => text = true,
            '{' | '[' => depth += 1,
            ',' => line(&mut out, depth),
            ':' if pretty => out.push(' '),
            _ => {}
        }
    }
    out
}

pub fn uuid() -> String {
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).expect("system random source");
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..])
}

fn epoch(s: &str, lang: Lang) -> Result<String, &'static str> {
    use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
    let s = &text::western(s);
    let d: DateTime<Utc> = if s.is_empty() {
        Utc::now()
    } else if let Ok(n) = s.parse::<i64>() {
        // More than ten digits can only be milliseconds.
        let ms = if s.trim_start_matches('-').len() > 10 { Some(n) } else { n.checked_mul(1000) };
        DateTime::from_timestamp_millis(ms.ok_or("date")?).ok_or("date")?
    } else if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        d.to_utc()
    } else {
        let t = s.replace('T', " ");
        let naive = NaiveDateTime::parse_from_str(&t, "%Y-%m-%d %H:%M:%S")
            .or_else(|_| NaiveDateTime::parse_from_str(&t, "%Y-%m-%d %H:%M"))
            .ok()
            .or_else(|| NaiveDate::parse_from_str(&t, "%Y-%m-%d").ok()?.and_hms_opt(0, 0, 0))
            .ok_or("date")?;
        Local.from_local_datetime(&naive).earliest().ok_or("date")?.to_utc()
    };
    Ok(format!(
        "{}: {}\n{}: {}\n{}: {}\nUTC: {}",
        Tx("Seconds", "بالثواني").get(lang), d.timestamp(),
        Tx("Milliseconds", "بالميلي ثانية").get(lang), d.timestamp_millis(),
        Tx("Local time", "التوقيت المحلي").get(lang), d.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S"),
        d.format("%Y-%m-%d %H:%M:%S")
    ))
}

fn power(unit: &str) -> f64 {
    match unit {
        "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        _ => 1.,
    }
}
pub fn number(s: &str) -> Result<f64, &'static str> {
    let s = text::western(s.trim()).replace('٫', ".").replace(['٬', ' '], "");
    // "1,234.5" groups thousands, "12,5" is a decimal comma.
    let s = if s.contains('.') || s.matches(',').count() > 1 { s.replace(',', "") } else { s.replace(',', ".") };
    s.parse::<f64>().ok().filter(|n| n.is_finite()).ok_or("number")
}
/// Up to six decimals, without trailing zeros.
fn neat(x: f64) -> String {
    let s = format!("{x:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

pub type Rgb = [u8; 3];
pub fn hex([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}
pub fn parse_color(s: &str) -> Option<Rgb> {
    let s = s.trim();
    let h = s.trim_start_matches('#');
    if h.is_ascii() && h.bytes().all(|b| b.is_ascii_hexdigit()) {
        if h.len() == 6 {
            let x = u32::from_str_radix(h, 16).ok()?;
            return Some([(x >> 16) as u8, (x >> 8) as u8, x as u8]);
        }
        if h.len() == 3 {
            let mut v = h.chars().map(|c| c.to_digit(16).unwrap() as u8 * 17);
            return Some([v.next()?, v.next()?, v.next()?]);
        }
        return None;
    }
    let inner = s.strip_prefix("rgb(")?.strip_suffix(')')?;
    inner.split(',').map(|x| x.trim().parse().ok()).collect::<Option<Vec<u8>>>()?.try_into().ok()
}
pub fn hsl(c: Rgb) -> (f64, f64, f64) {
    let [r, g, b] = c.map(|x| x as f64 / 255.);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2., max - min);
    if d == 0. {
        return (0., 0., l);
    }
    let s = d / (1. - (2. * l - 1.).abs());
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.)
    } else if max == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    (h * 60., s, l)
}
pub fn from_hsl(h: f64, s: f64, l: f64) -> Rgb {
    let a = s * l.min(1. - l);
    let f = |n: f64| {
        let k = (n + h / 30.).rem_euclid(12.);
        ((l - a * (k - 3.).min(9. - k).clamp(-1., 1.)) * 255.).round() as u8
    };
    [f(0.), f(8.), f(4.)]
}
fn luminance(c: Rgb) -> f64 {
    let f = |x: u8| {
        let y = x as f64 / 255.;
        if y <= 0.04045 { y / 12.92 } else { ((y + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
}
/// WCAG contrast ratio, from 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Western, Arabic and Persian digits.
fn is_digit(c: char) -> bool {
    matches!(c, '0'..='9' | '\u{660}'..='\u{669}' | '\u{6F0}'..='\u{6F9}')
}
/// The numbers of a line with their decimals, separators and minus signs.
fn numbers(line: &str) -> Vec<String> {
    let c: Vec<char> = line.chars().collect();
    let digit = |i: usize| c.get(i).is_some_and(|c| is_digit(*c));
    let (mut found, mut i) = (vec![], 0);
    while i < c.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        // In 2026-12-25 the line joins two numbers, in "at -5" it is a minus.
        let minus = i > 0 && matches!(c[i - 1], '-' | '\u{2212}') && (i == 1 || c[i - 2].is_whitespace());
        let start = if minus { i - 1 } else { i };
        while digit(i) || (matches!(c.get(i), Some('.' | ',' | '\u{66B}' | '\u{66C}')) && digit(i + 1)) {
            i += 1;
        }
        found.push(c[start..i].iter().collect());
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    fn go(id: &str, input: &str, o: &[(&str, &str)]) -> Result<String, &'static str> {
        run(id, input, &o.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(), Lang::En)
    }
    #[test]
    fn texts() {
        assert!(go("count", "أهلا hello\nx", &[]).unwrap().contains("Words: 3"));
        assert_eq!(go("case", "it's a DAY", &[("mode", "title")]).unwrap(), "It's A Day");
        assert_eq!(go("case", "ONE. TWO", &[("mode", "sentence")]).unwrap(), "One. Two");
        assert_eq!(go("lines", " b \n\na\nb", &[("unique", "yes"), ("order", "az")]).unwrap(), "a\nb");
        let list = "a\nB\n a \n\nb\nc";
        assert_eq!(go("unique", list, &[]).unwrap(), "a\nB\nb\nc");
        assert_eq!(go("unique", list, &[("case", "yes")]).unwrap(), "a\nB\nc");
        assert_eq!(go("unique", list, &[("keep", "none")]).unwrap(), "B\nb\nc");
        assert_eq!(go("unique", list, &[("keep", "only")]).unwrap(), "a");
        let mixed = "Ali: 050-123 4567\nno digits\nجوال ٠٥٥ x";
        assert_eq!(go("numbers", mixed, &[]).unwrap(), "0501234567\n٠٥٥");
        assert_eq!(go("numbers", mixed, &[("empty", "keep")]).unwrap(), "0501234567\n\n٠٥٥");
        assert_eq!(go("numbers", "1,250.50 SAR, -3 on 2026-12-25.", &[("mode", "apart")]).unwrap(), "1,250.50 -3 2026 12 25");
        assert_eq!(go("numbers", "a1b2", &[("mode", "each")]).unwrap(), "1\n2");
        assert_eq!(go("tashkeel", "مُحَمَّد", &[]).unwrap(), "محمد");
        assert_eq!(go("digits", "٢٠٢٦ 5", &[("to", "western")]).unwrap(), "2026 5");
        assert_eq!(go("digits", "2026", &[("to", "arabic")]).unwrap(), "٢٠٢٦");
    }
    #[test]
    fn codes() {
        assert_eq!(go("json", r#"{"b":[1,{}],"a":"x: \"{"}"#, &[]).unwrap(), "{\n  \"b\": [\n    1,\n    {}\n  ],\n  \"a\": \"x: \\\"{\"\n}");
        assert_eq!(go("json", "{ \"n\" : 12345678901234567890 }", &[("mode", "minify")]).unwrap(), "{\"n\":12345678901234567890}");
        assert_eq!(go("json", "{,}", &[]), Err("json"));
        for id in ["base64", "url"] {
            let e = go(id, "مرحبا & hi", &[]).unwrap();
            assert_eq!(go(id, &e, &[("mode", "decode")]).unwrap(), "مرحبا & hi");
        }
        assert_eq!(go("base64", "%%%", &[("mode", "decode")]), Err("decode"));
    }
    #[test]
    fn random() {
        let p = go("password", "", &[("length", "20"), ("count", "3"), ("symbols", "no")]).unwrap();
        assert!(p.lines().count() == 3 && p.lines().all(|l| l.len() == 20 && l.bytes().all(|b| b.is_ascii_alphanumeric())));
        let u = uuid();
        assert!(u.len() == 36 && u.as_bytes()[14] == b'4' && b"89ab".contains(&u.as_bytes()[19]));
        assert_eq!(go("draw", "a\nb\nc", &[("count", "2")]).unwrap().lines().count(), 2);
        assert_eq!(go("draw", " ", &[("count", "2")]), Err("empty"));
    }
    #[test]
    fn numbers() {
        assert_eq!(number("١٢٫٥"), Ok(12.5));
        assert_eq!(number("1,234.5"), Ok(1234.5));
        assert_eq!(number("12,5"), Ok(12.5));
        assert!(go("units", "1", &[("unit", "GB")]).unwrap().contains("953.674316 MiB"));
        assert!(go("percent", "200", &[("percent", "10")]).unwrap().contains("After discount: 180"));
        assert!(go("vat", "115", &[("rate", "15"), ("mode", "remove")]).unwrap().starts_with("Before VAT: 100.00\nVAT: 15.00"));
        assert!(go("epoch", "0", &[]).unwrap().contains("UTC: 1970-01-01 00:00:00"));
        assert!(go("epoch", "1700000000000", &[]).unwrap().contains("Seconds: 1700000000"));
        assert_eq!(go("epoch", "soon", &[]), Err("date"));
    }
    #[test]
    fn colors() {
        assert_eq!(parse_color("#8cf"), Some([0x88, 0xcc, 0xff]));
        assert_eq!(parse_color("rgb(1, 2,3)"), Some([1, 2, 3]));
        assert_eq!(parse_color("rgb(1,2,300)"), None);
        assert_eq!(contrast([0; 3], [255; 3]).round(), 21.);
        for c in [[12, 200, 90], [255, 0, 0], [7, 7, 7]] {
            let (h, s, l) = hsl(c);
            assert_eq!(from_hsl(h, s, l), c);
        }
    }
}
