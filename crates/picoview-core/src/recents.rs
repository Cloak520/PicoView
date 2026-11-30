use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::RecentItem;

const MAX_RECENTS: usize = 12;

pub struct RecentsStore;

impl RecentsStore {
    pub fn default_path() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("PicoView")
            .join("recents.json")
    }

    pub fn load_from(path: &Path) -> Vec<RecentItem> {
        let Ok(raw) = fs::read_to_string(path) else {
            return Vec::new();
        };
        serde_json::from_str::<Vec<RecentItem>>(&raw).unwrap_or_default()
    }

    pub fn load() -> Vec<RecentItem> {
        Self::load_from(&Self::default_path())
    }

    pub fn save_to(path: &Path, recents: &[RecentItem]) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(recents) {
            let _ = fs::write(path, json);
        }
    }

    pub fn save(recents: &[RecentItem]) {
        Self::save_to(&Self::default_path(), recents);
    }

    pub fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0)
    }

    pub fn add_entry(recents: &mut Vec<RecentItem>, path: String, filename: String) {
        recents.retain(|item| item.path != path);
        recents.insert(
            0,
            RecentItem {
                path,
                filename,
                timestamp_ms: Self::now_ms(),
            },
        );
        recents.truncate(MAX_RECENTS);
    }

    pub fn format_relative_time(timestamp_ms: u64, now_ms: u64) -> String {
        let diff_ms = now_ms.saturating_sub(timestamp_ms);
        let mins = diff_ms / 60_000;
        if mins < 1 {
            "刚刚".to_string()
        } else if mins < 60 {
            format!("{mins} 分钟前")
        } else {
            let hours = mins / 60;
            if hours < 24 {
                format!("{hours} 小时前")
            } else {
                let days = hours / 24;
                format!("{days} 天前")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_and_deduplicate_recents() {
        let mut recents = Vec::new();
        for i in 0..15 {
            RecentsStore::add_entry(&mut recents, format!("/img/{i}.jpg"), format!("{i}.jpg"));
        }
        assert_eq!(recents.len(), 12);
        assert_eq!(recents[0].filename, "14.jpg");

        RecentsStore::add_entry(&mut recents, "/img/5.jpg".to_string(), "5.jpg".to_string());
        assert_eq!(recents.len(), 12);
        assert_eq!(recents[0].filename, "5.jpg");
    }

    #[test]
    fn test_format_relative_time() {
        let now = 1_000_000_000_u64;
        assert_eq!(RecentsStore::format_relative_time(now - 10_000, now), "刚刚");
        assert_eq!(
            RecentsStore::format_relative_time(now - 5 * 60_000, now),
            "5 分钟前"
        );
        assert_eq!(
            RecentsStore::format_relative_time(now - 3 * 3_600_000, now),
            "3 小时前"
        );
        assert_eq!(
            RecentsStore::format_relative_time(now - 2 * 86_400_000, now),
            "2 天前"
        );
    }
}
