use crate::{
    actions::{
        explorer_action::ExplorerAction,
        file_action::{FileAction, Nav},
        top_bar_action::TopBarAction,
    },
    error::Error,
    model::{entry::Entry, explorer::Explorer},
};
use iced::Task;
use std::path::PathBuf;
use tokio::fs;

#[derive(Debug, Clone)]
pub enum Message {
    Open(PathBuf),
    FileAction(FileAction),
    ExplorerAction(ExplorerAction),
    TopBarAction(TopBarAction),
    Error(String),
}

impl Explorer {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::FileAction(action) => self.file_model.perform(action),
            Message::ExplorerAction(action) => self.perform(action),
            Message::TopBarAction(action) => self.top_bar_model.perform(action),
            Message::Error(error) => Task::future(display_error(error)).discard(),
            Message::Open(path) => Task::perform(get_dir(path), |entries| match entries {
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
    fn from(value: Nav) -> Self {
        Message::FileAction(FileAction::Navigate(value))
    }
}

impl From<ExplorerAction> for Message {
    fn from(action: ExplorerAction) -> Self {
        Message::ExplorerAction(action)
    }
}

impl From<TopBarAction> for Message {
    fn from(action: TopBarAction) -> Self {
        Message::TopBarAction(action)
    }
}

pub async fn get_dir(path: PathBuf) -> Result<Vec<Entry>, Error> {
    let mut read_dir = fs::read_dir(&path).await?;
    let mut entries = Vec::new();

    while let Some(entry) = read_dir.next_entry().await? {
        entries.push(entry.path().into());
    }
    Ok(entries)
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
