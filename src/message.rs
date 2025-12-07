use crate::{
    actions::{explorer_action::ExplorerAction, file_action::FileAction, navigate::Nav},
    error::Error,
    model::{entry::Entry, explorer::Explorer},
};
use freedesktop_icons::default_theme_gtk;
use iced::Task;
use std::path::PathBuf;
use tokio::fs;

#[derive(Debug, Clone)]
pub enum Message {
    OpenDir(PathBuf),
    GetSubDirs(PathBuf),
    FileAction(FileAction),
    ExplorerAction(ExplorerAction),
    Error(String),
}

impl Explorer {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FileAction(action) => self
                .file_models
                .get_mut(self.active_tab)
                .unwrap()
                .perform(action),
            Message::ExplorerAction(action) => self.perform(action),
            Message::Error(error) => Task::future(display_error(error)).discard(),
            Message::GetSubDirs(path) => Task::perform(get_sub_dirs(path), |urls| match urls {
                Ok(urls) => FileAction::SetSearchUrls(urls).into(),
                Err(error) => Message::Error(error.to_string()),
            }),
            Message::OpenDir(path) => Task::perform(get_dir(path), |entries| match entries {
                Ok(entries) => FileAction::SetEntries(entries).into(),
                Err(error) => Message::Error(error.to_string()),
            }),
        }
    }
}

impl From<FileAction> for Message {
    fn from(action: FileAction) -> Self {
        Message::FileAction(action)
    }
}

impl From<Nav> for Message {
    fn from(navigation: Nav) -> Self {
        Message::FileAction(FileAction::Navigate(navigation))
    }
}

impl From<ExplorerAction> for Message {
    fn from(action: ExplorerAction) -> Self {
        Message::ExplorerAction(action)
    }
}

pub async fn get_dir(path: PathBuf) -> Result<Vec<Entry>, Error> {
    let mut read_dir = fs::read_dir(&path).await?;
    let mut entries = Vec::new();
    let theme = default_theme_gtk().unwrap_or_default();

    while let Some(entry) = read_dir.next_entry().await? {
        entries.push((entry.path(), theme.as_str()).into());
    }
    Ok(entries)
}

// TODO think about symlinks
pub async fn get_sub_dirs(path: PathBuf) -> Result<Vec<PathBuf>, Error> {
    let mut read_dir = fs::read_dir(&path).await?;
    let mut sub_dirs = Vec::new();

    while let Some(entry) = read_dir.next_entry().await? {
        let dir_path = entry.path();
        if dir_path.is_dir() {
            sub_dirs.push(dir_path);
        }
    }

    Ok(sub_dirs)
}

pub async fn display_error(error: String) {
    _ = rfd::AsyncMessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_description(error)
        .set_buttons(rfd::MessageButtons::Ok)
        .set_title("error message")
        .show()
        .await;
}
