//! Helpers for Arabic text and the messages for error codes.
use crate::{Lang, Tx};

pub fn is_diacritic(c: char) -> bool {
    matches!(c, '\u{0610}'..='\u{061A}' | '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06DC}' | '\u{06DF}'..='\u{06E4}' | '\u{06E7}' | '\u{06E8}' | '\u{06EA}'..='\u{06ED}')
}
/// Arabic and Persian digits as 0 to 9.
pub fn western(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{660}'..='\u{669}' => (b'0' + (c as u32 - 0x660) as u8) as char,
            '\u{6F0}'..='\u{6F9}' => (b'0' + (c as u32 - 0x6F0) as u8) as char,
            _ => c,
        })
        .collect()
}
/// One spelling for search: people type أ, إ, ا and ة, ه interchangeably.
pub fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| !is_diacritic(*c) && *c != '\u{0640}')
        .map(|c| match c {
            'أ' | 'إ' | 'آ' => 'ا',
            'ة' => 'ه',
            'ى' => 'ي',
            _ => c,
        })
        .collect()
}

/// The text for an error code. A code can carry a detail after a colon.
pub fn error(code: &str, lang: Lang) -> String {
    let (key, detail) = code.split_once(':').unwrap_or((code, ""));
    let t = match key {
        "tool" => Tx("This tool isn't available.", "هذه الأداة غير متوفرة."),
        "number" => Tx("Check the number.", "تأكد من الرقم."),
        "json" => Tx("This isn't valid JSON. Check the quotes and commas.", "صيغة JSON غير صحيحة. راجع علامات الاقتباس والفواصل."),
        "decode" => Tx("This text can't be decoded.", "لا يمكن فك ترميز هذا النص."),
        "date" => Tx("Use a Unix time or a date like 2026-12-31 18:00.", "اكتب توقيت يونكس أو تاريخًا مثل 2026-12-31 18:00."),
        "color" => Tx("Use a color like #88CCFF or rgb(136, 204, 255).", "اكتب لونًا مثل #88CCFF أو rgb(136, 204, 255)."),
        "empty" => Tx("Add something first.", "أضف محتوى أولًا."),
        "option" => Tx("One of the options isn't valid.", "أحد الخيارات غير صحيح."),
        "missing-file" => Tx("The file no longer exists.", "الملف لم يعد موجودًا."),
        "type" => Tx("This tool doesn't work with this kind of file.", "هذه الأداة لا تدعم هذا النوع من الملفات."),
        "image" => Tx("The image can't be opened.", "تعذر فتح الصورة."),
        "image-size" => Tx("The image is too large.", "الصورة كبيرة جدًا."),
        "pdf" => Tx("The PDF can't be opened. It may be damaged or locked.", "تعذر فتح ملف PDF. قد يكون تالفًا أو محميًا بكلمة مرور."),
        "no-ink" => Tx("No signature was found in the picture. Try one on white paper.", "لم يتم العثور على توقيع في الصورة. جرّب صورة على ورق أبيض."),
        "pages" => Tx("Check the page numbers, for example 1-3,5.", "راجع أرقام الصفحات، مثل 1-3,5."),
        "bigger" => Tx("This file can't get any smaller.", "لا يمكن تصغير هذا الملف أكثر."),
        "foreground" => Tx("No clear subject was found in the photo.", "لم يتم العثور على عنصر واضح في الصورة."),
        "qr-long" => Tx("The text is too long for a QR code.", "النص طويل جدًا لرمز QR."),
        "need-ffmpeg" => Tx("FFmpeg is needed. Add it in Settings.", "تحتاج هذه الأداة إلى FFmpeg. أضفه من الإعدادات."),
        "need-ytdlp" => Tx("yt-dlp is needed. Add it in Settings.", "تحتاج هذه الأداة إلى yt-dlp. أضفه من الإعدادات."),
        "need-cutout" => Tx("The background model is needed. Add it in Settings.", "تحتاج هذه الأداة إلى نموذج إزالة الخلفية. أضفه من الإعدادات."),
        "need-tesseract" => Tx("Tesseract OCR is needed. See Settings.", "تحتاج هذه الأداة إلى Tesseract OCR. راجع الإعدادات."),
        "need-libreoffice" => Tx("LibreOffice is needed. See Settings.", "تحتاج هذه الأداة إلى LibreOffice. راجع الإعدادات."),
        "ocr-language" => Tx("Tesseract doesn't have this language installed.", "هذه اللغة غير مثبتة في Tesseract."),
        "no-text" => Tx("No text was found.", "لم يتم العثور على نص."),
        "fit" => Tx("The video is too long for this size.", "الفيديو أطول من أن يناسب هذا الحجم."),
        "time" => Tx("The time is past the end of the file.", "الوقت بعد نهاية الملف."),
        "few" => Tx("Add at least two files.", "أضف ملفين على الأقل."),
        "track" => Tx("The file doesn't have the needed audio or video.", "الملف لا يحتوي على الصوت أو الفيديو المطلوب."),
        "convert" => Tx("The conversion failed.", "فشل التحويل."),
        "link" => Tx("Paste a link from a supported site.", "الصق رابطًا من أحد المواقع المدعومة."),
        "video-robot" => Tx("The site thinks this connection is a robot. Turn off your VPN, or wait and try again.", "يظن الموقع أن هذا الاتصال من برنامج آلي. أوقف الـVPN أو انتظر قليلاً ثم حاول مرة أخرى."),
        "video-private" => Tx("This video needs a sign-in or is private.", "هذا الفيديو خاص أو يتطلب تسجيل الدخول."),
        "video-gone" => Tx("This video isn't available.", "هذا الفيديو غير متاح."),
        "download" => Tx("The download failed.", "فشل التنزيل."),
        "checksum" => Tx("The download was damaged, so it was deleted. Try again.", "وصل الملف تالفًا فتم حذفه. حاول مرة أخرى."),
        "network" => Tx("Check your internet connection.", "تحقق من اتصالك بالإنترنت."),
        "folder" => Tx("Choose a folder.", "اختر مجلدًا."),
        "protected" => Tx("This folder is protected.", "هذا المجلد محمي."),
        "microphone" => Tx("The microphone isn't available.", "الميكروفون غير متاح."),
        "screen" => Tx("The screen can't be captured. Check the system permissions.", "تعذر التقاط الشاشة. راجع أذونات النظام."),
        "wayland" => Tx("Recording needs an X11 session on Linux.", "يتطلب التسجيل على لينكس جلسة X11."),
        "input" => Tx("The mouse can't be controlled. Check the system permissions.", "تعذر التحكم بالفأرة. راجع أذونات النظام."),
        "lan" => Tx("No Wi-Fi or local network was found.", "لم يتم العثور على شبكة محلية أو Wi-Fi."),
        "busy" => Tx("This is already running.", "هذه العملية قيد التشغيل."),
        "cancelled" => Tx("Cancelled", "تم الإلغاء"),
        "admin" => Tx("Permission was not given, so nothing changed.", "لم يُمنح الإذن، فلم يتغير شيء."),
        "setting" => Tx("Some settings couldn't be changed. An organization may manage them.", "تعذر تغيير بعض الإعدادات. ربما تديرها مؤسسة."),
        "unpublished" => Tx("No version has been published yet.", "لم يُنشر أي إصدار بعد."),
        "update" => Tx("The update check failed.", "تعذر التحقق من التحديثات."),
        "save" => Tx("The file couldn't be saved.", "تعذر حفظ الملف."),
        _ => Tx("Something went wrong.", "حدث خطأ غير متوقع."),
    };
    let t = t.get(lang);
    if detail.trim().is_empty() { t.into() } else { format!("{t} {}", detail.trim()) }
}

#[test]
fn folding() {
    assert_eq!(fold("إِزالة"), fold("ازاله"));
    assert!(error("convert: x", Lang::Ar).ends_with(" x"));
}
