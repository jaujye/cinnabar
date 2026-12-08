//! Read-only player files a mod may open through `assets` paths under [`PREFIX`].
//!
//! The folder sits beside the loaded mod (`<mod dir>/schematics`). Reads go through
//! [`crate::local_files::Directory`], so paths must stay inside it and links are refused.
//! Asking for the bare prefix returns the folder's file names, one per line.

use std::{
    path::{Path, PathBuf},
    sync::RwLock,
};

/// Asset paths starting with this read the player's schematic folder.
pub const PREFIX: &str = "schematics/";
/// Folder name created beside the mod.
pub const FOLDER: &str = "schematics";
/// Largest file served, in bytes; larger reads must use `read-range`.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

static ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Records the folder beside a mod's settings anchor and creates it when missing.
pub(crate) fn anchor(settings_anchor: &Path) {
    let Some(parent) = settings_anchor.parent() else {
        return;
    };
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let dir = parent.join(FOLDER);
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut root) = ROOT.write() {
        *root = Some(dir);
    }
}

fn root() -> Option<PathBuf> {
    ROOT.read().ok()?.clone()?.canonicalize().ok()
}

/// The schematic folder of the most recently loaded mod, for the client to save into.
pub fn folder() -> Option<PathBuf> {
    root()
}

/// The bytes for an asset path under [`PREFIX`], or `None` for other paths and failures.
pub(crate) fn read(path: &str) -> Option<Vec<u8>> {
    let relative = path.strip_prefix(PREFIX)?;
    let root = root()?;
    if relative.is_empty() {
        return Some(list(&root).into_bytes());
    }
    let directory = crate::local_files::Directory::open(&root).ok()?;
    directory.read(Path::new(relative), MAX_FILE_BYTES).ok()
}

/// Regular file names directly inside the folder, sorted, newline separated.
fn list(root: &Path) -> String {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_reads_inside_the_folder_only() {
        let base = std::env::temp_dir().join(format!("cinnabar-user-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        anchor(&base.join("mod.wasm"));
        std::fs::write(base.join(FOLDER).join("b.mcstructure"), b"two").unwrap();
        std::fs::write(base.join(FOLDER).join("a.mcstructure"), b"one").unwrap();
        std::fs::write(base.join("secret.txt"), b"no").unwrap();

        assert_eq!(read("schematics/").unwrap(), b"a.mcstructure\nb.mcstructure");
        assert_eq!(read("schematics/a.mcstructure").unwrap(), b"one");
        assert!(read("schematics/../secret.txt").is_none());
        assert!(read("schematics/missing").is_none());
        assert!(read("other/a.mcstructure").is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
