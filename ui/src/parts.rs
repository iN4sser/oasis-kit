//! Small building blocks used on every page.
use crate::{api::*, icons};
use leptos::{html, prelude::*};
use leptos::prelude::Update;
use oasis_catalog::{Component, Tool, Tx};
use std::collections::BTreeMap;

#[component]
pub fn Icon(#[prop(into)] name: String) -> impl IntoView {
    let flip = matches!(name.as_str(), "back" | "next");
    view! { <svg class="icon" class:flip=flip viewBox="0 0 24 24" aria-hidden="true" inner_html=icons::path(&name)></svg> }
}

#[component]
pub fn ToolCard(tool: &'static Tool) -> impl IntoView {
    let c = ctx();
    let starred = Memo::new(move |_| c.settings.get().favorites.iter().any(|f| f == tool.id));
    view! {
        <div class=format!("tool {}", tool.category.slug())>
            <button class="tool-main" on:click=move |_| c.go(Page::Tool(tool.id))>
                <span class="tile"><Icon name=tool.id/></span>
                <span class="tool-text"><b>{move || c.tx(tool.name)}</b><small>{move || c.tx(tool.about)}</small></span>
            </button>
            <button class="star" class:on=starred aria-pressed=move || starred.get().to_string()
                aria-label=move || format!("{}: {}", c.t("Favorite", "مفضلة"), c.tx(tool.name))
                on:click=move |_| favorite(c, tool.id)><Icon name="star"/></button>
        </div>
    }
}
pub fn favorite(c: Ctx, id: &'static str) {
    c.change(|s| {
        if let Some(i) = s.favorites.iter().position(|f| f == id) {
            s.favorites.remove(i);
        } else {
            s.favorites.push(id.into());
        }
    });
}

/// A row of choices. Long lists become a menu.
#[component]
pub fn Choice(#[prop(into)] label: Signal<String>, options: Vec<(String, Tx)>, value: Signal<String>, set: Callback<String>) -> impl IntoView {
    let c = ctx();
    let name = format!("c{}", js_sys::Math::random());
    let body = if options.len() > 5 {
        view! {
            <select on:change=move |e| set.run(event_target_value(&e)) prop:value=value aria-label=label>
                {options.into_iter().map(|(v, t)| {
                    let v2 = v.clone();
                    view! { <option value=v.clone() selected=move || value.get() == v2>{move || c.tx(t)}</option> }
                }).collect_view()}
            </select>
        }.into_any()
    } else {
        view! {
            <div class="segments" role="radiogroup" aria-label=label>
                {options.into_iter().map(|(v, t)| {
                    let (a, b) = (v.clone(), v.clone());
                    view! {
                        <label class="segment">
                            <input type="radio" name=name.clone() prop:checked=move || value.get() == a on:change=move |_| set.run(b.clone())/>
                            <span>{move || c.tx(t)}</span>
                        </label>
                    }
                }).collect_view()}
            </div>
        }.into_any()
    };
    view! { <div class="field"><span class="label">{label}</span>{body}</div> }
}

/// A slider for short ranges and always a box to type in.
#[component]
pub fn Number(
    #[prop(into)] label: Signal<String>,
    min: f64,
    max: f64,
    step: f64,
    #[prop(optional)] unit: &'static str,
    value: Signal<String>,
    set: Callback<String>,
) -> impl IntoView {
    let slider = (max - min) / step <= 400.;
    view! {
        <label class="field">
            <span class="label">{label}</span>
            <span class="number">
                {slider.then(|| view! {
                    <input type="range" min=min max=max step=step prop:value=value tabindex="-1" aria-hidden="true"
                        style=move || format!("--at:{}%", (value.get().parse::<f64>().unwrap_or(min) - min) / (max - min) * 100.)
                        on:input=move |e| set.run(event_target_value(&e))/>
                })}
                <span class="box" dir="ltr">
                    <input type="number" min=min max=max step=step prop:value=value on:input=move |e| set.run(event_target_value(&e))/>
                    <span class="unit">{unit}</span>
                </span>
            </span>
        </label>
    }
}

pub type Values = RwSignal<BTreeMap<String, String>>;
/// The options of a tool, straight from the catalog.
#[component]
pub fn Fields(tool: &'static Tool, values: Values) -> impl IntoView {
    use oasis_catalog::Field;
    let c = ctx();
    let one = move |f: &'static Field| {
        let key = f.key();
        let value = Signal::derive(move || values.get().get(key).cloned().unwrap_or_default());
        let set = Callback::new(move |v: String| values.update(|m| { m.insert(key.into(), v); }));
        match f {
            Field::Choice { label, options, .. } => {
                let options = options.iter().map(|o| (o.0.to_owned(), o.1)).collect();
                view! { <Choice label=Signal::derive(move || c.tx(*label).to_owned()) options value set/> }.into_any()
            }
            Field::Number { label, min, max, step, unit, .. } => {
                view! { <Number label=Signal::derive(move || c.tx(*label).to_owned()) min=*min max=*max step=*step unit=unit value set/> }.into_any()
            }
        }
    };
    (!tool.fields.is_empty()).then(|| view! { <div class="fields">{tool.fields.iter().map(one).collect_view()}</div> })
}

/// Asks for a component a tool cannot work without.
#[component]
pub fn Needs(list: &'static [Component]) -> impl IntoView {
    let c = ctx();
    list.iter().map(|&n| view! {
        <Show when=move || !c.ready(n)>
            <div class="notice">
                <div><b>{move || format!("{} {}", c.t("One-time setup:", "إعداد لمرة واحدة:"), n.name())}</b>
                <p>{move || c.tx(n.about())}</p></div>
                <ComponentButton component=n/>
            </div>
        </Show>
    }).collect_view()
}
#[component]
pub fn ComponentButton(component: Component) -> impl IntoView {
    let c = ctx();
    view! {
        <Show when=move || c.progress(component.name()).is_some() fallback=move || view! {
            <button class="primary" on:click=move |_| if component.automatic() { c.install(component) } else { site(c, component.website()) }>
                {move || if component.automatic() { c.t("Add it", "إضافة") } else { c.t("Get it", "تحميل") }}
            </button>
        }>
            <Bar id=component.name().to_owned()/>
        </Show>
    }
}
pub fn site(c: Ctx, url: &'static str) {
    spawn(async move { c.check(call::<()>("open_site", crate::args! { url: url }).await); });
}
/// Progress with a way to stop.
#[component]
pub fn Bar(id: String) -> impl IntoView {
    let c = ctx();
    let (a, b) = (id.clone(), id.clone());
    let p = Memo::new(move |_| c.progress(&a).unwrap_or_default());
    let stopping = RwSignal::new(false);
    view! {
        <div class="bar-row">
            <div class="bar" class:busy=move || p.get() <= 0. role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow=move || (p.get() * 100.) as i32>
                <i style=move || format!("width:{:.1}%", p.get() * 100.)></i>
            </div>
            <span class="percent">{move || if p.get() > 0. { format!("{:.0}%", p.get() * 100.) } else { String::new() }}</span>
            <button disabled=move || stopping.get() on:click=move |_| {
                stopping.set(true);
                c.cancel(b.clone());
            }>{move || if stopping.get() { c.t("Stopping", "جارٍ الإيقاف") } else { c.t("Stop", "إيقاف") }}</button>
        </div>
    }
}

/// Finished files with buttons to open them.
#[component]
pub fn Results(files: RwSignal<Vec<String>>) -> impl IntoView {
    let c = ctx();
    let act = move |cmd: &'static str, path: String| spawn(async move { c.check(call::<()>(cmd, crate::args! { path: path }).await); });
    view! {
        <Show when=move || !files.get().is_empty()>
            <section class="results" aria-live="polite">
                <h2><span class="ok"><Icon name="check"/></span>{move || c.t("Done", "اكتمل")}</h2>
                <ul class="rows">
                    <For each=move || files.get() key=|f| f.clone() let:f>{
                        let (a, b) = (f.clone(), f.clone());
                        view! { <li><span class="name" dir="auto">{file_name(&f)}</span>
                            <button on:click=move |_| act("open", a.clone())><Icon name="open"/>{move || c.t("Open", "فتح")}</button>
                            <button on:click=move |_| act("reveal", b.clone())><Icon name="folder"/>{move || c.t("Show in folder", "عرض في المجلد")}</button></li> }
                    }</For>
                </ul>
            </section>
        </Show>
    }
}

/// Text with a copy button.
#[component]
pub fn Output(text: Signal<String>) -> impl IntoView {
    let c = ctx();
    view! {
        <Show when=move || !text.get().is_empty()>
            <div class="output">
                <pre dir="auto">{text}</pre>
                <button class="primary" on:click=move |_| c.copy(text.get_untracked())><Icon name="copy"/>{move || c.t("Copy", "نسخ")}</button>
            </div>
        </Show>
    }
}

/// Lets the person pick a folder. Shows the chosen one.
#[component]
pub fn FolderPicker(folder: RwSignal<String>) -> impl IntoView {
    let c = ctx();
    let pick = move |_| spawn(async move {
        if let Some(Some(f)) = c.check(call::<Option<String>>("pick_folder", crate::args! {}).await) { folder.set(f) }
    });
    view! {
        <div class="folder">
            <button class:primary=move || folder.get().is_empty() on:click=pick><Icon name="folder"/>{move || c.t("Choose folder", "اختيار مجلد")}</button>
            <span class="path" dir="ltr">{folder}</span>
        </div>
    }
}

/// A colour well with its code.
#[component]
pub fn ColorInput(#[prop(into)] label: Signal<String>, value: RwSignal<String>) -> impl IntoView {
    use oasis_catalog::quick;
    let well = move || quick::parse_color(&value.get()).map(quick::hex).unwrap_or("#000000".into()).to_lowercase();
    view! {
        <label class="field"><span class="label">{label}</span>
            <span class="color-input" dir="ltr">
                <input type="color" prop:value=well on:input=move |e| value.set(event_target_value(&e).to_uppercase())/>
                <input type="text" spellcheck="false" prop:value=value on:input=move |e| value.set(event_target_value(&e))/>
            </span>
        </label>
    }
}
pub fn focus(node: NodeRef<html::Input>) {
    if let Some(i) = node.get_untracked() {
        let _ = i.focus();
    }
}
