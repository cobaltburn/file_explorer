use crate::model::entry::Entry;
use std::{collections::VecDeque, path::PathBuf};

#[derive(Debug, Clone)]
pub struct FileModel {
    pub image_size: f32,
    pub entries: Vec<Entry>,
    pub current_dir: PathBuf,
    pub back_history: VecDeque<PathBuf>,
    pub forward_history: VecDeque<PathBuf>,
    pub icons: PathBuf,
}

impl FileModel {
    pub fn new(current_dir: PathBuf, icons: PathBuf) -> Self {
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
            image_size: 75.0,
            back_history: VecDeque::new(),
            forward_history: VecDeque::new(),
        }
    }
}
