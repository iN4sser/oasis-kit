//! What the system optimizer offers. The engine knows how each one is done.
//! Every setting is one that Windows or macOS has itself, and each can be undone.
use crate::Tx;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aim {
    Speed,
    Privacy,
}
pub struct Tweak {
    pub id: &'static str,
    /// "windows" or "macos".
    pub system: &'static str,
    pub aim: Aim,
    pub name: Tx,
    pub about: Tx,
    /// Chosen by "Choose recommended": nothing useful is lost.
    pub good: bool,
    /// Belongs to the whole computer, so the system asks for permission.
    pub admin: bool,
}
pub struct Sweep {
    pub id: &'static str,
    pub system: &'static str,
    pub name: Tx,
    pub about: Tx,
    pub good: bool,
}

const fn tweak(id: &'static str, system: &'static str, aim: Aim, name: Tx, about: Tx, good: bool, admin: bool) -> Tweak {
    Tweak { id, system, aim, name, about, good, admin }
}
const fn sweep(id: &'static str, system: &'static str, name: Tx, about: Tx, good: bool) -> Sweep {
    Sweep { id, system, name, about, good }
}
use Aim::{Privacy, Speed};
const WIN: &str = "windows";
const MAC: &str = "macos";

#[rustfmt::skip]
pub const TWEAKS: &[Tweak] = &[
    tweak("win-menus", WIN, Speed, Tx("Open menus faster", "فتح القوائم أسرع"), Tx("Shortens the wait before a menu appears.", "يقصّر الانتظار قبل ظهور القائمة."), true, false),
    tweak("win-transparency", WIN, Speed, Tx("Turn off transparency", "إيقاف الشفافية"), Tx("Less work for the graphics chip. Windows and the taskbar become solid.", "يخفف العمل عن معالج الرسوميات، وتصبح النوافذ وشريط المهام بلون ثابت."), true, false),
    tweak("win-animation", WIN, Speed, Tx("Turn off window animations", "إيقاف حركة النوافذ"), Tx("Windows open and close at once.", "تفتح النوافذ وتغلق فورًا."), false, false),
    tweak("win-recording", WIN, Speed, Tx("Turn off game recording", "إيقاف تسجيل الألعاب"), Tx("Stops Windows from recording games in the background. Game Bar can't record then.", "يمنع Windows من تسجيل الألعاب في الخلفية. لن يتمكن Game Bar من التسجيل بعدها."), false, false),
    tweak("win-sharing", WIN, Speed, Tx("Don't share updates with other computers", "عدم مشاركة التحديثات مع أجهزة أخرى"), Tx("Windows stops sending updates you downloaded to other computers.", "يتوقف Windows عن إرسال التحديثات التي نزّلتها إلى أجهزة أخرى."), true, true),

    tweak("win-diagnostics", WIN, Privacy, Tx("Send only required diagnostic data", "إرسال بيانات التشخيص المطلوبة فقط"), Tx("The least that Windows Home and Pro allow. Settings will say that an organization manages this. The Insider program needs it off.", "أقل ما يسمح به Windows Home وPro. ستذكر الإعدادات أن مؤسسة تدير هذا الخيار. برنامج Insider يحتاج إلى إيقافه."), true, true),
    tweak("win-ads", WIN, Privacy, Tx("Turn off the advertising ID", "إيقاف معرّف الإعلانات"), Tx("Apps can't use it to follow you from one app to the next.", "لا تستطيع التطبيقات استخدامه لتتبعك من تطبيق إلى آخر."), true, false),
    tweak("win-tailored", WIN, Privacy, Tx("Turn off tailored experiences", "إيقاف التجارب المخصصة"), Tx("Microsoft doesn't use your diagnostic data for tips and ads.", "لا تستخدم Microsoft بيانات التشخيص الخاصة بك للنصائح والإعلانات."), true, false),
    tweak("win-suggestions", WIN, Privacy, Tx("Turn off suggestions and ads in Windows", "إيقاف الاقتراحات والإعلانات في Windows"), Tx("In the Start menu, Settings, File Explorer and notifications. Suggested apps are not installed either.", "في قائمة ابدأ والإعدادات ومستكشف الملفات والإشعارات. ولا تُثبّت التطبيقات المقترحة أيضًا."), true, false),
    tweak("win-activity", WIN, Privacy, Tx("Turn off activity history", "إيقاف سجل النشاط"), Tx("Windows doesn't collect what you opened or send it to Microsoft.", "لا يجمع Windows ما فتحته ولا يرسله إلى Microsoft."), true, true),
    tweak("win-typing", WIN, Privacy, Tx("Don't learn from my typing", "عدم التعلم من كتابتي"), Tx("Windows doesn't build a personal dictionary from what you type and write.", "لا ينشئ Windows قاموسًا شخصيًا مما تكتبه."), true, false),
    tweak("win-language", WIN, Privacy, Tx("Hide my language list from websites", "إخفاء قائمة لغاتي عن المواقع"), Tx("Websites can't read the languages set in Windows.", "لا تستطيع المواقع قراءة اللغات المضبوطة في Windows."), true, false),
    tweak("win-feedback", WIN, Privacy, Tx("Stop feedback requests", "إيقاف طلبات التقييم"), Tx("Windows doesn't ask what you think of it.", "لا يسألك Windows عن رأيك فيه."), true, false),
    tweak("win-launches", WIN, Privacy, Tx("Don't track the apps I open", "عدم تتبع التطبيقات التي أفتحها"), Tx("Start no longer shows your most used apps.", "لن تعرض قائمة ابدأ أكثر التطبيقات استخدامًا."), false, false),
    tweak("win-speech", WIN, Privacy, Tx("Turn off online speech recognition", "إيقاف التعرف على الكلام عبر الإنترنت"), Tx("Your voice isn't sent to Microsoft. Voice typing stops working.", "لا يُرسل صوتك إلى Microsoft. تتوقف الكتابة بالصوت عن العمل."), false, false),
    tweak("win-recall", WIN, Privacy, Tx("Turn off Recall", "إيقاف Recall"), Tx("Windows doesn't save pictures of your screen. Pictures it already saved are deleted and can't come back.", "لا يحفظ Windows صورًا من شاشتك. الصور المحفوظة سابقًا تُحذف ولا يمكن استعادتها."), false, true),

    tweak("mac-windows", MAC, Speed, Tx("Open windows without animation", "فتح النوافذ دون حركة"), Tx("Works in each app after you open it again.", "يعمل في كل تطبيق بعد إعادة فتحه."), true, false),
    tweak("mac-dock", MAC, Speed, Tx("Faster Dock and Mission Control", "Dock وMission Control أسرع"), Tx("Shorter animations. The Dock restarts for a moment.", "حركة أقصر. يعيد Dock التشغيل للحظة."), true, false),
    tweak("mac-finder", MAC, Speed, Tx("Turn off Finder animations", "إيقاف حركة Finder"), Tx("Finder restarts for a moment.", "يعيد Finder التشغيل للحظة."), false, false),
    tweak("mac-network", MAC, Speed, Tx("Browse network folders faster", "تصفح مجلدات الشبكة أسرع"), Tx("Finder doesn't leave .DS_Store files there. Works after you log in again.", "لا يترك Finder ملفات .DS_Store فيها. يعمل بعد تسجيل الدخول من جديد."), true, false),

    tweak("mac-diagnostics", MAC, Privacy, Tx("Don't send Mac analytics", "عدم إرسال تحليلات Mac"), Tx("Crash and usage reports aren't sent to Apple or to app developers.", "لا تُرسل تقارير الأعطال والاستخدام إلى Apple أو مطوري التطبيقات."), true, true),
    tweak("mac-siri", MAC, Privacy, Tx("Don't share Siri recordings", "عدم مشاركة تسجيلات Siri"), Tx("Apple doesn't keep your Siri and dictation audio to improve them.", "لا تحتفظ Apple بصوتك في Siri والإملاء لتحسينهما."), true, false),
    tweak("mac-ads", MAC, Privacy, Tx("Turn off personalized Apple ads", "إيقاف إعلانات Apple المخصصة"), Tx("In the App Store, News and Stocks.", "في App Store وNews وStocks."), true, false),
];

#[rustfmt::skip]
pub const SWEEPS: &[Sweep] = &[
    sweep("temp", WIN, Tx("Temporary files", "الملفات المؤقتة"), Tx("Left by apps and installers, and not touched for a day.", "تركتها التطبيقات وبرامج التثبيت، ولم تُستخدم منذ يوم."), true),
    sweep("apps", MAC, Tx("App caches", "ذاكرة التطبيقات المؤقتة"), Tx("Not touched for a day. Apps make them again when they need them.", "لم تُستخدم منذ يوم. تنشئها التطبيقات من جديد عند الحاجة."), true),
    sweep("browsers", WIN, Tx("Browser caches", "ذاكرة المتصفحات المؤقتة"), Tx("Chrome, Edge, Brave and Firefox. You stay signed in, and your history stays.", "Chrome وEdge وBrave وFirefox. تبقى مسجل الدخول ويبقى السجل."), true),
    sweep("browsers", MAC, Tx("Browser caches", "ذاكرة المتصفحات المؤقتة"), Tx("Chrome, Edge, Brave and Firefox. You stay signed in, and your history stays.", "Chrome وEdge وBrave وFirefox. تبقى مسجل الدخول ويبقى السجل."), true),
    sweep("reports", WIN, Tx("Crash reports", "تقارير الأعطال"), Tx("Older than a day.", "أقدم من يوم."), true),
    sweep("reports", MAC, Tx("Logs and crash reports", "السجلات وتقارير الأعطال"), Tx("Older than a day.", "أقدم من يوم."), true),
    sweep("shaders", WIN, Tx("Graphics cache", "ذاكرة الرسوميات المؤقتة"), Tx("Helps when a game shows wrong graphics. Games may start slowly the next time.", "يفيد عند ظهور رسوميات خاطئة في لعبة. قد تبدأ الألعاب ببطء في المرة التالية."), false),
    sweep("xcode", MAC, Tx("Xcode build files", "ملفات البناء في Xcode"), Tx("Xcode builds them again, so the next build is slow.", "ينشئها Xcode من جديد، لذلك يكون البناء التالي بطيئًا."), false),
    sweep("trash", WIN, Tx("Recycle Bin", "سلة المحذوفات"), Tx("Everything in it is deleted for good.", "يُحذف كل ما فيها نهائيًا."), false),
];

pub fn find(id: &str) -> Option<&'static Tweak> {
    TWEAKS.iter().find(|t| t.id == id)
}

#[test]
fn lists_are_sound() {
    for (i, t) in TWEAKS.iter().enumerate() {
        assert!(TWEAKS[..i].iter().all(|o| o.id != t.id), "{}", t.id);
        assert!(t.name.1.chars().any(|c| c > '\u{600}') && t.about.1.chars().any(|c| c > '\u{600}'), "{}", t.id);
        assert!(t.id.starts_with(if t.system == WIN { "win-" } else { "mac-" }));
    }
}
