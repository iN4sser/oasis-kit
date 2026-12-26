<p align="center"><img src="docs/images/banner-en.png" alt="Oasis Kit: all your everyday tools in one calm place"></p>

<p align="center">
  <a href="https://github.com/iN4sser/oasis-kit/releases/latest"><b>Download</b></a> ·
  <a href="docs/en/tutorial.md">Tutorial</a> ·
  <a href="docs/en/tools.md">All tools</a> ·
  <a href="docs/en/faq.md">Questions</a> ·
  <a href="README.ar.md">العربية</a>
</p>

Oasis Kit is one desktop app with 88 small tools that people usually hunt for on ad-filled websites. Compress a video, merge PDFs, remove a photo background, read text from a picture, send files to your phone. Your files are processed on your own computer, and your originals are never changed.

It is free, has no ads and no account, and is written in Rust.

## Get it

| System | File to download | First time you open it |
| --- | --- | --- |
| **Windows** 10 and 11 | `...x64-setup.exe` | If SmartScreen appears, choose *More info*, then *Run anyway* |
| **macOS** 12 or newer, Apple and Intel | `...universal.dmg` | Open it once, then go to *System Settings, Privacy & Security* and choose *Open Anyway* |
| **Linux**, Ubuntu 24.04 or newer | `...amd64.AppImage` or `...amd64.deb` | Allow the AppImage to run as a program |

All of them are on the [releases page](https://github.com/iN4sser/oasis-kit/releases/latest). The [installation guide](docs/en/install.md) explains each step and why the warnings appear.

## Start in one minute

1. Open Oasis Kit and choose English or Arabic.
2. Drop a file on the window. You see every tool that works with it.
3. Pick a tool and press **Start**. The result appears under the button and in **My files**.

<p align="center"><img src="docs/images/drop-en.png" width="800" alt="A video dropped on Oasis Kit, with the tools that fit it"></p>

Not sure where a tool is? Press <kbd>Ctrl</kbd> <kbd>K</kbd> (<kbd>⌘</kbd> <kbd>K</kbd> on Mac) and type what you need, in either language. The [tutorial](docs/en/tutorial.md) walks through real jobs from start to finish.

## What is inside

| | |
| --- | --- |
| **Downloads** | Video or MP3 from YouTube, TikTok, Instagram, X, Twitch, Kick, Streamable and Dailymotion |
| **Video** | Convert, trim, merge, compress, fit a size limit, reframe to vertical, GIF, speed, rotate, crop, loop |
| **Audio** | Extract, volume, normalize, reduce noise, bass, fade, shorten pauses, record your voice |
| **Images** | Remove the background, convert, resize, crop, filters, blur, sharpen, round avatar |
| **Colors** | Colors from a photo, contrast check, shades, gradients, color codes |
| **Documents** | Images to PDF, Office to PDF, sign PDF, edit PDF, merge, extract pages, smaller PDF, text from a picture (OCR) |
| **Text** | Translate, remove duplicate lines, keep only numbers, sort lines, remove tashkeel, Arabic digits, JSON, Base64, symbols |
| **Everyday** | Passwords, QR codes, VAT, percentages, stopwatch, countdown |
| **Files and network** | Find duplicates, see what fills a disk, sort a folder with undo, internet speed, clean and speed up Windows or Mac |
| **Phone** | Send files, share a clipboard, use the phone as a touchpad, see the screen on it. No phone app needed |
| **Screen** | Screenshot, record, save the last seconds of a game, auto clicker |

Each one is explained in the [tool reference](docs/en/tools.md).

<p align="center"><img src="docs/images/colors-en.png" width="49%" alt="Colors from a photo"> <img src="docs/images/home-ar.png" width="49%" alt="The same app in Arabic"></p>

## Made for both languages

Arabic is not an afterthought here. The whole window turns right to left, the search understands Arabic with or without hamza and tashkeel, and there are tools made for Arabic text. Switch at any time from the bottom of the side bar.

## Updates

When a new version is published on GitHub, Oasis Kit tells you what changed and updates itself with one click. Every update is checked against a signing key before it is installed. You can turn the check off in Settings. [How updates work](docs/en/updates.md)

## Privacy

Your files stay on your computer. Oasis Kit goes online only for the jobs that need it: looking for updates, adding a component, downloading a video, translating (Google Translate) and the speed test (Cloudflare). It collects nothing about you.

## For developers

Everything also works from a terminal:

```sh
oasis-kit run img-resize photo.jpg edge=800
oasis-kit run pdf-merge one.pdf two.pdf
```

See the [command line](docs/en/cli.md) and [building from source](docs/en/development.md). What is planned next is in the [roadmap](docs/en/roadmap.md).

## Credits

Oasis Kit relies on FFmpeg, yt-dlp, Tauri, Leptos and other open work listed in [THIRD_PARTY.md](THIRD_PARTY.md).

[MIT license](LICENSE) © 2026 Nasser Alrayes
