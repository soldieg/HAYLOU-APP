use sha2::{Digest, Sha256};
use std::{fs, io, process::Command};

// The GitHub Pages entry point is also the offline desktop view.
const PAGE: &[u8] = include_bytes!("../../../docs/index.html");

pub fn open() -> io::Result<()> {
    let digest = format!("{:x}", Sha256::digest(PAGE));
    let folder = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Haylou Studio")
        .join("Hello App")
        .join(digest);
    fs::create_dir_all(&folder)?;
    let page = folder.join("Hello App.html");
    if fs::read(&page).as_deref().ok() != Some(PAGE) {
        fs::write(&page, PAGE)?;
    }
    Command::new("explorer.exe").arg(page).spawn()?;
    Ok(())
}
