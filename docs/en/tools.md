# All tools

Every tool in Oasis Kit, with its options and steps. The name in `code` is for the [command line](cli.md). This page is generated from the app itself.

- [Downloads](#download)
- [Video](#video)
- [Audio](#audio)
- [Images](#image)
- [Colors](#color)
- [Documents](#document)
- [Text](#text)
- [Everyday](#everyday)
- [Files & network](#files)
- [Phone](#phone)
- [Screen](#screen)

<a id="download"></a>

## Downloads

### Download video

YouTube, TikTok, Instagram, X and more. `dl-video`

1. Paste a link to one public video.
2. Choose the highest quality you want.
3. Only save videos you have permission to keep.

| Option | Values | Command line |
| --- | --- | --- |
| Maximum quality | 360p, 720p, 1080p, 4K | `quality` |

Needs yt-dlp + Deno and FFmpeg.

### Download audio

Save the sound of an online video as MP3. `dl-audio`

1. Paste a link to one public video.
2. 192 kb/s suits everyday listening.
3. Only save audio you have permission to keep.

| Option | Values | Command line |
| --- | --- | --- |
| Quality | 128 kb/s, 192 kb/s, 320 kb/s | `quality` |

Needs yt-dlp + Deno and FFmpeg.

<a id="video"></a>

## Video

### Convert anything

Video, audio, images and subtitles. `convert`

1. Add one or more files, or drop them on the window.
2. Choose the new format. Video can also become audio or a picture.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| New format | MP4, MKV, MOV, WEBM, AVI, M4V, TS, FLV, OGV, GIF, MP3, WAV, FLAC, M4A, AAC, OPUS, OGG, AIFF, WMA, AC3, PNG, JPG, WEBP, BMP, TIFF, ICO, AVIF, TGA, PPM, SRT, VTT, ASS | `format` |
| Quality | Small file, Balanced, High | `quality` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif, mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm, srt, vtt, ass, ssa.

### Trim

Keep one part of a video or audio file. `trim`

1. Add one or more files, or drop them on the window.
2. Set the start and end in seconds.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Start at | 0 to 86400 s | `start` |
| End at | 0 to 86400 s | `end` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif, mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka.

### Merge videos

Several videos into one. `video-merge`

1. Add two videos or more, and use the arrows to put them in order.
2. Choose the size of the result.
3. Press Start. The original files stay as they are.

| Option | Values | Command line |
| --- | --- | --- |
| Size | Same as the first video, Wide, 1920 × 1080, Tall, 1080 × 1920, Square, 1080 × 1080 | `size` |
| Videos of another shape | Show all, with black edges, Fill the frame, cut the edges | `fit` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Compress video

A smaller MP4. `compress`

1. Add one or more files, or drop them on the window.
2. More compression gives a smaller file with less detail.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Compression | Low, Medium, High | `level` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Fit a size limit

Video under the megabytes you choose. `fit`

1. Add one or more files, or drop them on the window.
2. Enter the limit, such as 16 MB for WhatsApp.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Limit | 1 to 4096 MB | `mb` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Reframe to vertical

Wide video for Reels and Shorts. `reframe`

1. Add one or more files, or drop them on the window.
2. Follow the motion keeps the action in view.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Crop | Follow the motion, Center | `mode` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Video frame

Save a still picture. `frame`

1. Add one or more files, or drop them on the window.
2. Set the time of the picture in seconds.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Time | 0 to 86400 s | `time` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Video to GIF

A short looping animation. `gif`

1. Add one or more files, or drop them on the window.
2. Short and narrow GIFs load faster.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Start at | 0 to 86400 s | `start` |
| Length | 1 to 30 s | `length` |
| Width | 320 px, 480 px, 640 px | `width` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Mute video

Remove the sound. `mute`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Video speed

Slow down or speed up, with sound. `speed`

1. Add one or more files, or drop them on the window.
2. Below 1 is slower, above 1 is faster.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Speed | 0.5 to 2 × | `rate` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Frame rate

Change the frames per second. `fps`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Frames per second | 24, 30, 50, 60 | `fps` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Video size

Change the height in pixels. `vsize`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Height | 480p, 720p, 1080p, 1440p | `height` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Rotate video

Turn or mirror. `vrotate`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Direction | Right 90°, Left 90°, 180°, Mirror, Flip | `turn` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Crop video

Crop from the center. `vcrop`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Shape | Square 1:1, Tall 9:16, Wide 16:9, Post 4:5, 4:3 | `ratio` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Loop video

Repeat inside one file. `loop`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Times | 2 to 10 × | `times` |

Needs FFmpeg.

Files: mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

<a id="audio"></a>

## Audio

### Extract audio

Sound from a video. `extract`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Format | MP3, WAV, FLAC, M4A | `format` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Audio volume

Louder or quieter. `volume`

1. Add one or more files, or drop them on the window.
2. A limiter keeps loud parts from distorting.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Volume | 5 to 400 % | `percent` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Normalize audio

An even loudness. `normalize`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Loudness | Loud −14, Podcast −16, Quiet −19 | `level` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Reduce noise

Steady background noise. `denoise`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Strength | Low, Medium, High | `level` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Mono audio

Mix or pick one channel. `mono`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Channel | Mix both, Left, Right | `channel` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Audio speed

Faster or slower, same pitch. `tempo`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Speed | 0.5 to 2 × | `rate` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Bass boost

Stronger low notes. `bass`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Boost | 1 to 15 dB | `db` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Fade in and out

A smooth start and end. `fade`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Fade in | 0 to 20 s | `in` |
| Fade out | 0 to 20 s | `out` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Shorten pauses

Cut long gaps in speech. `silence`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Sensitivity | Low, Medium, High | `level` |

Needs FFmpeg.

Files: mp3, wav, flac, m4a, aac, opus, ogg, oga, aiff, aif, wma, ac3, amr, mka, mp4, mkv, mov, avi, webm, m4v, wmv, mpg, mpeg, ts, mts, m2ts, 3gp, flv, ogv, vob, gif.

### Record voice

Your microphone to a WAV file. `record-voice`

1. Choose your microphone and press Record.
2. Watch the level. It should move when you speak.
3. The recording goes to the Audio folder.

<a id="image"></a>

## Images

### Convert image

JPG, PNG, WebP and more. `img-convert`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Format | PNG, JPG, WebP, BMP, TIFF, ICO, GIF | `format` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Resize image

Set the longest side. `img-resize`

1. Add one or more files, or drop them on the window.
2. The shape stays the same.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Longest side | 16 to 16384 px | `edge` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Rotate image

Turn, mirror or flip. `img-rotate`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Direction | Right 90°, Left 90°, 180°, Mirror, Flip | `turn` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Crop image

Crop from the center. `img-crop`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Shape | Square 1:1, Tall 9:16, Wide 16:9, Post 4:5, 4:3 | `ratio` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Photo filters

Color and grayscale. `filters`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Filter | Gray, Warm, Cool, Sepia, Negative | `filter` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Blur image

Soften the whole picture. `blur`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Amount | 1 to 50 px | `amount` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### JPEG compression

A smaller photo file. `jpeg`

1. Add one or more files, or drop them on the window.
2. 75% looks the same to most people.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Quality | 10 to 100 % | `quality` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Pixelate

Large pixel blocks. `pixelate`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Block size | 2 to 100 px | `size` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Sharpen

Bring out the details. `sharpen`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Amount | 1 to 5  | `amount` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Round avatar

A circle with transparent corners. `avatar`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Size | 128 px, 256 px, 512 px, 1024 px | `size` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Border

Add a margin around the picture. `border`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Width | 1 to 400 px | `size` |
| Color | White, Black | `color` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Remove background

A transparent PNG, made on your computer. `cutout`

1. Add one or more files, or drop them on the window.
2. A clear subject on a plain background works best.
3. Press Start. The original file stays as it is.

Needs U²-Net.

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

<a id="color"></a>

## Colors

### Colors from a photo

Pick a pixel, see the palette and size. `photo-colors`

1. Open a photo.
2. Click anywhere on it to read the color.
3. Click a color to copy it.

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Color contrast

Is the text easy to read?. `contrast`

1. Choose the text and background colors.
2. Aim for 4.5 or more for normal text.

### Color shades

From light to dark. `shades`

1. Choose a color.
2. Click a shade to copy it.

### Gradient maker

Two colors and the CSS. `gradient`

1. Choose two colors and an angle.
2. Copy the CSS.

### Color codes

HEX, RGB and HSL. `color`

1. Type a color like #88CCFF or rgb(136, 204, 255).

<a id="document"></a>

## Documents

### Edit PDF

Change text, add, cover, draw, and arrange pages. `pdf-edit`

1. Open a PDF, then pick what to do above the page.
2. Change text: click a line and write the new words. The new letters come from the app's own fonts, so they can look a little different.
3. Drag anything you added to move it. Drag its corner to resize it.
4. Save makes a new file. The original stays as it is.

Files: pdf.

### Sign PDF

Put your signature on a document. `pdf-sign`

1. Open a PDF.
2. Draw your signature, type it, or open a picture of it.
3. Click the page to place it. Drag to move it, and drag its corner to resize it.
4. This is a picture of your signature, not a digital certificate. Nothing leaves your computer.

Files: pdf.

### Images to PDF

One PDF with a page per picture. `images-pdf`

1. Add the pictures in the order you want.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Page | A4, Same as the image | `page` |

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm.

### Office to PDF

Word, Excel and PowerPoint. `office-pdf`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

Needs LibreOffice.

Files: doc, docx, xls, xlsx, ppt, pptx, odt, ods, odp, rtf, csv, txt.

### PDF to images

Every page as a picture. `pdf-images`

1. Add one or more files, or drop them on the window.
2. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Sharpness | Screen, Good, Print | `dpi` |

Files: pdf.

### Merge PDFs

Several files into one. `pdf-merge`

1. Add the files in the order you want.
2. Press Start. The original file stays as it is.

Files: pdf.

### Extract PDF pages

Keep only the pages you need. `pdf-pages`

1. Add one or more files, or drop them on the window.
2. Set the first and last page.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| First page | 1 to 9999  | `from` |
| Last page | 1 to 9999  | `to` |

Files: pdf.

### Smaller PDF

For scans and photos. `pdf-small`

1. Add one or more files, or drop them on the window.
2. Pages become pictures, so their text can no longer be selected.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Quality | Smallest, Balanced, High | `quality` |

Files: pdf.

### Text from a picture

Reads Arabic and English, also scanned PDFs. `ocr`

1. Add one or more files, or drop them on the window.
2. A sharp, straight picture gives the best text.
3. Press Start. The original file stays as it is.

| Option | Values | Command line |
| --- | --- | --- |
| Language | Arabic and English, Arabic, English | `lang` |

Needs Tesseract OCR.

Files: png, jpg, jpeg, webp, bmp, tiff, tif, ico, gif, tga, ppm, pdf.

<a id="text"></a>

## Text

### Word count

Characters, words and lines. `count`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

### Letter case

Upper, lower and title case. `case`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Case | UPPER, lower, Title Case, Sentence case | `mode` |

### Remove duplicate lines

Every line stays only once. `unique`

1. Paste your text. The result appears right away.
2. The order stays the same. Spaces around a line are ignored.
3. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Lines that repeat | Keep one, Remove all of them, Show only these | `keep` |
| Treat ABC and abc as the same | Yes, No | `case` |

### Keep only numbers

Removes everything else from every line. `numbers`

1. Paste your text. The result appears right away.
2. Together suits phone numbers, and Separate keeps decimals and minus signs.
3. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Numbers in one line | Together: 0501234567, Separate: 12 7.5, Each on its own line | `mode` |
| Lines without numbers | Remove, Leave empty | `empty` |

### Sort and clean lines

Sort, trim and drop empty lines. `lines`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Remove repeats | Yes, No | `unique` |
| Order | As written, A to Z, Z to A | `order` |

### Remove tashkeel

Clean Arabic text. `tashkeel`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Also remove ـــ | Yes, No | `tatweel` |

### Arabic digits

Switch between 123 and ١٢٣. `digits`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Convert to | 123, ١٢٣ | `to` |

### JSON formatter

Format or minify, and check. `json`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Result | Formatted, Minified | `mode` |

### Base64

Encode and decode text. `base64`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Direction | Encode, Decode | `mode` |

### URL encoding

Make text safe for links. `url`

1. Paste your text. The result appears right away.
2. Nothing leaves your computer.

| Option | Values | Command line |
| --- | --- | --- |
| Direction | Encode, Decode | `mode` |

### Symbol library

Click a symbol to copy it. `symbols`

1. Pick a group of symbols.
2. Click to copy.

### Translator

Arabic, English and 20 more languages. `translate`

1. Write or paste your text.
2. The text is sent to Google Translate, so keep private text out.

<a id="everyday"></a>

## Everyday

### Password maker

Strong and random, made on your computer. `password`

1. Press Generate, then Copy.
2. Store it in a password manager.

| Option | Values | Command line |
| --- | --- | --- |
| Length | 8 to 128  | `length` |
| How many | 1 to 50  | `count` |
| Symbols | Yes, No | `symbols` |

### UUID generator

Random identifiers. `uuid`

1. Press Generate, then Copy.

| Option | Values | Command line |
| --- | --- | --- |
| How many | 1 to 100  | `count` |

### Random picker

Pick names from a list. `draw`

1. Put each name on its own line.
2. Press Generate to draw.

| Option | Values | Command line |
| --- | --- | --- |
| How many | 1 to 1000  | `count` |

### VAT calculator

Add or remove VAT. `vat`

1. Enter the amount. The Saudi rate of 15% is set already.

| Option | Values | Command line |
| --- | --- | --- |
| Amount is | Before VAT, Including VAT | `mode` |
| Rate | 0 to 100 % | `rate` |

### Percentages

Discounts and increases. `percent`

1. Enter the amount and the percentage.

| Option | Values | Command line |
| --- | --- | --- |
| Percentage | -1000 to 1000 % | `percent` |

### Data size

B, KB, MB, GB and TB. `units`

1. Enter a size and choose its unit.

| Option | Values | Command line |
| --- | --- | --- |
| Unit | B, KB, MB, GB, TB | `unit` |

### Unix time

Timestamps and dates. `epoch`

1. Enter a timestamp or a date. Leave it empty for the time now.

### Stopwatch

Time and laps. `stopwatch`

1. Press Start. Lap keeps a time without stopping.

### Countdown

A timer with a sound at the end. `countdown`

1. Choose the minutes and press Start.

### QR code

From a link or text. `qr`

1. Type a link or text and press Start.
2. The code is saved as a PNG picture.

<a id="files"></a>

## Files & network

### Find duplicates

Identical files and similar photos. `duplicates`

1. Choose a folder to scan.
2. Select the copies you do not need.
3. They go to the trash, so you can still restore them.

### Disk map

See what takes up space. `disk`

1. Choose a folder. The largest items come first.
2. Click a folder to look inside.

### Auto sorter

Tidy a folder by file type. `sorter`

1. Choose a folder, such as Downloads.
2. Check the plan before anything moves.
3. Undo puts everything back.

### System optimizer

Free space, speed and privacy. `optimizer`

1. Choose what to clear, then press Clear.
2. Choose the settings you want, or press Choose recommended.
3. Press Apply. The system asks for permission for the ones with a shield.
4. Undo puts your old settings back.

On Windows and Mac only. \* needs permission for the whole computer.

**Windows**

| Option | What it does |
| --- | --- |
| Clear: Temporary files | Left by apps and installers, and not touched for a day. |
| Clear: Browser caches | Chrome, Edge, Brave and Firefox. You stay signed in, and your history stays. |
| Clear: Crash reports | Older than a day. |
| Clear: Graphics cache | Helps when a game shows wrong graphics. Games may start slowly the next time. |
| Clear: Recycle Bin | Everything in it is deleted for good. |
| Open menus faster | Shortens the wait before a menu appears. |
| Turn off transparency | Less work for the graphics chip. Windows and the taskbar become solid. |
| Turn off window animations | Windows open and close at once. |
| Turn off game recording | Stops Windows from recording games in the background. Game Bar can't record then. |
| Don't share updates with other computers \* | Windows stops sending updates you downloaded to other computers. |
| Send only required diagnostic data \* | The least that Windows Home and Pro allow. Settings will say that an organization manages this. The Insider program needs it off. |
| Turn off the advertising ID | Apps can't use it to follow you from one app to the next. |
| Turn off tailored experiences | Microsoft doesn't use your diagnostic data for tips and ads. |
| Turn off suggestions and ads in Windows | In the Start menu, Settings, File Explorer and notifications. Suggested apps are not installed either. |
| Turn off activity history \* | Windows doesn't collect what you opened or send it to Microsoft. |
| Don't learn from my typing | Windows doesn't build a personal dictionary from what you type and write. |
| Hide my language list from websites | Websites can't read the languages set in Windows. |
| Stop feedback requests | Windows doesn't ask what you think of it. |
| Don't track the apps I open | Start no longer shows your most used apps. |
| Turn off online speech recognition | Your voice isn't sent to Microsoft. Voice typing stops working. |
| Turn off Recall \* | Windows doesn't save pictures of your screen. Pictures it already saved are deleted and can't come back. |

**Mac**

| Option | What it does |
| --- | --- |
| Clear: App caches | Not touched for a day. Apps make them again when they need them. |
| Clear: Browser caches | Chrome, Edge, Brave and Firefox. You stay signed in, and your history stays. |
| Clear: Logs and crash reports | Older than a day. |
| Clear: Xcode build files | Xcode builds them again, so the next build is slow. |
| Open windows without animation | Works in each app after you open it again. |
| Faster Dock and Mission Control | Shorter animations. The Dock restarts for a moment. |
| Turn off Finder animations | Finder restarts for a moment. |
| Browse network folders faster | Finder doesn't leave .DS_Store files there. Works after you log in again. |
| Don't send Mac analytics \* | Crash and usage reports aren't sent to Apple or to app developers. |
| Don't share Siri recordings | Apple doesn't keep your Siri and dictation audio to improve them. |
| Turn off personalized Apple ads | In the App Store, News and Stocks. |

### Internet speed

Ping, download and upload. `speedtest`

1. Stop other downloads first.
2. Press Start. The test uses up to 200 MB.

<a id="phone"></a>

## Phone

### Phone transfer

Send and receive files with no app. `phone-files`

1. Connect the phone and the computer to the same Wi‑Fi.
2. Scan the code with the phone camera.
3. Files travel over your own network only.

### Shared clipboard

Copy on one device, paste on the other. `phone-clipboard`

1. Connect the phone and the computer to the same Wi‑Fi.
2. Scan the code with the phone camera.
3. Text you send appears on both sides.

### Phone as touchpad

Mouse, keyboard and media keys. `phone-touchpad`

1. Connect the phone and the computer to the same Wi‑Fi.
2. Scan the code with the phone camera.
3. Drag to move, tap to click, two fingers to scroll.

### Screen on phone

Watch your monitor from the phone. `phone-screen`

1. Connect the phone and the computer to the same Wi‑Fi.
2. Scan the code with the phone camera.
3. Anyone with the code can see your screen until you stop.

<a id="screen"></a>

## Screen

### Screenshot

Whole screen, one display at a time. `screenshot`

1. Choose a display and a delay.
2. Oasis Kit hides itself, then takes the picture.

### Record screen

Your display as an MP4. `record-screen`

1. Press Record, then Stop when you finish.

Needs FFmpeg.

### Instant clips

Save what just happened. `clips`

1. Turn it on before you play.
2. Press Save clip to keep the last seconds.

Needs FFmpeg.

### Auto clicker

Repeat clicks at the pointer. `clicker`

1. Set the speed and the number of clicks.
2. It starts after three seconds, so move the pointer into place.
3. Move the pointer away to stop it at any time.
