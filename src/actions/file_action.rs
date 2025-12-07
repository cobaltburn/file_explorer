use crate::{
    actions::{explorer_action::ExplorerAction, navigate::Nav, open_action::OpenAction},
    message::Message,
    model::{
        entry::Entry,
        file_model::FileModel,
        top_bar_model::{TopBar, UrlBar},
    },
};
use iced::{Task, widget::combo_box};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum FileAction {
    Search(String),
    SearchMode,
    SetEntries(Vec<Entry>),
    SetSearchUrls(Vec<PathBuf>),
    UpdateUrl(String),
    Navigate(Nav),
    NewTab(PathBuf),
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
            FileAction::Search(url) => self.top_bar.search(url),
            FileAction::SearchMode => self.top_bar.seach_mode().into(),
            FileAction::SetSearchUrls(urls) => self.top_bar.set_search_urls(urls).into(),
            FileAction::UpdateUrl(url) => self.top_bar.update_url(url),
            FileAction::Navigate(navigation) => self.navigate(navigation),
            FileAction::Open(action) => action.perform(),
            FileAction::NewTab(path) => Task::done(ExplorerAction::NewTab(path).into()),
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

    fn search(&mut self, url: String) -> Task<Message> {
        let path = PathBuf::from(url);
        if !path.exists() {
            return Task::none();
        }
        self.url_bar.to_select();
        Task::done(Nav::Folder(path).into())
    }

    fn set_search_urls(&mut self, paths: Vec<PathBuf>) {
        match &mut self.url_bar {
            UrlBar::Search { urls, url } => {
                let paths = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                *urls = combo_box::State::with_selection(paths, Some(&url));
            }
            UrlBar::Select { .. } => (),
        }
    }

    fn seach_mode(&mut self) {
        self.url_bar.to_search();
    }
}
