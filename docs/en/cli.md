# Command line

[العربية](../ar/cli.md)

The app you installed is also a command. Without arguments it opens the window. With them it runs one tool and prints the path of each result.

```sh
oasis-kit list
oasis-kit run <tool> <file or link>... [option=value]
oasis-kit add ffmpeg
```

`list` shows each tool with its options. The same names are in the [tool reference](tools.md). `add` takes `ffmpeg`, `ytdlp` or `cutout`.

## Examples

```sh
oasis-kit run img-resize photo.jpg edge=800
oasis-kit run compress trip.mp4 level=33 output=~/Desktop
oasis-kit run pdf-merge one.pdf two.pdf
oasis-kit run dl-audio "https://youtu.be/..." quality=320
oasis-kit run vat 100
```

Results go to the folder in Settings unless you add `output=`. A failed run prints the reason and returns 1, so it works in scripts. Tools with their own screen, such as the stopwatch, are not available here.

## Where the command is

| System | Path |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Oasis Kit\oasis-kit.exe` |
| macOS | `"/Applications/Oasis Kit.app/Contents/MacOS/oasis-kit"` |
| Linux, .deb | `oasis-kit` |
| Linux, AppImage | the AppImage file itself |
