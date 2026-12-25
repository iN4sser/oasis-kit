//! Preferences and folders.
use crate::Result;
pub use oasis_catalog::wire::Settings;
use serde::Serialize;
use std::{fs, path::PathBuf};

/// OASIS_KIT_HOME keeps everything in one folder, for tests and portable use.
pub fn config_dir() -> PathBuf {
    std::env::var_os("OASIS_KIT_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| dirs::config_dir().unwrap_or_default().join("Oasis Kit"))
}
pub fn data_dir() -> PathBuf {
    std::env::var_os("OASIS_KIT_HOME")
        .map(PathBuf::from)
        // On Windows the plain name is where the installer puts the program.
        .unwrap_or_else(|| dirs::data_local_dir().unwrap_or_default().join(if cfg!(windows) { "Oasis Kit Data" } else { "Oasis Kit" }))
}
pub fn load() -> Settings {
    let file = fs::read(config_dir().join("settings.json")).ok();
    let mut s: Settings = file.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    if !PathBuf::from(&s.output).is_absolute() {
        s.output = dirs::home_dir().unwrap_or_default().join("Oasis Kit").to_string_lossy().into_owned();
    }
    s
}
pub fn save(s: &Settings) -> Result<()> {
    write("settings.json", s)
}
/// Writes next to the old file first, so a crash never leaves half a file.
pub(crate) fn write(name: &str, value: &impl Serialize) -> Result<()> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|_| "save")?;
    let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(|_| "save")?;
    serde_json::to_writer_pretty(&mut tmp, value).map_err(|_| "save")?;
    tmp.persist(dir.join(name)).map_err(|_| "save")?;
    Ok(())
}
