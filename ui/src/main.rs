//! The interface of Oasis Kit.
mod api;
mod icons;
mod pages;
mod panels;
mod pdf;
mod parts;
mod runner;

use api::*;
use leptos::{ev, html, prelude::*};
use leptos::prelude::Update;
use oasis_catalog::{Category, Lang, wire::*};
use parts::*;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

fn system_lang() -> Lang {
    if window().navigator().language().is_some_and(|l| l.starts_with("ar")) { Lang::Ar } else { Lang::En }
}

#[component]
fn App() -> impl IntoView {
    let settings = RwSignal::new(Settings::default());
    let c = Ctx {
        settings,
        lang: Memo::new(move |_| settings.get().lang.unwrap_or_else(system_lang)),
        page: RwSignal::new(Page::Home),
        history: RwSignal::default(),
        search: RwSignal::default(),
        components: RwSignal::default(),
        version: RwSignal::default(),
        system: RwSignal::default(),
        dropped: RwSignal::default(),
        hover: RwSignal::new(false),
        tasks: RwSignal::default(),
        message: RwSignal::new(None),
        live: RwSignal::default(),
        release: RwSignal::new(None),
    };
    provide_context(c);
    let loaded = RwSignal::new(false);
    spawn(async move {
        match call::<Start>("start", args! {}).await {
            Ok(s) => {
                c.version.set(s.version);
                c.system.set(s.system);
                c.components.set(s.components);
                let check = s.settings.check_updates;
                c.settings.set(s.settings);
                if check {
                    c.check_updates(false);
                }
            }
            Err(e) => c.fail(&e),
        }
        loaded.set(true);
    });
    listen::<oasis_catalog::wire::Update>("task", move |u| c.tasks.update(|t| {
        // Late news about a finished task must not bring it back.
        if let Some(p) = t.get_mut(&u.id) { *p = u.progress }
    }));
    listen::<String>("clip", move |f| if f.is_empty() { c.fail("save") } else { c.say(format!("{} {}", c.t("Clip saved:", "تم حفظ المقطع:"), file_name(&f))) });
    #[derive(serde::Deserialize)]
    struct Drop { paths: Vec<String> }
    listen::<Drop>("tauri://drag-drop", move |d| { c.hover.set(false); if !d.paths.is_empty() { c.dropped.set(d.paths) } });
    listen::<serde_json::Value>("tauri://drag-enter", move |_| c.hover.set(true));
    listen::<serde_json::Value>("tauri://drag-leave", move |_| c.hover.set(false));
    // Follows what runs in the background, faster while recording a voice.
    spawn(async move {
        loop {
            if let Ok(l) = call::<Live>("live", args! {}).await {
                if l != c.live.get_untracked() { c.live.set(l.clone()) }
                wait(if l.voice.is_some() { 80 } else { 700 }).await;
            } else {
                wait(2000).await;
            }
        }
    });
    Effect::new(move || {
        let html = document().document_element().unwrap();
        let ar = c.lang.get() == Lang::Ar;
        let _ = html.set_attribute("lang", if ar { "ar" } else { "en" });
        let _ = html.set_attribute("dir", if ar { "rtl" } else { "ltr" });
        let _ = html.set_attribute("data-theme", &c.settings.get().theme);
    });
    // A dialog keeps the keyboard to itself.
    let busy = move || !c.settings.get().welcomed || c.release.get().is_some();
    let search = NodeRef::<html::Input>::new();
    let keys = window_event_listener(ev::keydown, move |e| {
        let typing = event_target::<web_sys::Element>(&e).closest("input,textarea,select").ok().flatten().is_some();
        if (e.ctrl_key() || e.meta_key()) && e.key().eq_ignore_ascii_case("k") && !busy() {
            e.prevent_default();
            parts::focus(search);
        } else if e.key() == "Escape" && !busy() {
            if !c.search.get_untracked().is_empty() { c.search.set(String::new()) } else if !typing { c.back() }
        }
    });
    on_cleanup(move || keys.remove());

    let page = move || match c.page.get() {
        Page::Home => view! { <pages::Home/> }.into_any(),
        Page::Favorites => view! { <pages::Favorites/> }.into_any(),
        Page::Category(k) => view! { <pages::CategoryPage category=k/> }.into_any(),
        Page::Tool(id) => view! { <runner::ToolPage id/> }.into_any(),
        Page::Library => view! { <pages::Library/> }.into_any(),
        Page::Settings => view! { <pages::SettingsPage/> }.into_any(),
    };
    view! {
        <Show when=move || loaded.get()>
            <div class="app" inert=busy>
                <Sidebar/>
                <div class="content">
                    <header class="top">
                        <Show when=move || c.page.get() != Page::Home>
                            <button class="round" on:click=move |_| c.back() aria-label=move || c.t("Back", "رجوع")><Icon name="back"/></button>
                        </Show>
                        <div class="search">
                            <Icon name="search"/>
                            <input node_ref=search type="search" placeholder=move || c.t("Search 80+ tools", "ابحث في أكثر من 80 أداة")
                                aria-label=move || c.t("Search tools", "البحث في الأدوات") prop:value=c.search
                                on:input=move |e| c.search.set(event_target_value(&e))
                                on:keydown=move |e| if e.key() == "Enter" {
                                    let q = c.search.get_untracked();
                                    if let Some(t) = oasis_catalog::search(&q).iter().find(|t| t.fits(&c.system.get_untracked())) { c.go(Page::Tool(t.id)) }
                                }/>
                            <kbd dir="ltr">{move || if c.system.get() == "macos" { "⌘ K" } else { "Ctrl K" }}</kbd>
                        </div>
                        <Running/>
                    </header>
                    <main id="main" tabindex="-1">
                        <Show when=move || c.search.get().trim().is_empty() fallback=|| view! { <pages::Found/> }>
                            {page}
                        </Show>
                    </main>
                </div>
            </div>
            <Show when=move || !c.settings.get().welcomed><pages::Welcome/></Show>
            <Show when=move || c.release.get().is_some()><pages::UpdateBox/></Show>
        </Show>
        <Show when=move || c.hover.get()><div class="drop-cover"><div><Icon name="plus"/>{move || c.t("Drop the files here", "أفلت الملفات هنا")}</div></div></Show>
        <div class="toasts" role="status" aria-live="polite">
            {move || c.message.get().map(|m| view! { <div class="toast" class:bad=m.bad><Icon name=if m.bad { "warn" } else { "check" }/><span dir="auto">{m.text}</span></div> })}
        </div>
    }
}

/// What is recording or sharing right now, always in sight.
#[component]
fn Running() -> impl IntoView {
    let c = ctx();
    let item = move |on: bool, id: &'static str, text: String| on.then(|| view! {
        <button class="live" on:click=move |_| c.go(Page::Tool(id))><i></i>{text}</button>
    });
    move || {
        let l = c.live.get();
        view! {
            {item(l.voice.is_some(), "record-voice", clock(l.voice.unwrap_or(0)))}
            {item(l.screen.is_some(), "record-screen", clock(l.screen.unwrap_or(0)))}
            {item(l.replay.is_some(), "clips", format!("{} {}", c.t("Clips", "اللقطات"), clock(l.replay.unwrap_or(0))))}
            {item(l.clicks.is_some(), "clicker", l.clicks.unwrap_or(0).to_string())}
        }
    }
}

#[component]
fn Sidebar() -> impl IntoView {
    let c = ctx();
    let link = move |page: Page, icon: String, name: (&'static str, &'static str)| {
        let on = move || c.page.get() == page || matches!((c.page.get(), page), (Page::Tool(id), Page::Category(k)) if oasis_catalog::find(id).is_some_and(|t| t.category == k));
        view! {
            <button class="nav" class:on=on aria-current=move || on().then_some("page") on:click=move |_| c.go(page) title=move || c.t(name.0, name.1)>
                <Icon name=icon/><span>{move || c.t(name.0, name.1)}</span>
            </button>
        }
    };
    view! {
        <nav class="side" aria-label=move || c.t("Main", "الرئيسية")>
            <div class="brand"><img src="icon.svg" alt="" width="34" height="34"/><b>"Oasis Kit"</b></div>
            {link(Page::Home, "home".into(), ("Home", "الرئيسية"))}
            {link(Page::Favorites, "star".into(), ("Favorites", "المفضلة"))}
            {link(Page::Library, "library".into(), ("My files", "ملفاتي"))}
            <hr/>
            <div class="nav-scroll">
                {Category::ALL.map(|k| link(Page::Category(k), format!("_{}", k.slug()), (k.name().0, k.name().1))).collect_view()}
            </div>
            <hr/>
            <button class="nav" on:click=move |_| { let l = if c.lang.get_untracked() == Lang::Ar { Lang::En } else { Lang::Ar }; c.change(|s| s.lang = Some(l)) }>
                <Icon name="globe"/><span lang=move || c.t("ar", "en")>{move || c.t("العربية", "English")}</span>
            </button>
            {link(Page::Settings, "settings".into(), ("Settings", "الإعدادات"))}
        </nav>
    }
}
