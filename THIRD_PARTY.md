# Third-party work

Oasis Kit is MIT licensed. It stands on the work below.

## Inside the app

| Work | Used for | License |
| --- | --- | --- |
| [Tauri](https://tauri.app) | Desktop window, installers and updates | MIT or Apache-2.0 |
| [Leptos](https://leptos.dev) | Interface | MIT |
| [Lucide](https://lucide.dev) | Icons | ISC |
| [IBM Plex Sans Arabic](https://github.com/IBM/plex) | Font, with its license in `ui/fonts/OFL.txt` | OFL-1.1 |
| [Dancing Script](https://github.com/googlefonts/DancingScript), [Lateef](https://software.sil.org/lateef/) | Typed signatures, with their licenses in `ui/fonts` | OFL-1.1 |
| [tract](https://github.com/sonos/tract) | Runs the background removal model | MIT or Apache-2.0 |
| [hayro](https://github.com/LaurenzV/hayro), [lopdf](https://github.com/J-F-Liu/lopdf) | Reading and changing PDF files | MIT or Apache-2.0, MIT |

Every other Rust library is listed with its exact version in `Cargo.lock`.

## Downloaded only when you ask

These are separate programs. Oasis Kit downloads them from their own releases, checks each file with SHA-256, and runs them as they are. None of them is inside the installer.

| Program | Used for | License |
| --- | --- | --- |
| [FFmpeg](https://ffmpeg.org), built by [ffmpeg-static](https://github.com/eugeneware/ffmpeg-static) | Video and audio | GPL-3.0 |
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Downloads from video sites | Unlicense |
| [Deno](https://deno.com) | Helps yt-dlp with YouTube | MIT |
| [U²-Net](https://github.com/xuebinqin/U-2-Net) (small model, from [rembg](https://github.com/danielgatis/rembg)) | Background removal | Apache-2.0 |

[Tesseract](https://github.com/tesseract-ocr/tesseract) (Apache-2.0) and [LibreOffice](https://www.libreoffice.org) (MPL-2.0) are used only if they are installed on your computer.

Translations are made by Google Translate, and the speed test uses Cloudflare. Oasis Kit is not affiliated with any of these projects or companies.

### Lucide license

```text
ISC License

Copyright (c) 2026 Lucide Icons and Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

---

The following Lucide icons are derived from the Feather project:

airplay, alert-circle, alert-octagon, alert-triangle, aperture, arrow-down-circle, arrow-down-left, arrow-down-right, arrow-down, arrow-left-circle, arrow-left, arrow-right-circle, arrow-right, arrow-up-circle, arrow-up-left, arrow-up-right, arrow-up, at-sign, calendar, cast, check, chevron-down, chevron-left, chevron-right, chevron-up, chevrons-down, chevrons-left, chevrons-right, chevrons-up, circle, clipboard, clock, code, columns, command, compass, corner-down-left, corner-down-right, corner-left-down, corner-left-up, corner-right-down, corner-right-up, corner-up-left, corner-up-right, crosshair, database, divide-circle, divide-square, dollar-sign, download, external-link, feather, frown, hash, headphones, help-circle, info, italic, key, layout, life-buoy, link-2, link, loader, lock, log-in, log-out, maximize, meh, minimize, minimize-2, minus-circle, minus-square, minus, monitor, moon, more-horizontal, more-vertical, move, music, navigation-2, navigation, octagon, pause-circle, percent, plus-circle, plus-square, plus, power, radio, rss, search, server, share, shopping-bag, sidebar, smartphone, smile, square, table-2, tablet, target, terminal, trash-2, trash, triangle, tv, type, upload, x-circle, x-octagon, x-square, x, zoom-in, zoom-out

The MIT License (MIT) (for the icons listed above)

Copyright (c) 2013-present Cole Bemis

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Adapted code

Parts of the engine and the text tools contain code under this license:

```text
MIT License

Copyright (c) 2026 noqter and QUANT contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
