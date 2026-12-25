# Install Oasis Kit

[العربية](../ar/install.md)

Download the file for your system from the [releases page](https://github.com/iN4sser/oasis-kit/releases/latest).

The first time, your system may warn you that it does not know the publisher. Large companies pay yearly for a certificate that removes this warning, and this free project does not have one. The steps below open the app safely, as long as you downloaded it from the page above.

## Windows 10 and 11

1. Download the file that ends with `x64-setup.exe` and open it.
2. If a blue *Windows protected your PC* window appears, choose **More info**, then **Run anyway**.
3. Follow the installer. It does not need administrator rights.

To remove it, use *Settings, Apps, Installed apps*.

## macOS 12 or newer

The same file works on Apple silicon and Intel Macs.

1. Download the `universal.dmg` file, open it, and drag Oasis Kit to **Applications**.
2. Open it. macOS says it could not check the app. Choose **Done**.
3. Open *System Settings, Privacy & Security*, scroll down, and choose **Open Anyway** beside Oasis Kit.

macOS asks for permission the first time you use some tools. You can change these in *System Settings, Privacy & Security*:

| Tool | Permission |
| --- | --- |
| Screenshot, Record screen, Instant clips, Screen on phone | Screen Recording |
| Auto clicker, Phone as touchpad | Accessibility |
| Record voice | Microphone |

## Linux

Made for Ubuntu 24.04 and newer, and similar systems on x86-64.

**AppImage**, one file that updates itself:

```sh
chmod +x Oasis*.AppImage
./Oasis*.AppImage
```

If it does not open, install FUSE with `sudo apt install libfuse2t64`.

**Debian package**, which joins the app menu:

```sh
sudo apt install ./Oasis*.deb
```

With the package, Oasis Kit tells you about a new version and opens the page. You install it the same way.

Screen recording, instant clips and the auto clicker need an X11 session. On the login screen, choose *Ubuntu on Xorg* if your system offers it.

## Components

Some tools use free programs that are not inside the installer, so the download stays small. Oasis Kit offers to add them when you first need them, and you can manage them in *Settings, Components*.

| Component | For | How it arrives |
| --- | --- | --- |
| FFmpeg | Video, audio, recording | Added by the app |
| yt-dlp and Deno | Downloads | Added by the app |
| U²-Net | Remove background | Added by the app |
| Tesseract | Text from a picture | You install it |
| LibreOffice | Office to PDF | You install it |
