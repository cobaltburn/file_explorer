use crate::model::{file_model::FileModel, side_bar_model::SideBarModel};
use std::{env, path::PathBuf};

#[derive(Debug, Clone)]
pub struct Explorer {
    pub active_tab: usize,
    pub file_models: Vec<FileModel>,
    pub side_bar_model: SideBarModel,
}

// TODO deal with different icon locations
impl Default for Explorer {
    fn default() -> Self {
        let home = env::home_dir().unwrap_or(PathBuf::from("/"));
        let icons = home.join(".local/share/icons/Sweet-Purple/Places");

        Explorer {
            active_tab: 0,
            file_models: vec![
                FileModel::new(home.clone(), icons.clone()),
                FileModel::new(home.clone(), icons.clone()),
                FileModel::new(home, icons),
            ],
            side_bar_model: SideBarModel::new(),
        }
    }
}

impl Explorer {}
