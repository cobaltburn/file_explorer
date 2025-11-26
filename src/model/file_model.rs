use crate::model::{entry::Entry, top_bar_model::TopBar};
use iced_aw::TabLabel;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FileModel {
    pub top_bar: TopBar,
    pub image_size: f32,
    pub entries: Vec<Entry>,
    pub current_dir: PathBuf,
    pub icons: PathBuf,
}

impl FileModel {
    pub fn new(current_dir: PathBuf, icons: PathBuf) -> Self {
        let bar_path = current_dir.to_str().unwrap_or_default().to_string();
        let entries = match current_dir.read_dir() {
            Ok(dirs) => dirs
                .into_iter()
                .flatten()
                .map(|e| e.path().into())
                .collect(),
            Err(_) => Vec::new(),
        };

        FileModel {
            icons,
            entries,
            current_dir,
            image_size: 100.0,
            top_bar: TopBar::new(bar_path),
        }
    }

    pub fn tab_label(&self) -> TabLabel {
        let name = self.current_dir.file_name().unwrap_or_default();
        TabLabel::Text(name.to_string_lossy().into_owned())
    }
}
