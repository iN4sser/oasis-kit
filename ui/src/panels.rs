//! Tools with a screen of their own.
use crate::{api::*, args, parts::*};
use leptos::prelude::*;
use leptos::prelude::Update;
use oasis_catalog::{Component, Lang, Tx, quick, symbols, wire::*};

pub fn panel(id: &'static str) -> AnyView {
    match id {
        "record-voice" => view! { <Voice/> }.into_any(),
        "photo-colors" => view! { <PhotoColors/> }.into_any(),
        "contrast" => view! { <Contrast/> }.into_any(),
        "shades" => view! { <Shades/> }.into_any(),
        "gradient" => view! { <Gradient/> }.into_any(),
        "pdf-edit" => view! { <crate::pdf::Desk signing=false/> }.into_any(),
        "pdf-sign" => view! { <crate::pdf::Desk signing=true/> }.into_any(),
        "symbols" => view! { <Symbols/> }.into_any(),
        "translate" => view! { <Translate/> }.into_any(),
        "stopwatch" => view! { <Stopwatch/> }.into_any(),
        "countdown" => view! { <Countdown/> }.into_any(),
        "duplicates" => view! { <Duplicates/> }.into_any(),
        "disk" => view! { <Disk/> }.into_any(),
        "sorter" => view! { <Sorter/> }.into_any(),
        "optimizer" => view! { <Optimizer/> }.into_any(),
        "speedtest" => view! { <SpeedTest/> }.into_any(),
        "phone-files" => view! { <Phone feature=Feature::Files/> }.into_any(),
        "phone-clipboard" => view! { <Phone feature=Feature::Clipboard/> }.into_any(),
        "phone-touchpad" => view! { <Phone feature=Feature::Touchpad/> }.into_any(),
        "phone-screen" => view! { <Phone feature=Feature::Screen/> }.into_any(),
        "screenshot" => view! { <Screenshot/> }.into_any(),
        "record-screen" => view! { <RecordScreen/> }.into_any(),
        "clips" => view! { <Clips/> }.into_any(),
        "clicker" => view! { <Clicker/> }.into_any(),
        _ => ().into_any(),
    }
}
fn text_signal(s: RwSignal<String>) -> (Signal<String>, Callback<String>) {
    (s.into(), Callback::new(move |v| s.set(v)))
}
fn label(c: Ctx, en: &'static str, ar: &'static str) -> Signal<String> {
    Signal::derive(move || c.t(en, ar).to_owned())
}

#[component]
fn Voice() -> impl IntoView {
    let c = ctx();
    let device = RwSignal::new(String::new());
    let devices = RwSignal::<Vec<String>>::default();
    let results = RwSignal::<Vec<String>>::default();
    spawn(async move { if let Ok(d) = call::<Vec<String>>("voice_devices", args! {}).await {
        device.set(d.first().cloned().unwrap_or_default());
        devices.set(d);
    } });
    let on = Memo::new(move |_| c.live.get().voice.is_some());
    let toggle = move |_| spawn(async move {
        if on.get_untracked() {
            if let Some(f) = c.check(call::<String>("voice_stop", args! {}).await) { results.update(|r| r.insert(0, f)) }
        } else {
            c.check(call::<()>("voice_start", args! { device: device.get_untracked() }).await);
        }
        c.live.set(call("live", args! {}).await.unwrap_or_default());
    });
    view! {
        <label class="field"><span class="label">{move || c.t("Microphone", "الميكروفون")}</span>
            <select disabled=on on:change=move |e| device.set(event_target_value(&e))>
                {move || devices.get().into_iter().map(|d| view! { <option value=d.clone()>{d.clone()}</option> }).collect_view()}
            </select></label>
        <div class="clock" dir="ltr">{move || clock(c.live.get().voice.unwrap_or(0))}</div>
        <div class="meter" aria-hidden="true"><i style=move || format!("width:{:.0}%", (c.live.get().level.max(0.0001).log10() * 20. + 60.).clamp(0., 60.) / 60. * 100.)></i></div>
        <button class="primary start" class:stop=on on:click=toggle>{move || if on.get() { c.t("Stop and save", "إيقاف وحفظ") } else { c.t("Record", "تسجيل") }}</button>
        <Results files=results/>
    }
}

#[component]
fn PhotoColors() -> impl IntoView {
    let c = ctx();
    let path = RwSignal::new(String::new());
    let photo = RwSignal::<Option<Photo>>::new(None);
    let picked = RwSignal::<Option<[u8; 4]>>::new(None);
    let load = move |p: String| spawn(async move {
        if let Some(x) = c.check(call("inspect", args! { path: p.clone() }).await) { path.set(p); picked.set(None); photo.set(Some(x)) }
    });
    Effect::new(move || if let Some(f) = c.dropped.get().first().cloned() { c.dropped.set(vec![]); load(f) });
    let pick = move |_| spawn(async move {
        if let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: "photo-colors", many: false }).await) { if let Some(f) = f.into_iter().next() { load(f) } }
    });
    let at = move |e: web_sys::MouseEvent| {
        let r = event_target::<web_sys::Element>(&e).get_bounding_client_rect();
        let (x, y) = ((e.client_x() as f64 - r.left()) / r.width(), (e.client_y() as f64 - r.top()) / r.height());
        spawn(async move { if let Some(p) = c.check(call("pixel", args! { path: path.get_untracked(), x: x, y: y }).await) { picked.set(Some(p)) } });
    };
    view! {
        <Show when=move || photo.get().is_some() fallback=move || view! {
            <button class="dropzone small" on:click=pick><span class="water"></span><b>{move || c.t("Open a photo", "فتح صورة")}</b><span class="hint">{move || c.t("or drop it here", "أو أفلتها هنا")}</span></button>
        }>
            <img class="photo" src=move || photo.get().map(|p| p.preview) alt=move || file_name(&path.get()) on:click=at/>
            <Show when=move || picked.get().is_some()>{move || picked.get().map(|p| { let h = quick::hex([p[0], p[1], p[2]]); view! { <Swatches list=vec![h]/> } })}</Show>
            <h2>{move || c.t("Main colors", "الألوان الرئيسية")}</h2>
            {move || photo.get().map(|p| view! { <Swatches list={p.palette.iter().map(|x| quick::hex(x.0)).collect::<Vec<_>>()}/> })}
            <dl class="facts">{move || photo.get().map(|p| {
                let g = gcd(p.width, p.height);
                [(c.t("Size in pixels", "الأبعاد"), format!("{} × {}", p.width, p.height)), (c.t("Shape", "النسبة"), format!("{}:{}", p.width / g, p.height / g)),
                 (c.t("Megapixels", "ميجابكسل"), format!("{:.1}", p.width as f64 * p.height as f64 / 1e6)), (c.t("File", "الملف"), format!("{} · {}", p.format, size(p.size))),
                 (c.t("Transparency", "الشفافية"), if p.transparent { c.t("Yes", "نعم") } else { c.t("No", "لا") }.to_owned())]
                    .into_iter().map(|(a, b)| view! { <div><dt>{a}</dt><dd dir="auto">{b}</dd></div> }).collect_view()
            })}</dl>
            <button on:click=pick>{move || c.t("Another photo", "صورة أخرى")}</button>
        </Show>
    }
}
fn gcd(a: u32, b: u32) -> u32 { if b == 0 { a.max(1) } else { gcd(b, a % b) } }

/// Colours that copy themselves.
#[component]
fn Swatches(list: Vec<String>) -> impl IntoView {
    let c = ctx();
    view! { <div class="swatches" dir="ltr">{list.into_iter().map(|h| {
        let dark = quick::parse_color(&h).is_some_and(|x| quick::contrast(x, [0; 3]) > quick::contrast(x, [255; 3]));
        let (a, b) = (h.clone(), h.clone());
        view! { <button style=format!("background:{a};color:{}", if dark { "#000" } else { "#fff" }) on:click=move |_| c.copy(b.clone())>{h}</button> }
    }).collect_view()}</div> }
}
#[component]
fn Contrast() -> impl IntoView {
    let c = ctx();
    let (fg, bg) = (RwSignal::new("#E9F5F5".to_owned()), RwSignal::new("#0E2735".to_owned()));
    let ratio = move || Some(quick::contrast(quick::parse_color(&fg.get())?, quick::parse_color(&bg.get())?));
    let row = move |en, ar, need: f64| view! { <li><span class="name">{move || c.t(en, ar)}</span>{move || {
        let ok = ratio().unwrap_or(0.) >= need;
        view! { <span class=if ok { "ready" } else { "not-ready" }><Icon name=if ok { "check" } else { "x" }/>{if ok { c.t("Passes", "مناسب") } else { c.t("Too low", "ضعيف") }}</span> }
    }}</li> };
    view! {
        <div class="fields two"><ColorInput label=label(c, "Text", "النص") value=fg/><ColorInput label=label(c, "Background", "الخلفية") value=bg/></div>
        <button class="self" on:click=move |_| { let a = fg.get_untracked(); fg.set(bg.get_untracked()); bg.set(a) }><Icon name="convert"/>{move || c.t("Swap", "تبديل")}</button>
        <div class="sample" style=move || format!("color:{};background:{}", quick::parse_color(&fg.get()).map(quick::hex).unwrap_or_default(), quick::parse_color(&bg.get()).map(quick::hex).unwrap_or_default())>
            <b dir="ltr">{move || ratio().map(|r| format!("{:.2} : 1", (r * 100.).floor() / 100.)).unwrap_or("–".into())}</b>
            <p>{move || c.t("The quick brown fox jumps over the lazy dog.", "نص تجريبي لقياس وضوح القراءة على هذه الخلفية.")}</p></div>
        <ul class="rows">{row("Normal text (4.5)", "نص عادي (4.5)", 4.5)}{row("Large text (3)", "نص كبير (3)", 3.)}{row("Best for everyone (7)", "الأفضل للجميع (7)", 7.)}</ul>
    }
}
#[component]
fn Shades() -> impl IntoView {
    let c = ctx();
    let base = RwSignal::new("#4FD6C0".to_owned());
    view! {
        <ColorInput label=label(c, "Color", "اللون") value=base/>
        {move || quick::parse_color(&base.get()).map(|x| {
            let (h, s, _) = quick::hsl(x);
            view! { <Swatches list={(1..=10).map(|i| quick::hex(quick::from_hsl(h, s, 1. - i as f64 / 11.))).collect::<Vec<_>>()}/> }
        })}
    }
}
#[component]
fn Gradient() -> impl IntoView {
    let c = ctx();
    let (a, b, angle) = (RwSignal::new("#12405A".to_owned()), RwSignal::new("#4FD6C0".to_owned()), RwSignal::new("120".to_owned()));
    let css = Signal::derive(move || {
        let h = |s: RwSignal<String>| quick::parse_color(&s.get()).map(quick::hex);
        let deg = angle.get().parse::<f64>().ok()?.clamp(0., 360.);
        Some(format!("linear-gradient({deg}deg, {}, {})", h(a)?, h(b)?))
    });
    let (value, set) = text_signal(angle);
    view! {
        <div class="gradient" style=move || format!("background:{}", css.get().unwrap_or_default())></div>
        <div class="fields two"><ColorInput label=label(c, "From", "من") value=a/><ColorInput label=label(c, "To", "إلى") value=b/></div>
        <Number label=label(c, "Angle", "الزاوية") min=0. max=360. step=1. unit="°" value set/>
        <Output text=Signal::derive(move || css.get().map(|c| format!("background: {c};")).unwrap_or_default())/>
    }
}
#[component]
fn Symbols() -> impl IntoView {
    let c = ctx();
    let group = RwSignal::new(0usize);
    view! {
        <div class="filters">{symbols::GROUPS.iter().enumerate().map(|(i, g)| view! { <button class:on=move || group.get() == i aria-pressed=move || (group.get() == i).to_string() on:click=move |_| group.set(i)>{move || c.tx(g.0)}</button> }).collect_view()}</div>
        <div class="symbols">{move || symbols::GROUPS[group.get()].1.iter().map(|s| view! { <button on:click=move |_| c.copy(s.to_string())>{*s}</button> }).collect_view()}</div>
    }
}

const LANGUAGES: [(&str, Tx); 22] = [
    ("ar", Tx("Arabic", "العربية")), ("en", Tx("English", "الإنجليزية")), ("fr", Tx("French", "الفرنسية")), ("es", Tx("Spanish", "الإسبانية")), ("de", Tx("German", "الألمانية")),
    ("tr", Tx("Turkish", "التركية")), ("ur", Tx("Urdu", "الأوردو")), ("hi", Tx("Hindi", "الهندية")), ("bn", Tx("Bengali", "البنغالية")), ("id", Tx("Indonesian", "الإندونيسية")),
    ("tl", Tx("Filipino", "الفلبينية")), ("fa", Tx("Persian", "الفارسية")), ("ml", Tx("Malayalam", "المالايالامية")), ("ta", Tx("Tamil", "التاميلية")), ("ru", Tx("Russian", "الروسية")),
    ("it", Tx("Italian", "الإيطالية")), ("pt", Tx("Portuguese", "البرتغالية")), ("nl", Tx("Dutch", "الهولندية")), ("cs", Tx("Czech", "التشيكية")), ("ja", Tx("Japanese", "اليابانية")),
    ("ko", Tx("Korean", "الكورية")), ("zh-CN", Tx("Chinese", "الصينية")),
];
#[component]
fn Translate() -> impl IntoView {
    let c = ctx();
    let (from, to) = (RwSignal::new("auto".to_owned()), RwSignal::new(if c.lang.get_untracked() == Lang::Ar { "ar" } else { "en" }.to_owned()));
    let (input, out, busy) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false));
    let list = || LANGUAGES.iter().map(|l| (l.0.to_owned(), l.1)).collect::<Vec<_>>();
    let mut sources = vec![("auto".to_owned(), Tx("Detect", "اكتشاف اللغة"))];
    sources.extend(list());
    let go = move |_| spawn(async move {
        busy.set(true);
        if let Some(t) = c.check(call::<String>("translate_text", args! { text: input.get_untracked(), from: from.get_untracked(), to: to.get_untracked() }).await) { out.set(t) }
        busy.set(false);
    });
    let (fv, fs) = text_signal(from);
    let (tv, ts) = text_signal(to);
    view! {
        <div class="fields two"><Choice label=label(c, "From", "من") options=sources value=fv set=fs/><Choice label=label(c, "To", "إلى") options=list() value=tv set=ts/></div>
        <textarea rows="6" dir="auto" aria-label=move || c.t("Your text", "النص") placeholder=move || c.t("Type or paste here", "اكتب أو الصق هنا") prop:value=input on:input=move |e| input.set(event_target_value(&e))></textarea>
        <button class="primary start" disabled=move || busy.get() || input.get().trim().is_empty() on:click=go>{move || if busy.get() { c.t("Translating", "جارٍ الترجمة") } else { c.t("Translate", "ترجمة") }}</button>
        <Output text=out.into()/>
    }
}

fn now() -> f64 { window().performance().unwrap().now() / 1000. }
fn precise(s: f64) -> String { format!("{}.{:02}", clock(s as u64), (s.fract() * 100.) as u32) }
#[component]
fn Stopwatch() -> impl IntoView {
    let c = ctx();
    let since = RwSignal::<Option<f64>>::new(None);
    let (before, shown, laps) = (RwSignal::new(0f64), RwSignal::new(0f64), RwSignal::<Vec<f64>>::default());
    let total = move || before.get_untracked() + since.get_untracked().map(|s| now() - s).unwrap_or(0.);
    let timer = set_interval_with_handle(move || if since.get_untracked().is_some() { shown.set(total()) }, std::time::Duration::from_millis(40)).unwrap();
    on_cleanup(move || timer.clear());
    let toggle = move |_| { let t = total(); before.set(t); shown.set(t); since.update(|s| *s = if s.is_some() { None } else { Some(now()) }) };
    view! {
        <div class="clock large" dir="ltr">{move || precise(shown.get())}</div>
        <div class="actions center">
            <button class="primary" on:click=toggle>{move || if since.get().is_some() { c.t("Pause", "إيقاف مؤقت") } else { c.t("Start", "ابدأ") }}</button>
            <button disabled=move || since.get().is_none() on:click=move |_| laps.update(|l| l.push(total()))>{move || c.t("Lap", "لفة")}</button>
            <button on:click=move |_| { since.set(None); before.set(0.); shown.set(0.); laps.set(vec![]) }>{move || c.t("Reset", "تصفير")}</button></div>
        <ol class="rows laps" dir="ltr">{move || { let l = laps.get(); l.iter().enumerate().rev().map(|(i, t)| { let d = t - if i > 0 { l[i - 1] } else { 0. }; view! { <li><span class="name">{i + 1}</span><span>{format!("+{}", precise(d))}</span><b>{precise(*t)}</b></li> } }).collect_view() }}</ol>
    }
}
fn chime() {
    let Ok(a) = web_sys::AudioContext::new() else { return };
    for (i, hz) in [660., 880., 660., 990.].iter().enumerate() {
        let (Ok(o), Ok(g)) = (a.create_oscillator(), a.create_gain()) else { return };
        let t = a.current_time() + i as f64 * 0.35;
        o.frequency().set_value(*hz);
        let _ = g.gain().set_value_at_time(0.25, t);
        let _ = g.gain().exponential_ramp_to_value_at_time(0.001, t + 0.32);
        let _ = o.connect_with_audio_node(&g).and_then(|g| g.connect_with_audio_node(&a.destination()));
        let _ = o.start_with_when(t);
        let _ = o.stop_with_when(t + 0.34);
    }
}
#[component]
fn Countdown() -> impl IntoView {
    let c = ctx();
    let minutes = RwSignal::new("5".to_owned());
    let end = RwSignal::<Option<f64>>::new(None);
    let left = RwSignal::new(300f64);
    let full = move || minutes.get().parse::<f64>().unwrap_or(1.).clamp(0.1, 1440.) * 60.;
    Effect::new(move || { let f = full(); if end.get_untracked().is_none() { left.set(f) } });
    let timer = set_interval_with_handle(move || if let Some(e) = end.get_untracked() {
        let l = e - now();
        left.set(l.max(0.));
        if l <= 0. { end.set(None); chime(); c.say(c.t("Time is up", "انتهى الوقت")) }
    }, std::time::Duration::from_millis(100)).unwrap();
    on_cleanup(move || timer.clear());
    let toggle = move |_| if end.get_untracked().is_some() { end.set(None) } else {
        if left.get_untracked() <= 0. { left.set(full()) }
        end.set(Some(now() + left.get_untracked()))
    };
    let (value, set) = text_signal(minutes);
    view! {
        <div class="clock large" dir="ltr">{move || clock(left.get().ceil() as u64)}</div>
        <div class="bar"><i style=move || format!("width:{:.1}%", left.get() / full() * 100.)></i></div>
        <div class="filters">{[1, 5, 10, 25, 60].map(|m| view! { <button disabled=move || end.get().is_some() on:click=move |_| { minutes.set(m.to_string()); left.set(m as f64 * 60.) }>{move || format!("{m} {}", c.t("min", "دقيقة"))}</button> }).collect_view()}</div>
        <Number label=label(c, "Minutes", "الدقائق") min=1. max=1440. step=1. value set/>
        <div class="actions center"><button class="primary" on:click=toggle>{move || if end.get().is_some() { c.t("Pause", "إيقاف مؤقت") } else { c.t("Start", "ابدأ") }}</button>
            <button on:click=move |_| { end.set(None); left.set(full()) }>{move || c.t("Reset", "تصفير")}</button></div>
    }
}

#[component]
fn Duplicates() -> impl IntoView {
    let c = ctx();
    let folder = RwSignal::new(String::new());
    let similar = RwSignal::new(true);
    let groups = RwSignal::<Option<Vec<Group>>>::new(None);
    let chosen = RwSignal::<std::collections::HashSet<String>>::default();
    let scan = move || spawn(async move {
        chosen.set(Default::default());
        if let Some(g) = c.track::<Vec<Group>>("duplicates", "find_duplicates", args! { folder: folder.get_untracked(), similar: similar.get_untracked() }).await { groups.set(Some(g)) }
    });
    let extra = move |_| chosen.set(groups.get_untracked().unwrap_or_default().iter().filter(|g| g.exact).flat_map(|g| g.files[1..].to_vec()).collect());
    let remove = move |_| spawn(async move {
        let list: Vec<_> = chosen.get_untracked().into_iter().collect();
        if let Some(n) = c.check(call::<usize>("trash_copies", args! { chosen: list }).await) { c.say(format!("{}: {n}", c.t("Moved to trash", "نُقل إلى سلة المهملات"))); scan() }
    });
    let shown = move || groups.get().unwrap_or_default().into_iter().take(200).collect::<Vec<_>>();
    view! {
        <FolderPicker folder/>
        <label class="check"><input type="checkbox" prop:checked=similar on:change=move |e| similar.set(event_target_checked(&e))/>{move || c.t("Also find photos that look alike", "البحث أيضًا عن الصور المتشابهة")}</label>
        <Show when=move || c.progress("duplicates").is_none() fallback=|| view! { <Bar id="duplicates".to_owned()/> }>
            <button class="primary start" disabled=move || folder.get().is_empty() on:click=move |_| scan()>{move || c.t("Scan", "فحص")}</button></Show>
        <Show when=move || groups.get().is_some_and(|g| g.is_empty())><p class="empty">{move || c.t("No duplicates here.", "لا توجد ملفات مكررة هنا.")}</p></Show>
        <Show when=move || !shown().is_empty()>
            <div class="actions sticky"><button on:click=extra>{move || c.t("Select the extra copies", "تحديد النسخ الزائدة")}</button>
                <button class="primary" disabled=move || chosen.get().is_empty() on:click=remove><Icon name="trash"/>{move || format!("{} ({})", c.t("Move to trash", "نقل إلى سلة المهملات"), chosen.get().len())}</button></div>
            {move || shown().into_iter().map(|g| view! {
                <fieldset class="group"><legend>{if g.exact { c.t("Identical", "متطابقة") } else { c.t("Similar photos", "صور متشابهة") }}" · "<span dir="ltr">{size(g.size)}</span></legend>
                    {g.files.into_iter().map(|f| { let (a, b) = (f.clone(), f.clone()); view! {
                        <label class="check"><input type="checkbox" prop:checked=move || chosen.get().contains(&a) on:change=move |e| { let on = event_target_checked(&e); chosen.update(|s| { if on { s.insert(b.clone()); } else { s.remove(&b); } }) }/><span class="path" dir="ltr">{f}</span></label> } }).collect_view()}
                </fieldset> }).collect_view()}
        </Show>
    }
}
#[component]
fn Disk() -> impl IntoView {
    let c = ctx();
    let folder = RwSignal::new(String::new());
    let trail = RwSignal::<Vec<String>>::default();
    let items = RwSignal::<Vec<Item>>::default();
    let load = move |path: String| spawn(async move { if let Some(l) = c.track::<Vec<Item>>("disk", "disk", args! { folder: path }).await { items.set(l) } });
    Effect::new(move || { let f = folder.get(); if !f.is_empty() { trail.set(vec![f.clone()]); load(f) } });
    let top = move || items.get().first().map(|i| i.size.max(1)).unwrap_or(1);
    let busy = move || c.progress("disk").is_some();
    view! {
        <FolderPicker folder/>
        <Show when=busy><Bar id="disk".to_owned()/></Show>
        <Show when=move || !trail.get().is_empty()>
            <div class="trail" dir="ltr">{move || trail.get().into_iter().enumerate().map(|(i, p)| { let q = p.clone(); view! { <button class="link" disabled=busy on:click=move |_| { trail.update(|t| t.truncate(i + 1)); load(q.clone()) }>{if i == 0 { p } else { file_name(&p) }}</button> } }).collect_view()}
                <b>{move || size(items.get().iter().map(|i| i.size).sum())}</b></div>
            <ul class="disk">{move || items.get().into_iter().take(100).map(|i| {
                let (p, q, dir) = (i.path.clone(), i.path.clone(), i.dir);
                view! { <li><button class="disk-row" disabled=move || !dir || busy() on:click=move |_| { trail.update(|t| t.push(p.clone())); load(p.clone()) }>
                    <i style=format!("width:{:.2}%", i.size as f64 / top() as f64 * 100.)></i><Icon name=if dir { "folder" } else { "file" }/><span class="name" dir="auto">{i.name}</span><b dir="ltr">{size(i.size)}</b></button>
                    <button class="round" aria-label=c.t("Show in folder", "عرض في المجلد") on:click=move |_| { let q = q.clone(); spawn(async move { c.check(call::<()>("reveal", args! { path: q }).await); }) }><Icon name="open"/></button></li> }
            }).collect_view()}</ul>
        </Show>
    }
}
#[component]
fn Sorter() -> impl IntoView {
    let c = ctx();
    let folder = RwSignal::new(String::new());
    let plan = RwSignal::<Option<Vec<Move>>>::new(None);
    let undo = RwSignal::new(false);
    spawn(async move { undo.set(call("sort_can_undo", args! {}).await.unwrap_or(false)) });
    Effect::new(move || { let f = folder.get(); let arabic = c.lang.get() == Lang::Ar; if !f.is_empty() { spawn(async move { plan.set(c.check(call("sort_plan", args! { folder: f, arabic: arabic }).await)) }) } });
    let go = move |_| spawn(async move {
        if let Some(n) = c.check(call::<usize>("sort_run", args! { folder: folder.get_untracked(), moves: plan.get_untracked() }).await) {
            c.say(format!("{}: {n}", c.t("Files sorted", "ملفات مرتبة"))); plan.set(None); undo.set(true)
        }
    });
    let back = move |_| spawn(async move { if let Some(n) = c.check(call::<usize>("sort_undo", args! {}).await) { c.say(format!("{}: {n}", c.t("Files put back", "ملفات أُعيدت"))); undo.set(false); plan.set(None) } });
    view! {
        <FolderPicker folder/>
        <Show when=move || undo.get()><button class="self" on:click=back><Icon name="loop"/>{move || c.t("Undo the last sort", "التراجع عن آخر ترتيب")}</button></Show>
        <Show when=move || plan.get().is_some_and(|p| p.is_empty())><p class="empty">{move || c.t("Nothing to sort here.", "لا يوجد ما يحتاج إلى ترتيب.")}</p></Show>
        <Show when=move || plan.get().is_some_and(|p| !p.is_empty())>
            <ul class="rows">{move || plan.get().unwrap_or_default().into_iter().take(300).map(|m| view! { <li><span class="name" dir="auto">{m.name}</span><Icon name="next"/><b dir="auto">{m.folder}</b></li> }).collect_view()}</ul>
            <div class="actions sticky"><button class="primary" on:click=go>{move || format!("{} ({})", c.t("Sort files", "ترتيب الملفات"), plan.get().map(|p| p.len()).unwrap_or(0))}</button></div>
        </Show>
    }
}
#[component]
fn SpeedTest() -> impl IntoView {
    let c = ctx();
    let speed = RwSignal::<Option<Speed>>::new(None);
    listen::<Speed>("speed", move |s| { speed.try_set(Some(s)); });
    let busy = RwSignal::new(false);
    let go = move |_| spawn(async move {
        speed.set(None); busy.set(true);
        if let Some(s) = c.track::<Speed>("speedtest", "speed_test", args! {}).await { speed.try_set(Some(s)); }
        busy.try_set(false);
    });
    let big = move |en, ar, unit, f: fn(&Speed) -> f64| view! { <div class="stat"><span>{move || c.t(en, ar)}</span><b dir="ltr">{move || speed.get().map(|s| f(&s)).filter(|v| *v > 0.).map(|v| if v < 10. { format!("{v:.1}") } else { format!("{v:.0}") }).unwrap_or("0".into())}</b><small dir="ltr">{unit}</small></div> };
    view! {
        <div class="stats">{big("Download", "التنزيل", "Mbps", |s| s.down)}{big("Upload", "الرفع", "Mbps", |s| s.up)}{big("Ping", "الاستجابة", "ms", |s| s.ping)}</div>
        <Show when=move || busy.get() fallback=move || view! { <button class="primary start" on:click=go>{move || c.t("Start", "ابدأ")}</button> }><Bar id="speedtest".to_owned()/></Show>
    }
}

#[component]
fn DisplayChoice(value: RwSignal<String>) -> impl IntoView {
    let c = ctx();
    let list = RwSignal::<Vec<Display>>::default();
    spawn(async move { if let Ok(l) = call::<Vec<Display>>("displays", args! {}).await {
        if let Some(d) = l.iter().find(|d| d.primary) { value.set(d.index.to_string()) }
        list.set(l)
    } });
    view! { <Show when=move || { list.get().len() > 1 }><label class="field"><span class="label">{move || c.t("Display", "الشاشة")}</span>
        <select on:change=move |e| value.set(event_target_value(&e))>{move || list.get().into_iter().map(|d| view! { <option value=d.index.to_string() selected=d.primary>{format!("{} ({} × {})", d.name, d.width, d.height)}</option> }).collect_view()}</select></label></Show> }
}
fn index(s: RwSignal<String>) -> usize { s.get_untracked().parse().unwrap_or(0) }

#[component]
fn Phone(feature: Feature) -> impl IntoView {
    let c = ctx();
    let status = RwSignal::<Option<Status>>::new(None);
    let code = RwSignal::new(String::new());
    let display = RwSignal::new("0".to_owned());
    let message = RwSignal::new(String::new());
    let start = move |_| spawn(async move {
        if let Some((s, q)) = c.check(call::<(Status, String)>("phone_start", args! { feature: feature, display: index(display) }).await) { code.set(q); status.set(Some(s)) }
    });
    let stop = move || { status.try_set(None); spawn(async { let _ = call::<()>("phone_stop", args! {}).await; }) };
    let timer = set_interval_with_handle(move || if status.get_untracked().is_some() { spawn(async move {
        if let Ok(s) = call::<Option<Status>>("phone_status", args! {}).await { if status.try_get_untracked().flatten().is_some() { status.set(s) } }
    }) }, std::time::Duration::from_millis(1000)).unwrap();
    // Leaving the page also closes the connection.
    on_cleanup(move || { timer.clear(); stop() });
    let offer = move |paths: Vec<String>| spawn(async move { c.check(call::<()>("phone_offer", args! { paths: paths }).await); });
    if feature == Feature::Files {
        Effect::new(move || { let d = c.dropped.get(); if !d.is_empty() && status.get().is_some() { c.dropped.set(vec![]); offer(d) } });
    }
    let pick = move |_| spawn(async move { if let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: "", many: true }).await) { offer(f) } });
    let say = move |_| { let text = message.get_untracked(); if !text.trim().is_empty() { message.set(String::new()); spawn(async move { c.check(call::<()>("phone_say", args! { text: text }).await); }) } };
    let get = move |f: fn(&Status) -> Vec<String>| status.get().map(|s| f(&s)).unwrap_or_default();
    view! {
        <Show when=move || status.get().is_some() fallback=move || view! {
            {(feature == Feature::Screen).then(|| view! { <DisplayChoice value=display/> })}
            <button class="primary start" on:click=start>{move || c.t("Connect a phone", "ربط الجوال")}</button>
            <p class="soft">{move || c.t("If the page does not open, allow Oasis Kit through the firewall for private networks.", "إذا لم تفتح الصفحة، اسمح لـ Oasis Kit في جدار الحماية للشبكات الخاصة.")}</p>
        }>
            <div class="pair"><img class="qr" src=code alt="QR"/>
                <div><p class="state" class:ready=move || status.get().is_some_and(|s| s.connected)><i></i>{move || if status.get().is_some_and(|s| s.connected) { c.t("Phone connected", "الجوال متصل") } else { c.t("Waiting for the phone", "بانتظار الجوال") }}</p>
                    <p class="path" dir="ltr">{move || status.get().map(|s| s.link)}</p>
                    <div class="actions"><button on:click=move |_| c.copy(status.get_untracked().map(|s| s.link).unwrap_or_default())>{move || c.t("Copy link", "نسخ الرابط")}</button>
                    <button on:click=move |_| stop()>{move || c.t("Disconnect", "قطع الاتصال")}</button></div></div></div>
            {match feature {
                Feature::Files => view! {
                    <button class="self" on:click=pick><Icon name="plus"/>{move || c.t("Send files to the phone", "إرسال ملفات إلى الجوال")}</button>
                    <Show when=move || !get(|s| s.offered.clone()).is_empty()><h2>{move || c.t("Ready to save on the phone", "جاهزة للحفظ على الجوال")}</h2><ul class="rows">{move || get(|s| s.offered.clone()).into_iter().map(|f| view! { <li><Icon name="file"/><span class="name" dir="auto">{f}</span></li> }).collect_view()}</ul></Show>
                    <Show when=move || !get(|s| s.received.clone()).is_empty()><h2>{move || c.t("Received from the phone", "وصل من الجوال")}</h2><ul class="rows">{move || get(|s| s.received.clone()).into_iter().map(|f| view! { <li><span class="ok"><Icon name="check"/></span><span class="name" dir="auto">{f}</span></li> }).collect_view()}</ul></Show>
                }.into_any(),
                Feature::Clipboard => view! {
                    <textarea rows="3" dir="auto" aria-label=move || c.t("Text for the phone", "نص للجوال") placeholder=move || c.t("Text for the phone", "نص للجوال") prop:value=message on:input=move |e| message.set(event_target_value(&e))></textarea>
                    <button class="self" on:click=say>{move || c.t("Send", "إرسال")}</button>
                    <ul class="rows">{move || status.get().map(|s| s.texts).unwrap_or_default().into_iter().rev().map(|(phone, t)| { let x = t.clone(); view! { <li><Icon name=if phone { "_phone" } else { "_screen" }/><span class="name" dir="auto">{t}</span><button on:click=move |_| c.copy(x.clone())>{c.t("Copy", "نسخ")}</button></li> } }).collect_view()}</ul>
                }.into_any(),
                _ => ().into_any(),
            }}
        </Show>
    }
}

#[component]
fn Screenshot() -> impl IntoView {
    let c = ctx();
    let (display, delay) = (RwSignal::new("0".to_owned()), RwSignal::new("0".to_owned()));
    let results = RwSignal::<Vec<String>>::default();
    let shot = RwSignal::new(String::new());
    let go = move |_| spawn(async move {
        if let Some(f) = c.check(call::<String>("screenshot", args! { display: index(display), delay: index(delay) }).await) {
            shot.set(call("thumbnail", args! { path: f.clone() }).await.unwrap_or_default());
            results.update(|r| r.insert(0, f))
        }
    });
    let (value, set) = text_signal(delay);
    let options = ["0", "3", "5", "10"].map(|s| (s.to_owned(), match s { "0" => Tx("None", "بدون"), "3" => Tx("3 s", "3 ث"), "5" => Tx("5 s", "5 ث"), _ => Tx("10 s", "10 ث") })).to_vec();
    view! {
        <DisplayChoice value=display/>
        <Choice label=label(c, "Delay", "التأخير") options value set/>
        <button class="primary start" on:click=go><Icon name="screenshot"/>{move || c.t("Take screenshot", "التقاط الشاشة")}</button>
        <Show when=move || !shot.get().is_empty()><img class="shot" src=shot alt=""/></Show>
        <Results files=results/>
    }
}
fn rate(c: Ctx, value: RwSignal<String>) -> impl IntoView {
    let (v, set) = text_signal(value);
    view! { <Choice label=label(c, "Frames per second", "إطار في الثانية") options=vec![("30".into(), Tx("30", "30")), ("60".into(), Tx("60", "60"))] value=v set/> }
}
/// Without sound for now, so say it before someone records an hour.
fn silent(c: Ctx) -> impl IntoView {
    view! { <p class="soft">{move || c.t("This version records the picture without sound.", "هذا الإصدار يسجل الصورة بدون صوت.")}</p> }
}
#[component]
fn RecordScreen() -> impl IntoView {
    let c = ctx();
    let (display, fps) = (RwSignal::new("0".to_owned()), RwSignal::new("30".to_owned()));
    let results = RwSignal::<Vec<String>>::default();
    let on = Memo::new(move |_| c.live.get().screen.is_some());
    let toggle = move |_| spawn(async move {
        if on.get_untracked() {
            if let Some(f) = c.check(call::<String>("screen_stop", args! {}).await) { results.update(|r| r.insert(0, f)) }
        } else {
            c.check(call::<()>("screen_start", args! { display: index(display), fps: index(fps) }).await);
        }
        c.live.set(call("live", args! {}).await.unwrap_or_default());
    });
    view! {
        <DisplayChoice value=display/>{rate(c, fps)}
        <div class="clock" dir="ltr">{move || clock(c.live.get().screen.unwrap_or(0))}</div>
        <button class="primary start" class:stop=on disabled=move || !c.ready(Component::Ffmpeg) on:click=toggle>{move || if on.get() { c.t("Stop and save", "إيقاف وحفظ") } else { c.t("Record", "تسجيل") }}</button>
        {silent(c)}
        <Results files=results/>
    }
}
#[component]
fn Clips() -> impl IntoView {
    let c = ctx();
    let (display, fps, length) = (RwSignal::new("0".to_owned()), RwSignal::new("30".to_owned()), RwSignal::new("30".to_owned()));
    let (results, busy) = (RwSignal::<Vec<String>>::default(), RwSignal::new(false));
    let on = Memo::new(move |_| c.live.get().replay.is_some());
    let toggle = move |_| spawn(async move {
        if on.get_untracked() { let _ = call::<()>("replay_stop", args! {}).await; } else {
            c.check(call::<()>("replay_start", args! { display: index(display), fps: index(fps), seconds: index(length) }).await);
        }
        c.live.set(call("live", args! {}).await.unwrap_or_default());
    });
    let save = move |_| spawn(async move {
        busy.set(true);
        if let Some(f) = c.check(call::<String>("replay_save", args! {}).await) { results.update(|r| r.insert(0, f)) }
        busy.set(false);
    });
    let (value, set) = text_signal(length);
    view! {
        <Show when=move || !on.get()><DisplayChoice value=display/>{rate(c, fps)}
            <Number label=label(c, "Length of a clip", "مدة المقطع") min=10. max=300. step=5. unit="s" value set/></Show>
        <Show when=move || on.get()><p class="state ready"><i></i>{move || format!("{} {}", c.t("Ready. Keeping the last", "جاهز. يحتفظ بآخر"), clock(c.live.get().replay.unwrap_or(0)))}</p>
            <button class="primary start" disabled=busy on:click=save><Icon name="clips"/>{move || c.t("Save clip", "حفظ المقطع")}</button>
            <p class="soft">{move || c.t("Or press ", "أو اضغط ")}<kbd dir="ltr">{move || if c.system.get() == "macos" { "⌘ ⌥ F10" } else { "Ctrl Alt F10" }}</kbd>{move || c.t(" from inside any game or app.", " من داخل أي لعبة أو برنامج.")}</p></Show>
        <button class="self" class:primary=move || !on.get() disabled=move || !c.ready(Component::Ffmpeg) on:click=toggle>{move || if on.get() { c.t("Turn off", "إيقاف") } else { c.t("Turn on", "تفعيل") }}</button>
        {silent(c)}
        <Results files=results/>
    }
}
#[component]
fn Clicker() -> impl IntoView {
    let c = ctx();
    let (every, count, kind) = (RwSignal::new("100".to_owned()), RwSignal::new("0".to_owned()), RwSignal::new("left".to_owned()));
    let on = Memo::new(move |_| c.live.get().clicks.is_some());
    let toggle = move |_| spawn(async move {
        if on.get_untracked() { let _ = call::<()>("clicker_stop", args! {}).await; } else {
            let k = kind.get_untracked();
            let clicks = Clicks { every: index(every).clamp(10, 3_600_000) as u64, count: index(count) as u32, right: k == "right", double: k == "double" };
            c.check(call::<()>("clicker_start", args! { clicks: clicks }).await);
        }
        c.live.set(call("live", args! {}).await.unwrap_or_default());
    });
    let (a, b) = text_signal(every);
    let (d, e) = text_signal(count);
    let (f, g) = text_signal(kind);
    view! {
        <div class="fields">
        <Choice label=label(c, "Button", "الزر") options=vec![("left".into(), Tx("Left", "الأيسر")), ("right".into(), Tx("Right", "الأيمن")), ("double".into(), Tx("Double click", "نقر مزدوج"))] value=f set=g/>
        <Number label=label(c, "Time between clicks", "الوقت بين النقرات") min=10. max=3600000. step=10. unit="ms" value=a set=b/>
        <Number label=label(c, "Clicks (0 = until you stop)", "عدد النقرات (0 = حتى توقفها)") min=0. max=1000000. step=1. value=d set=e/>
        </div>
        <button class="primary start" class:stop=on on:click=toggle>{move || if on.get() { format!("{} ({})", c.t("Stop", "إيقاف"), c.live.get().clicks.unwrap_or(0)) } else { c.t("Start", "ابدأ").to_owned() }}</button>
    }
}

/// Clears files that apps make again, and changes settings of the system.
#[component]
fn Optimizer() -> impl IntoView {
    use oasis_catalog::tune::{Aim, SWEEPS, TWEAKS, Tweak};
    use std::collections::BTreeSet;
    let c = ctx();
    let system = c.system.get_untracked();
    let sweeps: Vec<_> = SWEEPS.iter().filter(|s| s.system == system).collect();
    let tweaks: Vec<&'static Tweak> = TWEAKS.iter().filter(|t| t.system == system).collect();
    let picked = RwSignal::new(sweeps.iter().filter(|s| s.good).map(|s| s.id).collect::<BTreeSet<_>>());
    let found = RwSignal::<Vec<Swept>>::default();
    // What is on now, what this app turned on, and what the person wants.
    let on = RwSignal::<BTreeSet<String>>::default();
    let ours = RwSignal::<Vec<String>>::default();
    let want = RwSignal::<BTreeSet<String>>::default();
    let read = move || spawn(async move {
        if let Some((now, mine)) = c.check(call::<(BTreeSet<String>, Vec<String>)>("tune_state", args! {}).await) {
            on.try_set(now.clone()); want.try_set(now); ours.try_set(mine);
        }
    });
    let scan = move || spawn(async move { if let Some(l) = c.track::<Vec<Swept>>("sweep", "sweep_scan", args! {}).await { found.try_set(l); } });
    read();
    scan();
    let busy = move || c.progress("sweep").is_some();
    let total = move || found.get().iter().filter(|s| picked.get().contains(s.id.as_str())).map(|s| s.size).sum::<u64>();
    let clean = move |_| spawn(async move {
        let ids: Vec<_> = picked.get_untracked().into_iter().collect();
        if let Some(n) = c.track::<u64>("sweep", "sweep_clean", args! { ids: ids }).await { c.say(format!("{} \u{2066}{}\u{2069}", c.t("Space freed:", "المساحة المحررة:"), size(n))); }
        scan();
    });
    let changes = move || want.get().symmetric_difference(&on.get()).map(|id| (id.clone(), want.get().contains(id))).collect::<Vec<_>>();
    let send = move |list: Vec<(String, bool)>| spawn(async move {
        if c.track::<Vec<String>>("tune", "tune_apply", args! { changes: list }).await.is_some() { c.say(c.t("Done. Some changes show after you sign in again.", "تم. تظهر بعض التغييرات بعد تسجيل الدخول من جديد.")); }
        read();
    });
    let good: Vec<_> = tweaks.iter().filter(|t| t.good).map(|t| t.id).collect();
    let working = move || c.progress("tune").is_some();
    let page = move |name: &'static str| spawn(async move { c.check(call::<()>("system_page", args! { page: name }).await); });
    let part = move |aim: Aim| tweaks.iter().filter(|t| t.aim == aim).map(|&t| view! {
        <li><label class="option"><input type="checkbox" prop:checked=move || want.get().contains(t.id) disabled=working
                on:change=move |e| { let yes = event_target_checked(&e); want.update(|w| { if yes { w.insert(t.id.into()); } else { w.remove(t.id); } }) }/>
            <span><b>{move || c.tx(t.name)}{t.admin.then(|| view! { <Icon name="shield"/> })}</b><small>{move || c.tx(t.about)}</small></span></label></li>
    }).collect_view();
    view! {
        <section class="tune">
            <h2>{move || c.t("Free up space", "تحرير المساحة")}</h2>
            <ul class="options">{sweeps.into_iter().map(|s| {
                let mine = move || found.get().into_iter().find(|f| f.id == s.id);
                view! { <li><label class="option"><input type="checkbox" prop:checked=move || picked.get().contains(s.id) disabled=busy
                        on:change=move |e| { let yes = event_target_checked(&e); picked.update(|p| { if yes { p.insert(s.id); } else { p.remove(s.id); } }) }/>
                    <span><b>{move || c.tx(s.name)}</b><small>{move || c.tx(s.about)}</small>
                        {move || mine().filter(|m| !m.open.is_empty()).map(|m| view! { <small class="hold">{format!("{} {}", c.t("Close first:", "أغلق أولًا:"), m.open.join(", "))}</small> })}</span>
                    <b dir="ltr">{move || mine().map(|m| size(m.size))}</b></label></li> }
            }).collect_view()}</ul>
            <Show when=busy fallback=move || view! {
                <div class="actions"><button class="primary" disabled=move || total() == 0 on:click=clean><Icon name="trash"/>{move || format!("{} \u{2066}{}\u{2069}", c.t("Clear", "مسح"), size(total()))}</button>
                    <button on:click=move |_| scan()>{move || c.t("Look again", "إعادة الفحص")}</button>
                    <button on:click=move |_| page("storage")><Icon name="open"/>{move || c.t("Storage settings", "إعدادات التخزين")}</button></div>
            }><Bar id="sweep".to_owned()/></Show>
            <p class="soft">{move || c.t("These files are deleted for good, not moved to the bin.", "تُحذف هذه الملفات نهائيًا ولا تُنقل إلى سلة المهملات.")}</p>
        </section>
        <section class="tune"><h2>{move || c.t("Speed", "السرعة")}</h2><ul class="options">{part.clone()(Aim::Speed)}</ul>
            <div class="actions"><button on:click=move |_| page("startup")><Icon name="open"/>{move || c.t("Choose which apps open at startup", "اختيار التطبيقات التي تفتح عند بدء التشغيل")}</button></div></section>
        <section class="tune"><h2>{move || c.t("Privacy", "الخصوصية")}</h2><ul class="options">{part(Aim::Privacy)}</ul>
            <div class="actions"><button on:click=move |_| page("privacy")><Icon name="open"/>{move || c.t("More privacy settings", "المزيد من إعدادات الخصوصية")}</button></div></section>
        <div class="actions sticky">
            <button class="primary" disabled=move || changes().is_empty() || working() on:click=move |_| send(changes())>
                {move || if working() { c.t("Applying", "جارٍ التطبيق").to_owned() } else { format!("{} ({})", c.t("Apply", "تطبيق"), changes().len()) }}</button>
            <button disabled=working on:click=move |_| want.update(|w| w.extend(good.iter().map(|g| g.to_string())))>{move || c.t("Choose recommended", "اختيار الموصى به")}</button>
            <button disabled=move || ours.get().is_empty() || working() on:click=move |_| send(ours.get_untracked().into_iter().map(|id| (id, false)).collect())><Icon name="undo"/>{move || c.t("Undo my changes", "التراجع عن تغييراتي")}</button>
        </div>
    }
}
