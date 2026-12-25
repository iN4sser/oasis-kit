//! Writes docs/en/tools.md and docs/ar/tools.md from the tool list.
//! Run from the top folder: cargo run -p oasis-catalog --example tools_doc
use oasis_catalog::{Category, Field, Lang, TOOLS, Tx};
use std::fmt::Write;

fn page(lang: Lang) -> String {
    let t = |x: Tx| x.get(lang);
    let mut s = String::new();
    let rtl = lang == Lang::Ar;
    let head = Tx("All tools", "كل الأدوات");
    let intro = Tx(
        "Every tool in Oasis Kit, with its options and steps. The name in `code` is for the [command line](cli.md). This page is generated from the app itself.",
        "كل أدوات Oasis Kit مع خياراتها وخطواتها. الاسم المكتوب كرمز مخصص لـ[سطر الأوامر](cli.md). هذه الصفحة تُنشأ من البرنامج نفسه.",
    );
    if rtl {
        s += "<div dir=\"rtl\">\n\n";
    }
    let _ = writeln!(s, "# {}\n\n{}\n", t(head), t(intro));
    for c in Category::ALL {
        let _ = writeln!(s, "- [{}](#{})", t(c.name()), c.slug());
    }
    for c in Category::ALL {
        let _ = writeln!(s, "\n<a id=\"{}\"></a>\n\n## {}", c.slug(), t(c.name()));
        for tool in TOOLS.iter().filter(|x| x.category == c) {
            let _ = writeln!(s, "\n### {}\n\n{}. `{}`\n", t(tool.name), t(tool.about), tool.id);
            for (i, step) in tool.steps.iter().enumerate() {
                let _ = writeln!(s, "{}. {}", i + 1, t(*step));
            }
            if tool.id == "optimizer" {
                optimizer(&mut s, lang);
            }
            if !tool.fields.is_empty() {
                let _ = writeln!(s, "\n| {} | {} | {} |\n| --- | --- | --- |", t(Tx("Option", "الخيار")), t(Tx("Values", "القيم")), t(Tx("Command line", "سطر الأوامر")));
                for f in tool.fields {
                    let _ = match f {
                        Field::Choice { key, label, options, .. } => {
                            writeln!(s, "| {} | {} | `{key}` |", t(*label), options.iter().map(|o| t(o.1)).collect::<Vec<_>>().join(if rtl { "، " } else { ", " }))
                        }
                        Field::Number { key, label, min, max, unit, .. } => {
                            writeln!(s, "| {} | {min} {} {max} {unit} | `{key}` |", t(*label), t(Tx("to", "إلى")))
                        }
                    };
                }
            }
            if !tool.needs.is_empty() {
                let list: Vec<_> = tool.needs.iter().map(|n| n.name()).collect();
                let _ = writeln!(s, "\n{} {}.", t(Tx("Needs", "تحتاج إلى")), list.join(t(Tx(" and ", " و"))));
            }
            if !tool.extensions().is_empty() {
                let _ = writeln!(s, "\n{} {}.", t(Tx("Files:", "الملفات:")), tool.extensions().join(if rtl { "، " } else { ", " }));
            }
        }
    }
    if rtl {
        s += "\n</div>\n";
    }
    s
}

/// The only tool whose options depend on the system.
fn optimizer(s: &mut String, lang: Lang) {
    use oasis_catalog::tune::{Aim, SWEEPS, TWEAKS};
    let t = |x: Tx| x.get(lang);
    let _ = writeln!(s, "\n{}", t(Tx("On Windows and Mac only. \\* needs permission for the whole computer.", "على Windows وMac فقط. \\* تحتاج إلى إذن لأنها تخص الجهاز كله.")));
    for (system, name) in [("windows", "Windows"), ("macos", "Mac")] {
        let _ = writeln!(s, "\n**{name}**\n\n| {} | {} |\n| --- | --- |", t(Tx("Option", "الخيار")), t(Tx("What it does", "ما يفعله")));
        for w in SWEEPS.iter().filter(|w| w.system == system) {
            let _ = writeln!(s, "| {} {} | {} |", t(Tx("Clear:", "مسح:")), t(w.name), t(w.about));
        }
        for aim in [Aim::Speed, Aim::Privacy] {
            for w in TWEAKS.iter().filter(|w| w.system == system && w.aim == aim) {
                let _ = writeln!(s, "| {}{} | {} |", t(w.name), if w.admin { " \\*" } else { "" }, t(w.about));
            }
        }
    }
}

fn main() {
    let check = std::env::args().any(|a| a == "--check");
    for (lang, path) in [(Lang::En, "docs/en/tools.md"), (Lang::Ar, "docs/ar/tools.md")] {
        let new = page(lang);
        if check {
            let old = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
            assert!(old == new, "{path} is out of date. Run this example without --check.");
        } else {
            std::fs::write(path, new).unwrap();
        }
    }
}
