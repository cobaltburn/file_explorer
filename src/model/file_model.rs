use crate::model::{entry::Entry, top_bar_model::TopBar};
use freedesktop_icons::default_theme_gtk;
use iced_aw::TabLabel;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct FileModel {
    pub top_bar: TopBar,
    pub image_size: f32,
    pub entries: Vec<Entry>,
    pub current_dir: PathBuf,
}

impl FileModel {
    pub fn new(current_dir: PathBuf) -> Self {
        let theme = default_theme_gtk().unwrap_or_default();
        let bar_path = current_dir.to_str().unwrap_or_default().to_string();
        let entries = match current_dir.read_dir() {
            Ok(dirs) => dirs
                .into_iter()
                .flatten()
                .map(|e| (e.path(), theme.as_str()).into())
                .collect(),
            Err(_) => Vec::new(),
        };

        FileModel {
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

/* impl From<PathBuf> for FileModel {
    fn from(path: PathBuf) -> Self {
        let home = env::home_dir().unwrap_or(PathBuf::from("/"));
        let icons = home.join(".local/share/icons/Sweet-Purple/Places");
        FileModel::new(path, icons)
    }
} */
