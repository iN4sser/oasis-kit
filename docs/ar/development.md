<div dir="rtl">

# البناء من المصدر

[English](../en/development.md)

تحتاج إلى نسخة مستقرة حديثة من Rust. على لينكس شغّل <code dir="ltr">.github/linux-packages.sh</code> لتثبيت مكتبات النظام. على Windows ثبّت Microsoft C++ Build Tools. وعلى ماك شغّل <code dir="ltr">xcode-select --install</code>.

<div dir="ltr">

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk tauri-cli --locked
```

</div>

<div dir="ltr">

```sh
git clone https://github.com/iN4sser/oasis-kit
cd oasis-kit/app
cargo tauri dev
```

</div>

تتحدث النافذة تلقائيًا عند تعديل الواجهة.

## ترتيب المشروع

| المجلد | محتواه |
| --- | --- |
| `crates/catalog` | كل أداة مع خياراتها وخطواتها ونصوصها باللغتين، وأدوات النص والألوان. لا يحتوي على ما يخص نظامًا معينًا، فيستخدمه البرنامج والواجهة معًا |
| `crates/engine` | العمل الفعلي: FFmpeg والصور وPDF والتنزيل والملفات وصفحة الجوال والشاشة |
| `app` | نافذة Tauri والتحديثات وسطر الأوامر |
| `ui` | الواجهة، مكتوبة بـ Leptos وتُحوَّل إلى WebAssembly |

## إضافة أداة

1. صِفها في <code dir="ltr">crates/catalog/src/tools.rs</code> بالعربية والإنجليزية، فتظهر صفحتها تلقائيًا.
2. اكتب عملها في الملف المناسب داخل <code dir="ltr">crates/engine/src</code>.
3. أضف أيقونتها في <code dir="ltr">ui/src/icons.rs</code>.
4. شغّل <code dir="ltr">cargo run -p oasis-catalog --example tools_doc</code> لتجديد دليل الأدوات.

تمر الاختبارات على كل أداة وكل خيار، فتُختبر الأداة الجديدة بمجرد إضافتها إلى القائمة.

## الاختبارات

<div dir="ltr">

```sh
cargo test --workspace --exclude oasis-ui
xvfb-run cargo test --workspace --exclude oasis-ui --test system -- --ignored
```

</div>

تُتجاوز الاختبارات التي تحتاج إلى FFmpeg أو Tesseract أو LibreOffice إذا لم تكن مثبتة. اضبط <code dir="ltr">OASIS_KIT_TEST_ALL=1</code> لتفشل بدلًا من ذلك.

## المثبّتات

<div dir="ltr">

```sh
cargo tauri build --config tauri.trial.json
```

</div>

شغّل الأمر داخل مجلد `app`، وستجد الملفات في <code dir="ltr">target/release/bundle</code>. أما الإصدارات الفعلية فيوقّعها ويبنيها GitHub، راجع [التحديثات](updates.md).

## متغيرات مفيدة

| الاسم | الغرض |
| --- | --- |
| `OASIS_KIT_HOME` | جمع الإعدادات والمكونات في مجلد واحد |
| `OASIS_KIT_ADDRESS` | العنوان الذي تستخدمه صفحة الجوال عندما يكون للكمبيوتر أكثر من شبكة |

</div>
