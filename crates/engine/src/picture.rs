//! Image tools in pure Rust.
use crate::{Options, Result, components, named};
use image::{DynamicImage, GrayImage, ImageDecoder, ImageReader, Rgba, RgbaImage, imageops, imageops::FilterType};
use oasis_catalog::wire::Photo;
use std::path::{Path, PathBuf};

/// Opens a picture the way up it is meant to be seen.
pub fn open(path: &Path) -> Result<DynamicImage> {
    let mut reader = ImageReader::open(path).map_err(|_| "missing-file")?.with_guessed_format().map_err(|_| "image")?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(40_000);
    limits.max_image_height = Some(40_000);
    limits.max_alloc = Some(2 << 30);
    reader.limits(limits);
    let too_big = |e: image::ImageError| match e {
        image::ImageError::Limits(_) => "image-size",
        _ => "image",
    };
    let mut decoder = reader.into_decoder().map_err(too_big)?;
    let turn = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(too_big)?;
    img.apply_orientation(turn);
    Ok(img)
}
/// JPEG has no transparency, so clear areas become white and not black.
pub(crate) fn flatten(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let p = rgba.get_pixel(x, y);
        let a = p[3] as u16;
        image::Rgb(std::array::from_fn(|i| ((p[i] as u16 * a + 255 * (255 - a) + 127) / 255) as u8))
    })
}
pub(crate) fn jpeg(img: &DynamicImage, quality: u8) -> Result<Vec<u8>> {
    let mut out = vec![];
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, quality).encode_image(&flatten(img)).map_err(|_| "convert")?;
    Ok(out)
}

/// The largest centred part of w × h with the given shape.
fn centred(w: u32, h: u32, ratio: &str) -> Result<(u32, u32, u32, u32)> {
    let (a, b) = ratio.split_once(':').ok_or("option")?;
    let (a, b): (u64, u64) = (a.parse().map_err(|_| "option")?, b.parse().map_err(|_| "option")?);
    let x = (w as u64).min(h as u64 * a / b).max(1) as u32;
    let y = (h as u64).min(w as u64 * b / a).max(1) as u32;
    Ok(((w - x) / 2, (h - y) / 2, x, y))
}

pub(crate) fn edit(id: &str, src: &Path, o: &Options, dir: &Path) -> Result<PathBuf> {
    let img = open(src)?;
    let (w, h) = (img.width(), img.height());
    let mut ext = "png";
    let mut tag = id.trim_start_matches("img-");
    let done = match id {
        "img-convert" => {
            ext = o.text("format")?;
            tag = "converted";
            if ext == "ico" { img.resize(256, 256, FilterType::Lanczos3) } else { img }
        }
        "img-resize" => {
            let edge = o.number("edge")? as u32;
            let long = w.max(h);
            if edge == long {
                img
            } else {
                let to = |x: u32| ((x as f64 * edge as f64 / long as f64).round() as u32).max(1);
                img.resize_exact(to(w), to(h), FilterType::Lanczos3)
            }
        }
        "img-rotate" => match o.text("turn")? {
            "left" => img.rotate270(),
            "half" => img.rotate180(),
            "mirror" => img.fliph(),
            "flip" => img.flipv(),
            _ => img.rotate90(),
        },
        "img-crop" => {
            let (x, y, w, h) = centred(w, h, o.text("ratio")?)?;
            img.crop_imm(x, y, w, h)
        }
        "filters" => filter(img, o.text("filter")?),
        "blur" => img.fast_blur(o.number("amount")? as f32),
        "jpeg" => {
            let out = named(dir, src, "compressed", "jpg");
            std::fs::write(&out, jpeg(&img, o.number("quality")? as u8)?).map_err(|_| "save")?;
            return Ok(out);
        }
        "pixelate" => {
            let k = o.number("size")? as u32;
            img.resize_exact((w / k).max(1), (h / k).max(1), FilterType::Triangle).resize_exact(w, h, FilterType::Nearest)
        }
        "sharpen" => img.unsharpen(o.number("amount")? as f32, 3),
        "avatar" => {
            let n = o.number("size")? as u32;
            let (x, y, w, h) = centred(w, h, "1:1")?;
            let mut p = img.crop_imm(x, y, w, h).resize_exact(n, n, FilterType::Lanczos3).to_rgba8();
            let r = n as f32 / 2.;
            for (x, y, c) in p.enumerate_pixels_mut() {
                let d = (x as f32 + 0.5 - r).hypot(y as f32 + 0.5 - r);
                c[3] = (c[3] as f32 * (r + 0.5 - d).clamp(0., 1.)) as u8;
            }
            p.into()
        }
        "border" => {
            let k = o.number("size")? as u32;
            let v = if o.text("color")? == "black" { 0 } else { 255 };
            let mut p = RgbaImage::from_pixel(w + 2 * k, h + 2 * k, Rgba([v, v, v, 255]));
            imageops::overlay(&mut p, &img, k.into(), k.into());
            p.into()
        }
        "cutout" => cutout(img)?,
        _ => return Err("tool".into()),
    };
    let out = named(dir, src, tag, ext);
    match ext {
        "jpg" => std::fs::write(&out, jpeg(&done, 92)?).map_err(|_| "save")?,
        "bmp" => flatten(&done).save(&out).map_err(|_| "convert")?,
        // The rest of the encoders only take common 8-bit layouts.
        "webp" | "ico" | "gif" | "tiff" => done.to_rgba8().save(&out).map_err(|_| "convert")?,
        _ => done.save(&out).map_err(|_| "convert")?,
    }
    Ok(out)
}

fn filter(img: DynamicImage, name: &str) -> DynamicImage {
    if name == "gray" {
        return img.grayscale();
    }
    let mut p = img.into_rgba8();
    for c in p.pixels_mut() {
        let [r, g, b] = [c[0] as f32, c[1] as f32, c[2] as f32];
        let v = match name {
            "warm" => [r * 1.08 + 6., g * 1.01 + 2., b * 0.88],
            "cool" => [r * 0.9, g * 1.0, b * 1.1 + 6.],
            "sepia" => [
                r * 0.393 + g * 0.769 + b * 0.189,
                r * 0.349 + g * 0.686 + b * 0.168,
                r * 0.272 + g * 0.534 + b * 0.131,
            ],
            _ => [255. - r, 255. - g, 255. - b],
        };
        for i in 0..3 {
            c[i] = v[i].clamp(0., 255.) as u8;
        }
    }
    p.into()
}

/// Runs the U²-Net model on this computer and uses its mask as transparency.
fn cutout(img: DynamicImage) -> Result<DynamicImage> {
    use tract_onnx::prelude::*;
    const N: usize = 320;
    let small = img.resize_exact(N as u32, N as u32, FilterType::Triangle).to_rgb8();
    let peak = small.iter().copied().max().unwrap_or(1).max(1) as f32;
    let mut input = vec![0f32; N * N * 3];
    for (i, p) in small.pixels().enumerate() {
        for c in 0..3 {
            input[i + N * N * c] = (p[c] as f32 / peak - [0.485, 0.456, 0.406][c]) / [0.229, 0.224, 0.225][c];
        }
    }
    let run = || -> TractResult<Vec<f32>> {
        let model = tract_onnx::onnx()
            .model_for_path(components::model())?
            .with_input_fact(0, f32::fact([1, 3, N, N]).into())?
            .into_optimized()?
            .into_runnable()?;
        let out = model.run(tvec!(Tensor::from_shape(&[1, 3, N, N], &input)?.into()))?;
        Ok(out[0].to_plain_array_view::<f32>()?.iter().copied().collect())
    };
    let data = run().map_err(|_| "need-cutout")?;
    let (lo, hi) = data.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    if hi - lo < 1e-5 {
        return Err("foreground".into());
    }
    let mask: Vec<u8> = data.iter().take(N * N).map(|v| ((v - lo) * 255. / (hi - lo)).round() as u8).collect();
    let mask = GrayImage::from_raw(N as u32, N as u32, mask).ok_or("foreground")?;
    let mut p = img.into_rgba8();
    let mask = imageops::resize(&mask, p.width(), p.height(), FilterType::CatmullRom);
    for (p, a) in p.pixels_mut().zip(mask.pixels()) {
        p[3] = ((p[3] as u16 * a[0] as u16 + 127) / 255) as u8;
    }
    Ok(p.into())
}

fn code(text: &str) -> Result<GrayImage> {
    let code = qrcode::QrCode::new(text.as_bytes()).map_err(|_| "qr-long")?;
    let (n, cells) = (code.width() as u32, code.to_colors());
    // Four empty cells around the code are part of the standard.
    let small = GrayImage::from_fn(n + 8, n + 8, |x, y| {
        let inside = (4..n + 4).contains(&x) && (4..n + 4).contains(&y);
        let dark = inside && cells[((y - 4) * n + x - 4) as usize] == qrcode::Color::Dark;
        image::Luma([if dark { 0 } else { 255 }])
    });
    let k = (1024 / (n + 8)).max(4);
    Ok(imageops::resize(&small, (n + 8) * k, (n + 8) * k, FilterType::Nearest))
}
pub(crate) fn qr(text: &str, dir: &Path) -> Result<PathBuf> {
    let out = dir.join("QR code.png");
    code(text)?.save(&out).map_err(|_| "save")?;
    Ok(out)
}
/// The code as a `data:` link for the interface.
pub fn qr_link(text: &str) -> Result<String> {
    data_link(&DynamicImage::ImageLuma8(code(text)?))
}
pub fn data_link(img: &DynamicImage) -> Result<String> {
    use base64::Engine;
    let mut png = std::io::Cursor::new(vec![]);
    img.write_to(&mut png, image::ImageFormat::Png).map_err(|_| "image")?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png.into_inner())))
}

/// A preview, the palette and the facts about a picture.
pub fn inspect(path: &Path) -> Result<Photo> {
    let img = open(path)?;
    let preview = if img.width().max(img.height()) > 1200 { img.resize(1200, 1200, FilterType::Triangle) } else { img.clone() };
    Ok(Photo {
        width: img.width(),
        height: img.height(),
        size: std::fs::metadata(path).map(|m| m.len()).unwrap_or_default(),
        format: crate::extension(path).to_uppercase(),
        transparent: img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p[3] < 255),
        palette: palette(&preview.thumbnail(160, 160).to_rgba8(), 8),
        preview: data_link(&preview)?,
    })
}
/// The exact colour at a point given as 0 to 1 of the width and height.
pub fn pixel(path: &Path, x: f64, y: f64) -> Result<[u8; 4]> {
    let img = open(path)?.to_rgba8();
    let at = |v: f64, n: u32| ((v.clamp(0., 1.) * n as f64) as u32).min(n - 1);
    Ok(img.get_pixel(at(x, img.width()), at(y, img.height())).0)
}
/// Median cut: split the widest group of colours until there are enough.
fn palette(img: &RgbaImage, count: usize) -> Vec<([u8; 3], f32)> {
    let all: Vec<[u8; 3]> = img.pixels().filter(|p| p[3] > 127).map(|p| [p[0], p[1], p[2]]).collect();
    if all.is_empty() {
        return vec![];
    }
    let total = all.len() as f32;
    let spread = |g: &[[u8; 3]]| {
        (0..3)
            .map(|c| {
                let (a, b) = g.iter().fold((255, 0), |(a, b), p| (p[c].min(a), p[c].max(b)));
                (b.saturating_sub(a), c)
            })
            .max()
            .unwrap()
    };
    let mut groups = vec![all];
    while groups.len() < count {
        let Some((i, (range, channel))) = groups
            .iter()
            .enumerate()
            .map(|(i, g)| (i, spread(g)))
            .max_by_key(|(i, (r, _))| *r as usize * (groups[*i].len() as f32).sqrt() as usize)
        else {
            break;
        };
        if range < 12 {
            break;
        }
        let mut g = groups.swap_remove(i);
        g.sort_unstable_by_key(|p| p[channel]);
        let half = g.split_off(g.len() / 2);
        groups.extend([g, half]);
    }
    let mut out: Vec<_> = groups
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| {
            let mean = |c: usize| (g.iter().map(|p| p[c] as u64).sum::<u64>() / g.len() as u64) as u8;
            ([mean(0), mean(1), mean(2)], g.len() as f32 / total)
        })
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}
