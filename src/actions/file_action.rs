use crate::{
    actions::{navigate::Nav, open_action::OpenAction},
    message::Message,
    model::{entry::Entry, file_model::FileModel, top_bar_model::TopBar},
};
use iced::Task;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum FileAction {
    Dismiss,
    Search,
    SearchMode,
    SetEntries(Vec<Entry>),
    SetSearchUrls(Vec<PathBuf>),
    UpdateUrl(String),
    Navigate(Nav),
    Open(OpenAction),
}

impl From<Nav> for FileAction {
    fn from(navigation: Nav) -> Self {
        FileAction::Navigate(navigation)
    }
}

impl From<OpenAction> for FileAction {
    fn from(action: OpenAction) -> Self {
        FileAction::Open(action)
    }
}

impl FileModel {
    pub fn perform(&mut self, action: FileAction) -> Task<Message> {
        match action {
            FileAction::SetEntries(entries) => self.set_entries(entries).into(),
            FileAction::Dismiss => self.top_bar.url_bar.dismiss().into(),
            FileAction::Search => self.top_bar.search(),
            FileAction::SearchMode => self.top_bar.seach_mode().into(),
            FileAction::SetSearchUrls(urls) => self.top_bar.set_search_urls(urls).into(),
            FileAction::UpdateUrl(url) => self.top_bar.update_url(url),
            FileAction::Navigate(navigation) => self.navigate(navigation),
            FileAction::Open(action) => action.perform(),
        }
    }

    fn set_entries(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
    }
}

impl TopBar {
    pub fn update_url(&mut self, url: String) -> Task<Message> {
        self.url_bar.edit_url(url);

        if self.url_bar.url().ends_with('/') {
            Task::done(Message::GetSubDirs(PathBuf::from(
                self.url_bar.url().clone(),
            )))
        } else {
            Task::none()
        }
    }

    fn search(&mut self) -> Task<Message> {
        let path = PathBuf::from(&self.url_bar.url());
        if !path.exists() {
            return Task::none();
        }
        self.url_bar.to_select();
        Task::done(Nav::Folder(path).into())
    }

    fn set_search_urls(&mut self, urls: Vec<PathBuf>) {
        self.search_urls = urls;
    }

    fn seach_mode(&mut self) {
        self.url_bar.to_search();
    }
}
