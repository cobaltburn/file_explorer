use crate::model::{file_model::FileModel, top_bar_model::TopBarModel};
use std::{env, path::PathBuf};

#[derive(Debug, Clone)]
pub struct Explorer {
    pub file_model: FileModel,
    pub top_bar_model: TopBarModel,
}

// TODO deal with different icon locations
impl Default for Explorer {
    fn default() -> Self {
        let current_dir = env::home_dir().unwrap_or(PathBuf::from("/"));
        let bar_path = current_dir.to_str().unwrap_or_default().to_string();
        let icons = current_dir.join(".local/share/icons/Sweet-Purple/Places");

        Explorer {
            top_bar_model: TopBarModel::new(bar_path),
            file_model: FileModel::new(current_dir, icons),
        }
    }
}

impl Explorer {}
