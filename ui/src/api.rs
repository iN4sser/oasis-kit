//! Calls into the desktop app and state shared by every page.
use leptos::prelude::*;
use leptos::prelude::Update;
use oasis_catalog::{Component, Lang, Tx, text, wire::*};
use serde::{Serialize, de::DeserializeOwned};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn listen_js(event: &str, f: &Closure<dyn FnMut(JsValue)>) -> Result<JsValue, JsValue>;
}

/// Calls a command of the app. Errors are codes for `text::error`.
pub async fn call<T: DeserializeOwned>(cmd: &str, args: impl Serialize) -> Result<T, String> {
    let s = serde_wasm_bindgen::Serializer::json_compatible();
    let args = args.serialize(&s).map_err(|_| "unknown")?;
    let value = invoke(cmd, args).await.map_err(|e| e.as_string().unwrap_or("unknown".into()))?;
    serde_wasm_bindgen::from_value(value).map_err(|_| "unknown".into())
}
#[macro_export]
macro_rules! args {
    ($($k:ident: $v:expr),* $(,)?) => { serde_json::json!({ $(stringify!($k): $v),* }) };
}
/// Listens for the whole life of the app.
pub fn listen<T: DeserializeOwned + 'static>(event: &'static str, mut f: impl FnMut(T) + 'static) {
    let c = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let p = js_sys::Reflect::get(&e, &"payload".into()).unwrap_or_default();
        if let Ok(v) = serde_wasm_bindgen::from_value(p) {
            f(v)
        }
    });
    leptos::task::spawn_local(async move {
        let _ = listen_js(event, &c).await;
        c.forget();
    });
}
pub fn spawn(f: impl Future<Output = ()> + 'static) {
    leptos::task::spawn_local(f)
}
pub async fn wait(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Favorites,
    Category(oasis_catalog::Category),
    Tool(&'static str),
    Library,
    Settings,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub bad: bool,
    pub text: String,
}

#[derive(Clone, Copy)]
pub struct Ctx {
    pub settings: RwSignal<Settings>,
    pub lang: Memo<Lang>,
    pub page: RwSignal<Page>,
    pub history: RwSignal<Vec<Page>>,
    pub search: RwSignal<String>,
    pub components: RwSignal<Vec<Installed>>,
    pub version: RwSignal<String>,
    pub system: RwSignal<String>,
    /// Files dropped on the window and not used yet.
    pub dropped: RwSignal<Vec<String>>,
    pub hover: RwSignal<bool>,
    pub tasks: RwSignal<std::collections::BTreeMap<String, f32>>,
    pub message: RwSignal<Option<Message>>,
    pub live: RwSignal<Live>,
    pub release: RwSignal<Option<Release>>,
}
pub fn ctx() -> Ctx {
    expect_context()
}
impl Ctx {
    pub fn t(self, en: &'static str, ar: &'static str) -> &'static str {
        Tx(en, ar).get(self.lang.get())
    }
    pub fn tx(self, t: Tx) -> &'static str {
        t.get(self.lang.get())
    }
    pub fn go(self, page: Page) {
        let now = self.page.get_untracked();
        if now != page {
            self.history.update(|h| h.push(now));
            self.page.set(page);
        }
        self.search.set(String::new());
        if let Some(e) = document().get_element_by_id("main") {
            e.set_scroll_top(0);
            // Keys now belong to the page, not to the search box that led here.
            let _ = e.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    }
    pub fn back(self) {
        let page = self.history.try_update(|h| h.pop()).flatten().unwrap_or(Page::Home);
        self.page.set(page);
    }
    pub fn say(self, text: impl Into<String>) {
        self.show(Message { bad: false, text: text.into() });
    }
    pub fn fail(self, code: &str) {
        if code != "cancelled" {
            self.show(Message { bad: true, text: text::error(code, self.lang.get_untracked()) });
        }
    }
    fn show(self, m: Message) {
        self.message.set(Some(m.clone()));
        let time = if m.bad { 6000 } else { 2200 };
        spawn(async move {
            wait(time).await;
            if self.message.get_untracked().as_ref() == Some(&m) {
                self.message.set(None);
            }
        });
    }
    /// Reports an error and returns the value of a success.
    pub fn check<T>(self, r: Result<T, String>) -> Option<T> {
        r.map_err(|e| self.fail(&e)).ok()
    }
    pub fn copy(self, text: String) {
        spawn(async move {
            if self.check(call::<()>("copy", args! { text: text }).await).is_some() {
                self.say(Tx("Copied", "تم النسخ").get(self.lang.get_untracked()));
            }
        });
    }
    pub fn change(self, f: impl FnOnce(&mut Settings)) {
        self.settings.update(f);
        let settings = self.settings.get_untracked();
        spawn(async move {
            self.check(call::<()>("save_settings", args! { settings: settings }).await);
        });
    }
    pub fn ready(self, c: Component) -> bool {
        self.components.get().iter().any(|i| i.component == c && i.ready)
    }
    pub fn progress(self, id: &str) -> Option<f32> {
        self.tasks.get().get(id).copied()
    }
    /// Runs a command whose progress shows under `id`.
    pub async fn track<T: DeserializeOwned>(self, id: &str, cmd: &str, args: impl Serialize) -> Option<T> {
        self.tasks.update(|t| {
            t.insert(id.into(), 0.);
        });
        let r = call::<T>(cmd, args).await;
        self.tasks.update(|t| {
            t.remove(id);
        });
        self.check(r)
    }
    pub fn cancel(self, id: String) {
        spawn(async move {
            let _ = call::<()>("cancel", args! { id: id }).await;
        });
    }
    pub fn install(self, c: Component) {
        spawn(async move {
            if let Some(list) = self.track(c.name(), "install_component", args! { component: c }).await {
                self.components.set(list);
                self.say(format!("{} ✓", c.name()));
            }
        });
    }
    pub fn check_updates(self, manual: bool) {
        spawn(async move {
            match call::<Option<Release>>("check_update", args! {}).await {
                Ok(Some(r)) => self.release.set(Some(r)),
                Ok(None) if manual => {
                    self.say(Tx("You have the latest version.", "لديك أحدث إصدار.").get(self.lang.get_untracked()))
                }
                // Nothing is wrong when there is no version to find yet.
                Err(e) if manual && e == "unpublished" => self.say(text::error(&e, self.lang.get_untracked())),
                Err(e) if manual => self.fail(&e),
                _ => {}
            }
        });
    }
}

pub fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned()
}
pub fn size(bytes: u64) -> String {
    let (mut x, mut i) = (bytes as f64, 0);
    while x >= 1000. && i < 4 {
        x /= 1000.;
        i += 1;
    }
    let u = ["B", "KB", "MB", "GB", "TB"][i];
    if i == 0 || x >= 100. { format!("{x:.0} {u}") } else { format!("{x:.1} {u}") }
}
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}
