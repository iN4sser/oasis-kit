//! The page of one tool. Most tools need nothing more than the catalog says.
use crate::{api::*, args, panels, parts::*};
use leptos::prelude::*;
use leptos::prelude::Update;
use oasis_catalog::{Input, Job, Kind, Tool, find, quick, text};

#[component]
pub fn ToolPage(id: &'static str) -> impl IntoView {
    let c = ctx();
    let tool = find(id).unwrap();
    // Tools that begin with typing are ready for it.
    request_animation_frame(|| {
        if let Ok(Some(e)) = document().query_selector("main textarea, main input.line") {
            let _ = wasm_bindgen::JsCast::unchecked_into::<web_sys::HtmlElement>(e).focus();
        }
    });
    let on = move || c.settings.get().favorites.iter().any(|f| f == id);
    let body = match tool.kind {
        Kind::Panel => panels::panel(id),
        Kind::Quick(input) => view! { <Quick tool input/> }.into_any(),
        Kind::Link | Kind::TextFile => view! { <Links tool/> }.into_any(),
        Kind::File(_) => view! { <Files tool/> }.into_any(),
    };
    view! {
        <div class=format!("page {}", tool.category.slug())>
            <div class="tool-head">
                <span class="tile big"><Icon name=id/></span>
                <div><h1>{move || c.tx(tool.name)}</h1><p class="soft">{move || c.tx(tool.about)}</p></div>
                <button class="star" class:on=on aria-pressed=move || on().to_string() aria-label=move || c.t("Favorite", "مفضلة") on:click=move |_| favorite(c, id)><Icon name="star"/></button>
            </div>
            <div class="work" class:wide=matches!(id, "pdf-edit" | "pdf-sign")>
                <div class="bench"><Needs list=tool.needs/>{body}</div>
                <aside><h2>{move || c.t("How to use it", "طريقة الاستخدام")}</h2>
                    <ol class="steps">{tool.steps.iter().map(|s| view! { <li>{move || c.tx(*s)}</li> }).collect_view()}</ol></aside>
            </div>
        </div>
    }
}

fn run(c: Ctx, tool: &'static Tool, inputs: Vec<String>, values: Values, results: RwSignal<Vec<String>>) {
    let id = format!("job:{}", tool.id);
    let job = Job { tool: tool.id.into(), inputs, options: values.get_untracked() };
    results.set(vec![]);
    spawn(async move {
        if let Some(files) = c.track::<Vec<String>>(&id, "run_job", args! { id: id, job: job }).await {
            // The person may have opened another page in the meantime.
            if results.try_set(files).is_some() {
                c.say(format!("{}: {}", c.tx(tool.name), c.t("done", "اكتمل")));
            }
        }
    });
}
#[component]
fn StartRow(tool: &'static Tool, ready: Signal<bool>, start: Callback<()>) -> impl IntoView {
    let c = ctx();
    let id = format!("job:{}", tool.id);
    let id2 = id.clone();
    view! {
        <Show when=move || c.progress(&id).is_none() fallback=move || view! { <Bar id=id2.clone()/> }>
            <button class="primary start" disabled=move || !ready.get() || tool.needs.iter().any(|n| !c.ready(*n)) on:click=move |_| start.run(())>{move || c.t("Start", "ابدأ")}</button>
        </Show>
    }
}

#[component]
fn Files(tool: &'static Tool) -> impl IntoView {
    let c = ctx();
    let files = RwSignal::<Vec<String>>::default();
    let values: Values = RwSignal::new(tool.defaults());
    let results = RwSignal::default();
    let opened = StoredValue::new(false);
    let add = move |list: Vec<String>| {
        let (good, bad): (Vec<_>, Vec<_>) = list.into_iter().partition(|f| tool.accepts(f));
        // Files waiting from another page may not suit this tool, and that is fine.
        if !bad.is_empty() && opened.get_value() {
            c.fail("type");
        }
        files.update(|f| for g in good { if !f.contains(&g) { f.push(g) } });
    };
    Effect::new(move || { let d = c.dropped.get(); if !d.is_empty() { c.dropped.set(vec![]); add(d) } opened.set_value(true) });
    let pick = move |_| spawn(async move { if let Some(f) = c.check(call("pick_files", args! { tool: tool.id, many: true }).await) { add(f) } });
    // The order matters only where all files become one.
    let ordered = matches!(tool.id, "pdf-merge" | "images-pdf");
    let shift = move |i: usize, up: bool| files.update(|f| { let j = if up { i.wrapping_sub(1) } else { i + 1 }; if j < f.len() { f.swap(i, j) } });
    view! {
        <Show when=move || !files.get().is_empty() fallback=move || view! {
            <button class="dropzone small" on:click=pick><span class="water"></span><b>{move || c.t("Choose files", "اختيار الملفات")}</b><span class="hint">{move || c.t("or drop them here", "أو أفلتها هنا")}</span></button>
        }>
            <ul class="rows">
                {move || files.get().into_iter().enumerate().map(|(i, f)| view! {
                    <li><Icon name="file"/><span class="name" dir="auto">{file_name(&f)}</span>
                        {ordered.then(|| view! {
                            <button class="round" disabled={i == 0} aria-label=c.t("Move up", "تحريك لأعلى") on:click=move |_| shift(i, true)><Icon name="up"/></button>
                            <button class="round" disabled={i + 1 == files.get_untracked().len()} aria-label=c.t("Move down", "تحريك لأسفل") on:click=move |_| shift(i, false)><Icon name="down"/></button>
                        })}
                        <button class="round" aria-label=c.t("Remove from the list", "إزالة من القائمة") on:click=move |_| files.update(|f| { f.remove(i); })><Icon name="x"/></button></li>
                }).collect_view()}
            </ul>
            <div class="actions"><button on:click=pick><Icon name="plus"/>{move || c.t("Add more", "إضافة المزيد")}</button>
                <button on:click=move |_| files.set(vec![])>{move || c.t("Clear", "مسح")}</button></div>
        </Show>
        <Fields tool values/>
        <StartRow tool ready=Signal::derive(move || !files.get().is_empty()) start=Callback::new(move |_| run(c, tool, files.get_untracked(), values, results))/>
        <Results files=results/>
    }
}

#[component]
fn Links(tool: &'static Tool) -> impl IntoView {
    let c = ctx();
    let input = RwSignal::new(String::new());
    let values: Values = RwSignal::new(tool.defaults());
    let results = RwSignal::default();
    let link = tool.kind == Kind::Link;
    let preview = RwSignal::new(String::new());
    let start = Callback::new(move |_| {
        // Each line can be a link of its own.
        let list = if link { input.get_untracked().split_whitespace().map(str::to_owned).collect() } else { vec![input.get_untracked()] };
        run(c, tool, list, values, results)
    });
    if !link {
        Effect::new(move || { let text = input.get(); spawn(async move {
            let p = if text.trim().is_empty() { String::new() } else { call("qr", args! { text: text.trim() }).await.unwrap_or_default() };
            if input.try_get_untracked().is_some_and(|t| t == text) { preview.set(p) }
        }) });
    }
    view! {
        <label class="field"><span class="label">{move || if link { c.t("Link", "الرابط") } else { c.t("Link or text", "رابط أو نص") }}</span>
            <textarea rows=if link { 2 } else { 3 } dir=if link { "ltr" } else { "auto" } spellcheck="false" placeholder=if link { "https://" } else { "" } prop:value=input on:input=move |e| input.set(event_target_value(&e))></textarea></label>
        <Show when=move || !preview.get().is_empty()><img class="qr" src=preview alt="QR"/></Show>
        <Fields tool values/>
        <StartRow tool ready=Signal::derive(move || !input.get().trim().is_empty()) start/>
        <Results files=results/>
    }
}

#[component]
fn Quick(tool: &'static Tool, input: Input) -> impl IntoView {
    let c = ctx();
    let text_in = RwSignal::new(match tool.id { "color" => "#4FD6C0", "vat" | "percent" => "100", "units" => "1", _ => "" }.to_owned());
    let values: Values = RwSignal::new(tool.defaults());
    // Random results change only when asked. The rest follow every key.
    let random = matches!(tool.id, "password" | "uuid" | "draw");
    let made = RwSignal::new(Ok(String::new()));
    let make = move || made.set(quick::run(tool.id, &text_in.get_untracked(), &values.get_untracked(), c.lang.get_untracked()));
    if random && input == Input::None {
        make();
        Effect::new(move |first: Option<()>| { values.track(); if first.is_some() { make() } });
    }
    let result = Signal::derive(move || {
        if random { return made.get() }
        let t = text_in.get();
        if t.trim().is_empty() && !matches!(tool.id, "count" | "epoch") { return Ok(String::new()) }
        quick::run(tool.id, &t, &values.get(), c.lang.get())
    });
    view! {
        {match input {
            Input::None => ().into_any(),
            Input::Line => view! { <input class="line" type="text" dir="auto" spellcheck="false" aria-label=move || c.tx(tool.name) prop:value=text_in on:input=move |e| text_in.set(event_target_value(&e))/> }.into_any(),
            Input::Area => view! { <textarea rows="7" dir="auto" aria-label=move || c.t("Your text", "النص") placeholder=move || c.t("Type or paste here", "اكتب أو الصق هنا") prop:value=text_in on:input=move |e| text_in.set(event_target_value(&e))></textarea> }.into_any(),
        }}
        <Fields tool values/>
        {random.then(|| view! { <button class="start" class:primary={input != Input::None} on:click=move |_| make()><Icon name="draw"/>{move || c.t("Generate", "إنشاء")}</button> })}
        <Show when=move || tool.id == "color" && result.get().is_ok()><div class="swatch-wide" style=move || format!("background:{}", quick::parse_color(&text_in.get()).map(quick::hex).unwrap_or_default())></div></Show>
        <Output text=Signal::derive(move || result.get().unwrap_or_default())/>
        <Show when=move || result.get().is_err()><p class="error" role="alert">{move || text::error(result.get().err().unwrap_or_default(), c.lang.get())}</p></Show>
    }
}
