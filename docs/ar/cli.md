<div dir="rtl">

# سطر الأوامر

[English](../en/cli.md)

البرنامج الذي ثبّتّه أمر أيضًا. يفتح النافذة إذا كتبته وحده، وإذا أضفت إليه كلمات شغّل أداة واحدة وكتب مسار كل نتيجة.

<div dir="ltr">

```sh
oasis-kit list
oasis-kit run <tool> <file or link>... [option=value]
oasis-kit add ffmpeg
```

</div>

يعرض `list` كل أداة مع خياراتها، وتجد الأسماء نفسها في [دليل الأدوات](tools.md). ويقبل `add` إحدى الكلمات `ffmpeg` أو `ytdlp` أو `cutout`.

## أمثلة

<div dir="ltr">

```sh
oasis-kit run img-resize photo.jpg edge=800
oasis-kit run compress trip.mp4 level=33 output=~/Desktop
oasis-kit run pdf-merge one.pdf two.pdf
oasis-kit run dl-audio "https://youtu.be/..." quality=320
oasis-kit run vat 100
```

</div>

تُحفظ النتائج في المجلد المحدد في الإعدادات إلا إذا أضفت <code dir="ltr">output=</code>. وعند الفشل يكتب الأمر السبب ويعيد القيمة 1، فيمكنك استخدامه في السكربتات. الأدوات التي لها شاشة خاصة مثل ساعة الإيقاف غير متاحة هنا.

## مكان الأمر

| النظام | المسار |
| --- | --- |
| Windows | <code dir="ltr">%LOCALAPPDATA%\Oasis Kit\oasis-kit.exe</code> |
| macOS | <code dir="ltr">"/Applications/Oasis Kit.app/Contents/MacOS/oasis-kit"</code> |
| Linux, .deb | <code dir="ltr">oasis-kit</code> |
| Linux, AppImage | ملف AppImage نفسه |

</div>
