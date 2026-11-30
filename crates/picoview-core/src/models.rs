use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaItem {
    pub id: Option<i64>,
    pub path: String,
    pub filename: String,
    pub parent_dir: String,
    pub size_bytes: u64,
    pub modified_ms: u64,
    pub width: u32,
    pub height: u32,
    pub mime_type: String,
    pub date_taken: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ExifData {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub focal_length: Option<String>,
    pub f_number: Option<String>,
    pub exposure_time: Option<String>,
    pub iso: Option<u32>,
    pub date_time_original: Option<String>,
    pub orientation: Option<u32>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentItem {
    pub path: String,
    pub filename: String,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum OpenTarget {
    Folder {
        folder_path: String,
        items: Vec<MediaItem>,
    },
    SinglePhoto {
        siblings: Vec<MediaItem>,
        current_index: usize,
    },
}
