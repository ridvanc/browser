//! Klasörü izler; dosya değişince sayfayı yeniletir (kendi canlı yenilemesi olmayan projeler için).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Büyük projede bile saniyede bir tarama ucuz kalsın
const FILE_LIMIT: usize = 5000;

const SKIPPED: &[&str] = &["node_modules", "target", "dist", "build", "__pycache__", "venv", "vendor"];

#[derive(Clone)]
pub struct Watch {
    pub tab: u64,
    pub directory: PathBuf,
    /// Son taramanın özeti; ilki bitmediyse yok
    pub mark: Option<u64>,
}

/// Klasörün içeriğini özetler: dosya eklenince, silinince ya da değişince sonuç değişir.
pub fn mark(directory: &Path) -> u64 {
    let mut queue = vec![directory.to_path_buf()];
    let mut sum = 0u64;
    let mut seen = 0usize;
    while let Some(directory) = queue.pop() {
        let Ok(entries) = fs::read_dir(&directory) else { continue };
        for entry in entries {
            let Ok(entry) = entry else { continue };
            let name = entry.file_name().to_string_lossy().to_string();
            let Ok(kind) = entry.file_type() else { continue };
            if name.starts_with('.') || kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if !SKIPPED.contains(&name.as_str()) {
                    queue.push(entry.path());
                }
                continue;
            }
            seen += 1;
            if seen > FILE_LIMIT {
                return sum;
            }
            let Ok(info) = entry.metadata() else { continue };
            let time = info.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
            let nanos = time.map(|t| t.as_nanos() as u64).unwrap_or(0);
            // Sıradan bağımsız olsun diye dosya özetleri toplanır
            let mut hash = nanos ^ info.len().rotate_left(32);
            for byte in name.bytes() {
                hash = (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3);
            }
            sum = sum.wrapping_add(hash);
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_changes_but_not_ignored_folders() {
        let root = std::env::temp_dir().join(format!("tuy-izle-{}", std::process::id()));
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::write(root.join("src/a.css"), "1").unwrap();
        let first = mark(&root);
        assert_eq!(first, mark(&root));
        fs::write(root.join("node_modules/x.js"), "1").unwrap();
        fs::write(root.join(".gizli"), "1").unwrap();
        assert_eq!(first, mark(&root));
        fs::write(root.join("src/a.css"), "22").unwrap();
        let second = mark(&root);
        assert_ne!(first, second);
        fs::remove_file(root.join("src/a.css")).unwrap();
        assert_ne!(second, mark(&root));
        fs::remove_dir_all(&root).unwrap();
    }
}
