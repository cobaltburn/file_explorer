use crate::{
    message::Message,
    model::{explorer::Explorer, file_model::FileModel},
};
use iced::Task;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ExplorerAction {
    SelectTab(usize),
    CloseTab(usize),
    NewTab(PathBuf),
}

impl Explorer {
    pub fn perform(&mut self, action: ExplorerAction) -> Task<Message> {
        match action {
            ExplorerAction::SelectTab(tab) => self.select_tab(tab).into(),
            ExplorerAction::CloseTab(tab) => self.close_tab(tab).into(),
            ExplorerAction::NewTab(path) => self.add_tab(path).into(),
        }
    }

    fn select_tab(&mut self, tab: usize) {
        self.active_tab = tab;
    }

    fn close_tab(&mut self, tab: usize) {
        self.file_models.remove(tab);
        if self.file_models.len() + 1 > tab {
            self.active_tab = self.file_models.len().checked_sub(1).unwrap_or_default();
        }
        log::debug!("active tab: {}", self.active_tab);
    }

    fn add_tab(&mut self, path: PathBuf) {
        let tab = FileModel::new(path);
        self.file_models.push(tab);
        self.active_tab = self.file_models.len() - 1;
    }
}
