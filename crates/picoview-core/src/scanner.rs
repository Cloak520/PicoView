use std::path::Path;
use anyhow::{bail, Result};

use crate::models::{MediaItem, OpenTarget};

pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "tif",
];

pub struct Scanner;

impl Scanner {
    /// Check if a path has a supported image extension
    pub fn is_image_file<P: AsRef<Path>>(path: P) -> bool {
        if let Some(ext) = path.as_ref().extension().and_then(|e| e.to_str()) {
            let lower = ext.to_ascii_lowercase();
            return SUPPORTED_EXTENSIONS.contains(&lower.as_str());
        }
        false
    }

    /// Open a target file or directory and return sibling media items
    pub fn open_target_path<P: AsRef<Path>>(target_path: P) -> Result<OpenTarget> {
        let path = target_path.as_ref();
        if !path.exists() {
            bail!("路径不存在: {}", path.display());
        }

        if path.is_dir() {
            let items = Self::scan_folder_siblings(path)?;
            Ok(OpenTarget::Folder {
                folder_path: path.to_string_lossy().to_string(),
                items,
            })
        } else if Self::is_image_file(path) {
            let parent = match path.parent() {
                Some(p) if !p.as_os_str().is_empty() => p,
                _ => Path::new("."),
            };
            let siblings = Self::scan_folder_siblings(parent)?;
            let norm_target = path
                .canonicalize()
                .unwrap_or_else(|_| path.to_path_buf())
                .to_string_lossy()
                .to_string();
            let raw_target = path.to_string_lossy().to_string();
            let current_index = siblings
                .iter()
                .position(|it| {
                    it.path == raw_target
                        || Path::new(&it.path)
                            .canonicalize()
                            .map(|p| p.to_string_lossy() == norm_target)
                            .unwrap_or(false)
                })
                .unwrap_or(0);
            Ok(OpenTarget::SinglePhoto {
                siblings,
                current_index,
            })
        } else {
            bail!("不支持的文件类型，仅支持常见图片或文件夹")
        }
    }

    /// Fast scan of a single folder (non-recursive) for instant viewer navigation
    pub fn scan_folder_siblings<P: AsRef<Path>>(folder_path: P) -> Result<Vec<MediaItem>> {
        let path = folder_path.as_ref();
        let mut items = Vec::new();

        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && Self::is_image_file(&p) {
                    if let Some(item) = Self::path_to_media_item(&p) {
                        items.push(item);
                    }
                }
            }
        }

        // Sort case-insensitively by filename
        items.sort_by(|a, b| a.filename.to_lowercase().cmp(&b.filename.to_lowercase()));
        Ok(items)
    }

    /// Construct MediaItem from file metadata
    pub fn path_to_media_item(path: &Path) -> Option<MediaItem> {
        let metadata = std::fs::metadata(path).ok()?;
        let filename = path.file_name()?.to_string_lossy().to_string();
        let parent_dir = path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let size_bytes = metadata.len();
        let modified_ms = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mime_type = match ext.as_str() {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            "gif" => "image/gif",
            "bmp" => "image/bmp",
            "tiff" | "tif" => "image/tiff",
            _ => "application/octet-stream",
        }
        .to_string();

        Some(MediaItem {
            id: None,
            path: path.to_string_lossy().to_string(),
            filename,
            parent_dir,
            size_bytes,
            modified_ms,
            width: 0,
            height: 0,
            mime_type,
            date_taken: None,
        })
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx + 1 < UNITS.len() {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{bytes} B")
    } else {
        format!("{:.2} {}", size, UNITS[idx])
            .replace(".00 ", " ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_is_image_file() {
        assert!(Scanner::is_image_file("photo.JPG"));
        assert!(Scanner::is_image_file("a/b/img.webp"));
        assert!(Scanner::is_image_file("scan.tiff"));
        assert!(!Scanner::is_image_file("notes.txt"));
        assert!(!Scanner::is_image_file("no_ext"));
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
    }

    #[test]
    fn test_scan_and_open_target() {
        let dir = std::env::temp_dir().join(format!(
            "picoview_scan_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let p_b = dir.join("b.png");
        let p_a = dir.join("a.jpg");
        let p_txt = dir.join("readme.txt");
        fs::write(&p_b, b"fake").unwrap();
        fs::write(&p_a, b"fake").unwrap();
        fs::write(&p_txt, b"text").unwrap();

        let target = Scanner::open_target_path(&p_b).unwrap();
        match target {
            OpenTarget::SinglePhoto {
                siblings,
                current_index,
            } => {
                assert_eq!(siblings.len(), 2);
                assert_eq!(siblings[0].filename, "a.jpg");
                assert_eq!(siblings[1].filename, "b.png");
                assert_eq!(current_index, 1);
            }
            _ => panic!("expected SinglePhoto"),
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
