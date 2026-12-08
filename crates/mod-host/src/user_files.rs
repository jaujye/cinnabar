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
    if let Some(folder) = relative.strip_suffix('/') {
        return list_inside(&root, folder).map(String::into_bytes);
    }
    let directory = crate::local_files::Directory::open(&root).ok()?;
    directory.read(Path::new(relative), MAX_FILE_BYTES).ok()
}

/// Lists a sub-folder named by plain `/`-separated components, staying inside `root`.
fn list_inside(root: &Path, folder: &str) -> Option<String> {
    let mut dir = root.to_path_buf();
    for part in folder.split('/') {
        let plain = !part.is_empty() && part != "." && part != ".." && !part.contains(['\\', ':']);
        if !plain {
            return None;
        }
        dir.push(part);
    }
    // Refuse links that lead out of the folder.
    let real = dir.canonicalize().ok()?;
    (real.starts_with(root) && real.is_dir()).then(|| list(&real))
}

/// Entries directly inside the folder, sorted, newline separated: files by name, sub-folders
/// with a trailing `/`. Links are left out.
fn list(root: &Path) -> String {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let kind = entry.file_type().ok()?;
            let name = entry.file_name().into_string().ok()?;
            if kind.is_file() {
                Some(name)
            } else if kind.is_dir() {
                Some(format!("{name}/"))
            } else {
                None
            }
        })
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

        std::fs::create_dir_all(base.join(FOLDER).join("sub")).unwrap();
        std::fs::write(base.join(FOLDER).join("sub").join("c.litematic"), b"three").unwrap();

        assert_eq!(read("schematics/").unwrap(), b"a.mcstructure\nb.mcstructure\nsub/");
        assert_eq!(read("schematics/sub/").unwrap(), b"c.litematic");
        assert_eq!(read("schematics/sub/c.litematic").unwrap(), b"three");
        assert!(read("schematics/../").is_none());
        assert!(read("schematics/sub/../../").is_none());
        assert_eq!(read("schematics/a.mcstructure").unwrap(), b"one");
        assert!(read("schematics/../secret.txt").is_none());
        assert!(read("schematics/missing").is_none());
        assert!(read("other/a.mcstructure").is_none());
        let _ = std::fs::remove_dir_all(&base);
    }
}
