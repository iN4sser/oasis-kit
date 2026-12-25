//! Duplicate finder, disk map and folder sorter.
use crate::{Result, Task, extension, picture, place, settings};
pub use oasis_catalog::wire::{Group, Item, Move};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::Read,
    path::{Path, PathBuf},
};

/// Links and files that only exist in the cloud are skipped, reading them
/// would leave the folder or start a download.
pub(crate) fn skip(e: &fs::DirEntry) -> bool {
    #[cfg(windows)]
    if let Ok(m) = e.metadata() {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & (0x400 | 0x1000 | 0x400000) != 0 {
            return true;
        }
    }
    e.file_type().map(|t| t.is_symlink()).unwrap_or(true)
}

pub fn duplicates(root: &Path, similar: bool, task: &Task) -> Result<Vec<Group>> {
    if !root.is_dir() {
        return Err("folder".into());
    }
    let mut sizes = BTreeMap::<u64, Vec<PathBuf>>::new();
    let mut todo = vec![root.to_owned()];
    while let Some(dir) = todo.pop() {
        task.check()?;
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            if skip(&e) {
                continue;
            }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
            } else if m.is_file() && m.len() > 0 {
                sizes.entry(m.len()).or_default().push(e.path());
            }
        }
    }
    let total = sizes.values().map(Vec::len).sum::<usize>().max(1);
    let (mut seen, mut groups) = (0, vec![]);
    let mut looks: Vec<(u64, Vec<(PathBuf, u64)>)> = vec![];
    for (size, files) in sizes.into_iter().rev() {
        // Only files of the same size can be identical.
        let mut same = HashMap::<[u8; 32], Vec<PathBuf>>::new();
        let single = files.len() == 1;
        for (i, f) in files.into_iter().enumerate() {
            task.check()?;
            seen += 1;
            task.progress(seen as f32 / total as f32);
            let key = if single {
                [0; 32]
            } else {
                match digest(&f, task) {
                    Ok(k) => k,
                    Err(e) if e == "cancelled" => return Err(e),
                    Err(_) => {
                        // Unreadable. Never treat it as equal to anything.
                        let mut k = [255; 32];
                        k[..8].copy_from_slice(&(i as u64).to_le_bytes());
                        k
                    }
                }
            };
            same.entry(key).or_default().push(f);
        }
        for mut files in same.into_values() {
            // The first one is kept: "photo.jpg" before "photo (1).jpg".
            files.sort_by_key(|f| (f.as_os_str().len(), f.clone()));
            if similar
                && matches!(extension(&files[0]).as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp")
                && let Ok(img) = picture::open(&files[0])
            {
                let look = fingerprint(&img);
                match looks.iter_mut().find(|(l, _)| (l ^ look).count_ones() <= 5) {
                    Some((_, list)) => list.push((files[0].clone(), size)),
                    None => looks.push((look, vec![(files[0].clone(), size)])),
                }
            }
            if files.len() > 1 {
                groups.push(Group { exact: true, size, files: strings(files) });
            }
        }
    }
    for (_, list) in looks {
        if list.len() > 1 {
            let size = list.iter().map(|f| f.1).max().unwrap_or_default();
            groups.push(Group { exact: false, size, files: strings(list.into_iter().map(|f| f.0).collect()) });
        }
    }
    Ok(groups)
}
fn strings(v: Vec<PathBuf>) -> Vec<String> {
    v.into_iter().map(|p| p.to_string_lossy().into_owned()).collect()
}
fn digest(p: &Path, task: &Task) -> Result<[u8; 32]> {
    let mut f = fs::File::open(p).map_err(|_| "missing-file")?;
    let (mut hash, mut buf) = (Sha256::new(), vec![0; 1 << 18]);
    loop {
        task.check()?;
        match f.read(&mut buf).map_err(|_| "missing-file")? {
            0 => return Ok(hash.finalize().into()),
            n => hash.update(&buf[..n]),
        }
    }
}
/// One bit per neighbour pair in a 9 × 8 thumbnail: is it getting darker?
fn fingerprint(img: &image::DynamicImage) -> u64 {
    let g = img.resize_exact(9, 8, image::imageops::FilterType::Triangle).into_luma8();
    (0..64).fold(0, |bits, i| {
        let (x, y) = (i % 8, i / 8);
        bits << 1 | (g.get_pixel(x, y)[0] > g.get_pixel(x + 1, y)[0]) as u64
    })
}
/// Moves copies to the trash, but always leaves one file of every group.
pub fn trash_copies(groups: &[Group], chosen: &[String]) -> Result<usize> {
    for g in groups {
        if g.files.iter().all(|f| chosen.contains(f) || !Path::new(f).is_file()) && g.files.iter().any(|f| chosen.contains(f)) {
            return Err("protected".into());
        }
    }
    let known: Vec<&String> = chosen.iter().filter(|c| groups.iter().any(|g| g.files.contains(c))).collect();
    trash::delete_all(&known).map_err(|_| "save")?;
    Ok(known.len())
}

/// The size of everything directly inside a folder, largest first.
pub fn disk(root: &Path, task: &Task) -> Result<Vec<Item>> {
    let entries: Vec<_> = fs::read_dir(root).map_err(|_| "folder")?.flatten().filter(|e| !skip(e)).collect();
    let mut items = vec![];
    for (i, e) in entries.iter().enumerate() {
        let Ok(m) = e.metadata() else { continue };
        let size = if m.is_dir() { weigh(&e.path(), task)? } else { used(&m) };
        items.push(Item {
            path: e.path().to_string_lossy().into_owned(),
            name: e.file_name().to_string_lossy().into_owned(),
            size,
            dir: m.is_dir(),
        });
        task.progress((i + 1) as f32 / entries.len() as f32);
    }
    items.sort_by_key(|i| std::cmp::Reverse(i.size));
    Ok(items)
}
/// Sparse files, such as /proc/kcore, claim far more than they use.
pub(crate) fn used(m: &fs::Metadata) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        m.len().min(m.blocks() * 512)
    }
    #[cfg(not(unix))]
    m.len()
}
fn weigh(dir: &Path, task: &Task) -> Result<u64> {
    let (mut sum, mut todo) = (0, vec![dir.to_owned()]);
    while let Some(d) = todo.pop() {
        task.check()?;
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            if skip(&e) {
                continue;
            }
            match e.metadata() {
                Ok(m) if m.is_dir() => todo.push(e.path()),
                Ok(m) => sum += used(&m),
                Err(_) => {}
            }
        }
    }
    Ok(sum)
}

/// Folder names of the sorter, in English and Arabic.
const KINDS: [(&str, &str, &str); 8] = [
    ("Pictures", "صور", "png jpg jpeg webp gif bmp tiff tif heic svg ico avif raw psd"),
    ("Videos", "فيديو", "mp4 mkv mov avi webm m4v wmv flv mpg mpeg 3gp"),
    ("Music", "صوتيات", "mp3 wav flac m4a aac ogg opus wma aiff"),
    ("Documents", "مستندات", "pdf doc docx xls xlsx ppt pptx odt ods odp rtf txt csv md epub pages numbers key"),
    ("Archives", "ملفات مضغوطة", "zip rar 7z tar gz bz2 xz zst"),
    ("Programs", "برامج", "exe msi dmg pkg deb rpm appimage apk ipa iso img"),
    ("Code", "برمجة", "rs py js ts html css json xml yml yaml toml sh ps1 c cpp h java cs go php sql ipynb"),
    ("Fonts", "خطوط", "ttf otf woff woff2"),
];
fn protected(root: &Path) -> bool {
    let Ok(root) = root.canonicalize() else { return true };
    let is = |p: Option<PathBuf>| p.and_then(|p| p.canonicalize().ok()).is_some_and(|p| p == root);
    // Programs keep loose files in these, moving them would break things.
    root.parent().is_none() || is(dirs::home_dir()) || is(dirs::config_dir()) || is(dirs::data_dir()) || is(dirs::data_local_dir())
        || ["/usr", "/etc", "/bin", "/lib", "/System", "/Library", "/Applications", "/opt", "/var"].iter().any(|p| root == Path::new(p) || (*p != "/var" && root.starts_with(p)))
        || std::env::var_os("SystemRoot").is_some_and(|p| root.starts_with(PathBuf::from(p).canonicalize().unwrap_or_default()))
        || ["ProgramFiles", "ProgramFiles(x86)", "ProgramData"].iter().filter_map(std::env::var_os).any(|p| root.starts_with(PathBuf::from(p).canonicalize().unwrap_or_default()))
}
/// What the sorter would do. Nothing moves yet.
pub fn plan(root: &Path, arabic: bool) -> Result<Vec<Move>> {
    if !root.is_dir() {
        return Err("folder".into());
    }
    if protected(root) {
        return Err("protected".into());
    }
    let mut moves = vec![];
    for e in fs::read_dir(root).map_err(|_| "folder")?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let part = [".part", ".crdownload", ".download", ".tmp"].iter().any(|x| name.ends_with(x));
        if skip(&e) || !e.path().is_file() || name.starts_with(['.', '~']) || name == "desktop.ini" || part {
            continue;
        }
        let ext = extension(&e.path());
        let Some(kind) = KINDS.iter().find(|k| k.2.split(' ').any(|x| x == ext)) else { continue };
        let folder = if arabic { kind.1 } else { kind.0 }.to_owned();
        moves.push(Move { from: e.path().to_string_lossy().into_owned(), name, folder });
    }
    moves.sort_by(|a, b| (&a.folder, &a.name).cmp(&(&b.folder, &b.name)));
    Ok(moves)
}
const HISTORY: &str = "sorter-history.json";
/// Carries out the plan. The history is saved after every step for undo.
pub fn sort(root: &Path, moves: &[Move]) -> Result<usize> {
    if protected(root) {
        return Err("protected".into());
    }
    let mut history: Vec<(String, String)> = vec![];
    for m in moves {
        let from = Path::new(&m.from);
        let known = KINDS.iter().any(|k| k.0 == m.folder || k.1 == m.folder);
        if from.parent() != Some(root) || !known || !from.is_file() {
            continue;
        }
        let dir = root.join(&m.folder);
        fs::create_dir_all(&dir).map_err(|_| "save")?;
        if let Ok(to) = place(from, &dir) {
            history.push((m.from.clone(), to.to_string_lossy().into_owned()));
            settings::write(HISTORY, &history)?;
        }
    }
    Ok(history.len())
}
pub fn can_undo() -> bool {
    !past().is_empty()
}
fn past() -> Vec<(String, String)> {
    fs::read(settings::config_dir().join(HISTORY)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn undo() -> Result<usize> {
    let mut left = vec![];
    let mut count = 0;
    for (from, to) in past().into_iter().rev() {
        let (a, b) = (Path::new(&from), Path::new(&to));
        if !b.is_file() {
            continue;
        }
        // Never write over a file that took the old place.
        if a.exists() || fs::rename(b, a).is_err() {
            left.push((from, to));
            continue;
        }
        count += 1;
        if let Some(dir) = b.parent() {
            // Only succeeds when the folder is empty.
            let _ = fs::remove_dir(dir);
        }
    }
    left.reverse();
    settings::write(HISTORY, &left)?;
    Ok(count)
}
