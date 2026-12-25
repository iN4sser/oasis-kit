# Questions and problems

[العربية](../ar/faq.md)

**Is it safe? My system shows a warning.**
The warning means that the publisher has not bought a certificate, not that something was found. The full source is in this repository, and GitHub builds the installers from it in public. See the [installation guide](install.md).

**Where are my results?**
In a folder named *Oasis Kit* in your home folder, sorted into Videos, Audio, Images, Documents and Phone. **My files** shows them all. You can choose another folder in Settings.

**Does it change my original file?**
No. Every tool writes a new file. The only tools that touch your own files are *Auto sorter*, which can undo, and *Find duplicates*, which uses the trash.

**A video does not download.**
Video sites change often, and yt-dlp follows them with quick updates. Open *Settings, Components* and press **Update** beside yt-dlp, then try again. Private videos, live streams and videos that need an account are not supported. Only save what you have permission to keep.

**The phone page does not open.**
Check that both devices are on the same Wi-Fi, not a guest network. Allow Oasis Kit through the firewall for private networks. Some public and office networks block devices from seeing each other.

**There is no sound in my screen recording.**
Right now recording saves the picture only. Sound is on the [roadmap](roadmap.md).

**Recording says it needs X11.**
On Linux, recording does not work in a Wayland session yet. Sign out and choose the Xorg session if your system has one.

**Text from a picture gives strange letters.**
Install the language you need for Tesseract. For Arabic on Ubuntu: `sudo apt install tesseract-ocr-ara`. Then use a larger, straighter picture.

**The compressed video is not smaller.**
It was already compressed well. Choose **High**, or make the picture smaller with **Video size**.

**How do I remove everything?**
Uninstall the app, then delete its folder of settings and components:

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\Oasis Kit` and `%LOCALAPPDATA%\Oasis Kit Data` |
| macOS | `~/Library/Application Support/Oasis Kit` |
| Linux | `~/.config/Oasis Kit` and `~/.local/share/Oasis Kit` |

**I found a problem.**
[Open an issue](https://github.com/iN4sser/oasis-kit/issues) in English or Arabic. Say which system you use, which tool, and what the app told you.
