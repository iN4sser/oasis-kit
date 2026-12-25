//! Home, categories, library, settings and the dialogs.
use crate::{api::*, args, parts::*};
use leptos::prelude::*;
use oasis_catalog::{Category, Component, Kind, Lang, TOOLS, Tool, Tx, find, wire::*};

fn grid(list: Vec<&'static Tool>) -> impl IntoView {
    view! { <div class="grid">{list.into_iter().map(|tool| view! { <ToolCard tool/> }).collect_view()}</div> }
}

#[component]
pub fn Home() -> impl IntoView {
    let c = ctx();
    let pick = move |_| spawn(async move {
        if let Some(f) = c.check(call::<Vec<String>>("pick_files", args! { tool: "", many: true }).await) {
            if !f.is_empty() { c.dropped.set(f) }
        }
    });
    let fits = move || {
        let files = c.dropped.get();
        TOOLS.iter().filter(|t| t.fits(&c.system.get())).filter(|t| (files.len() == 1 || matches!(t.kind, Kind::File(_))) && files.iter().all(|f| t.accepts(f))).collect::<Vec<_>>()
    };
    view! {
        <section class="hero">
            <Show when=move || !c.dropped.get().is_empty() fallback=move || view! {
                <button class="dropzone" on:click=pick>
                    <span class="water"></span>
                    <h1>{move || c.t("Drop a file to see what you can do with it", "أفلت ملفًا لترى ما يمكنك فعله به")}</h1>
                    <span class="hint">{move || c.t("or click to choose one", "أو اضغط لاختيار ملف")}</span>
                </button>
            }>
                <div class="chosen">
                    <div class="chosen-head">
                        <h1>{move || { let n = c.dropped.get().len(); if n == 1 { file_name(&c.dropped.get()[0]) } else { format!("{n} {}", c.t("files", "ملفات")) } }}</h1>
                        <button on:click=move |_| c.dropped.set(vec![])><Icon name="x"/>{move || c.t("Clear", "مسح")}</button>
                    </div>
                    {move || { let l = fits(); if l.is_empty() { view! { <p class="empty">{c.t("No tool works with these files together.", "لا توجد أداة تعمل مع هذه الملفات معًا.")}</p> }.into_any() } else { grid(l).into_any() } }}
                </div>
            </Show>
        </section>
        <Show when=move || c.dropped.get().is_empty()>
            <Show when=move || !c.settings.get().favorites.is_empty()>
                <section><h2>{move || c.t("Favorites", "المفضلة")}</h2>{move || grid(starred(c))}</section>
            </Show>
            {Category::ALL.map(|k| view! {
                <section>
                    <h2><button class="heading" on:click=move |_| c.go(Page::Category(k))>{move || c.tx(k.name())}<Icon name="next"/></button></h2>
                    {grid(TOOLS.iter().filter(|t| t.category == k && t.fits(&c.system.get())).take(6).collect())}
                </section>
            }).collect_view()}
        </Show>
    }
}
fn starred(c: Ctx) -> Vec<&'static Tool> {
    c.settings.get().favorites.iter().filter_map(|f| find(f)).filter(|t| t.fits(&c.system.get())).collect()
}
#[component]
pub fn Favorites() -> impl IntoView {
    let c = ctx();
    view! {
        <h1>{move || c.t("Favorites", "المفضلة")}</h1>
        {move || { let l = starred(c); if l.is_empty() { view! { <p class="empty">{c.t("Press the star next to a tool to keep it here.", "اضغط النجمة بجانب أي أداة لتظهر هنا.")}</p> }.into_any() } else { grid(l).into_any() } }}
    }
}
#[component]
pub fn CategoryPage(category: Category) -> impl IntoView {
    let c = ctx();
    view! { <h1>{move || c.tx(category.name())}</h1>{grid(TOOLS.iter().filter(|t| t.category == category && t.fits(&c.system.get())).collect())} }
}
#[component]
pub fn Found() -> impl IntoView {
    let c = ctx();
    move || {
        let q = c.search.get();
        let l: Vec<_> = oasis_catalog::search(&q).into_iter().filter(|t| t.fits(&c.system.get())).collect();
        if l.is_empty() {
            view! { <p class="empty">{format!("{} “{q}”", c.t("Nothing found for", "لا توجد نتائج لـ"))}</p> }.into_any()
        } else {
            grid(l).into_any()
        }
    }
}

#[component]
pub fn Library() -> impl IntoView {
    let c = ctx();
    let files = RwSignal::<Vec<Entry>>::default();
    let kind = RwSignal::new(String::new());
    let load = move || spawn(async move { if let Some(l) = c.check(call("library", args! {}).await) { files.set(l) } });
    load();
    let shown = move || files.get().into_iter().filter(|f| kind.get().is_empty() || f.folder == kind.get()).take(300).collect::<Vec<_>>();
    let act = move |cmd: &'static str, path: String| spawn(async move { c.check(call::<()>(cmd, args! { path: path }).await); });
    let kinds = [("", Tx("All", "الكل")), ("Videos", Tx("Videos", "فيديو")), ("Audio", Tx("Audio", "صوت")), ("Images", Tx("Images", "صور")), ("Documents", Tx("Documents", "مستندات")), ("Phone", Tx("From phone", "من الجوال"))];
    view! {
        <div class="title-row"><h1>{move || c.t("My files", "ملفاتي")}</h1>
            <button on:click=move |_| spawn(async move { c.check(call::<()>("open_output", args! {}).await); })><Icon name="folder"/>{move || c.t("Open folder", "فتح المجلد")}</button></div>
        <div class="filters">{kinds.map(|(k, t)| view! { <button class:on=move || kind.get() == k aria-pressed=move || (kind.get() == k).to_string() on:click=move |_| kind.set(k.into())>{move || c.tx(t)}</button> }).collect_view()}</div>
        <Show when=move || !shown().is_empty() fallback=move || view! { <p class="empty">{move || c.t("Finished files appear here.", "تظهر الملفات المكتملة هنا.")}</p> }>
            <ul class="rows library">
                <For each=shown key=|f| (f.path.clone(), f.modified) let:f>{
                    let (a, b, d) = (f.path.clone(), f.path.clone(), f.path.clone());
                    let thumb = RwSignal::new(String::new());
                    if f.folder == "Images" && f.size < 30_000_000 {
                        let path = f.path.clone();
                        spawn(async move { if let Ok(t) = call::<String>("thumbnail", args! { path: path }).await { thumb.set(t) } });
                    }
                    let icon = match f.folder.as_str() { "Videos" => "_video", "Audio" => "_audio", "Images" => "_image", "Phone" => "_phone", _ => "_document" };
                    view! { <li>
                        <span class="thumb">{move || if thumb.get().is_empty() { view! { <Icon name=icon/> }.into_any() } else { view! { <img src=thumb.get() alt=""/> }.into_any() }}</span>
                        <span class="name" dir="auto">{f.name.clone()}<small dir="ltr">{size(f.size)}</small></span>
                        <button on:click=move |_| act("open", a.clone())><Icon name="open"/>{move || c.t("Open", "فتح")}</button>
                        <button class="round" on:click=move |_| act("reveal", b.clone()) aria-label=move || c.t("Show in folder", "عرض في المجلد") title=move || c.t("Show in folder", "عرض في المجلد")><Icon name="folder"/></button>
                        <button class="round" aria-label=move || c.t("Move to trash", "نقل إلى سلة المهملات") title=move || c.t("Move to trash", "نقل إلى سلة المهملات")
                            on:click=move |_| { let p = vec![d.clone()]; spawn(async move { c.check(call::<()>("trash_results", args! { paths: p }).await); load(); }) }><Icon name="trash"/></button>
                    </li> }
                }</For>
            </ul>
        </Show>
    }
}

const REPO: &str = env!("CARGO_PKG_REPOSITORY");
#[component]
pub fn SettingsPage() -> impl IntoView {
    let c = ctx();
    let lang = Signal::derive(move || if c.lang.get() == Lang::Ar { "ar" } else { "en" }.to_owned());
    let theme = Signal::derive(move || c.settings.get().theme);
    let folder = RwSignal::new(c.settings.get_untracked().output);
    Effect::new(move |first: Option<()>| { let f = folder.get(); if first.is_some() && f != c.settings.get_untracked().output { c.change(|s| s.output = f) } });
    let guide = move || if c.lang.get_untracked() == Lang::Ar { concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/ar/tutorial.md") } else { concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/main/docs/en/tutorial.md") };
    view! {
        <h1>{move || c.t("Settings", "الإعدادات")}</h1>
        <div class="settings">
            <section class="fields">
                <Choice label=Signal::derive(move || c.t("Language", "اللغة").to_owned()) options=vec![("en".into(), Tx("English", "English")), ("ar".into(), Tx("العربية", "العربية"))]
                    value=lang set=Callback::new(move |v: String| c.change(|s| s.lang = Some(if v == "ar" { Lang::Ar } else { Lang::En })))/>
                <Choice label=Signal::derive(move || c.t("Look", "المظهر").to_owned()) options=vec![("dark".into(), Tx("Night", "ليلي")), ("light".into(), Tx("Day", "نهاري")), ("auto".into(), Tx("Same as system", "حسب النظام"))]
                    value=theme set=Callback::new(move |v: String| c.change(|s| s.theme = v))/>
                <div class="field"><span class="label">{move || c.t("Save results in", "حفظ النتائج في")}</span><FolderPicker folder/></div>
            </section>
            <section>
                <h2>{move || c.t("Components", "المكونات")}</h2>
                <p class="soft">{move || c.t("Free programs that some tools use. Add only what you need.", "برامج مجانية تستخدمها بعض الأدوات. أضف ما تحتاجه فقط.")}</p>
                <ul class="rows">
                    {Component::ALL.map(|k| {
                        let info = move || c.components.get().into_iter().find(|i| i.component == k);
                        view! { <li><span class="name"><b>{k.name()}</b><small>{move || c.tx(k.about())}</small></span>
                            <Show when=move || info().is_some_and(|i| i.ready) && c.progress(k.name()).is_none() fallback=move || view! { <ComponentButton component=k/> }>
                                <span class="ready"><Icon name="check"/><span dir="ltr">{move || info().and_then(|i| i.version)}</span></span>
                                <Show when=move || k == Component::Ytdlp><button on:click=move |_| c.install(k)>{move || c.t("Update", "تحديث")}</button></Show>
                            </Show></li> }
                    }).collect_view()}
                </ul>
            </section>
            <section>
                <h2>{move || c.t("Updates", "التحديثات")}</h2>
                <label class="check"><input type="checkbox" prop:checked=move || c.settings.get().check_updates on:change=move |e| { let on = event_target_checked(&e); c.change(|s| s.check_updates = on) }/>
                    {move || c.t("Look for a new version when the app opens", "البحث عن إصدار جديد عند فتح التطبيق")}</label>
                <div class="actions"><button on:click=move |_| c.check_updates(true)><Icon name="loop"/>{move || c.t("Check now", "تحقق الآن")}</button>
                    <span class="soft">{move || c.t("Version", "الإصدار")}" "<span dir="ltr">{c.version}</span></span></div>
            </section>
            <section>
                <h2>{move || c.t("Help", "المساعدة")}</h2>
                <div class="actions">
                    <button on:click=move |_| site(c, guide())>{move || c.t("Tutorial", "الشرح")}</button>
                    <button on:click=move |_| site(c, concat!(env!("CARGO_PKG_REPOSITORY"), "/issues"))>{move || c.t("Report a problem", "الإبلاغ عن مشكلة")}</button>
                    <button on:click=move |_| site(c, REPO)>"GitHub"</button>
                </div>
                <p class="soft">{move || c.t("Free and open source under the MIT license.", "مجاني ومفتوح المصدر برخصة MIT.")}</p>
            </section>
        </div>
    }
}
#[component]
pub fn Welcome() -> impl IntoView {
    let c = ctx();
    let step = RwSignal::new(0);
    let done = move || c.change(|s| s.welcomed = true);
    view! {
        <div class="cover"><div class="dialog welcome" role="dialog" aria-modal="true" aria-labelledby="w">
            <Show when=move || step.get() == 0 fallback=move || view! {
                <h1 id="w">{move || c.t("Three things to know", "ثلاثة أشياء تهمك")}</h1>
                <ol class="steps">
                    <li>{move || c.t("Drop a file on the window. Oasis Kit shows every tool that works with it.", "أفلت ملفًا على النافذة وسيعرض لك Oasis Kit كل أداة تناسبه.")}</li>
                    <li>{move || c.t("Your originals never change. Results go to My files.", "لا تتغير ملفاتك الأصلية أبدًا. تجد النتائج في ملفاتي.")}</li>
                    <li>{move || c.t("Video tools need FFmpeg. You can add it now or later.", "تحتاج أدوات الفيديو إلى FFmpeg. يمكنك إضافته الآن أو لاحقًا.")}</li>
                </ol>
                <Needs list=&[Component::Ffmpeg]/>
                <div class="actions end"><button class="primary" on:click=move |_| done()>{move || c.t("Start using Oasis Kit", "ابدأ الاستخدام")}</button></div>
            }>
                <img src="icon.svg" alt="" width="96" height="96"/>
                <h1 id="w">"Oasis Kit"</h1>
                <p>"Choose your language"<br/><span lang="ar" dir="rtl">"اختر لغتك"</span></p>
                <div class="languages">
                    <button class="primary" on:click=move |_| { c.change(|s| s.lang = Some(Lang::En)); step.set(1) }>"English"</button>
                    <button class="primary" lang="ar" on:click=move |_| { c.change(|s| s.lang = Some(Lang::Ar)); step.set(1) }>"العربية"</button>
                </div>
            </Show>
        </div></div>
    }
}
#[component]
pub fn UpdateBox() -> impl IntoView {
    let c = ctx();
    let release = move || c.release.get();
    let install = move |_| spawn(async move { c.track::<()>("update", "install_update", args! {}).await; });
    view! {
        <div class="cover"><div class="dialog" role="dialog" aria-modal="true" aria-labelledby="u">
            <h1 id="u">{move || c.t("A new version is ready", "يتوفر إصدار جديد")}</h1>
            <p><span dir="ltr">{move || format!("{} → {}", c.version.get(), release().map(|r| r.version).unwrap_or_default())}</span></p>
            <pre class="notes" dir="auto">{move || release().map(|r| r.notes)}</pre>
            <Show when=move || c.progress("update").is_none() fallback=move || view! {
                <div class="bar"><i style=move || format!("width:{:.0}%", c.progress("update").unwrap_or_default() * 100.)></i></div>
                <p class="soft">{move || c.t("Oasis Kit restarts on its own when it is done.", "سيعاد تشغيل Oasis Kit تلقائيًا عند الانتهاء.")}</p>
            }>
                <div class="actions end">
                    <button on:click=move |_| c.release.set(None)>{move || c.t("Later", "لاحقًا")}</button>
                    <Show when=move || release().is_some_and(|r| r.automatic) fallback=move || view! {
                        <button class="primary" on:click=move |_| site(c, concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest"))>{move || c.t("Open download page", "فتح صفحة التنزيل")}</button>
                    }><button class="primary" on:click=install>{move || c.t("Update and restart", "تحديث وإعادة تشغيل")}</button></Show>
                </div>
            </Show>
        </div></div>
    }
}
