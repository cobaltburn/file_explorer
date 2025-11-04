use crate::{
    actions::top_bar_action::TopBarAction,
    message::Message,
    model::{entry::Entry, file_model::FileModel},
};
use iced::Task;
use std::{mem, path::PathBuf};
use tokio::fs;

#[derive(Debug, Clone)]
pub enum FileAction {
    SetEntries(Vec<Entry>),
    Navigate(Nav),
}

impl Into<Task<Message>> for FileAction {
    fn into(self) -> Task<Message> {
        Task::done(self.into())
    }
}

impl FileModel {
    pub fn perform(&mut self, action: FileAction) -> Task<Message> {
        match action {
            FileAction::SetEntries(entries) => self.set_entries(entries).into(),
            FileAction::Navigate(navigation) => self.navigate(navigation),
        }
    }

    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
    }
}

#[derive(Debug, Clone)]
pub enum Nav {
    Back,
    Folder(PathBuf),
    Symlink(PathBuf),
    Forward,
    Out,
}

impl FileModel {
    pub fn navigate(&mut self, navigation: Nav) -> Task<Message> {
        match navigation {
            Nav::Folder(mut path) => {
                mem::swap(&mut self.current_dir, &mut path);
                self.back_history.push_back(path);
                self.forward_history.clear();

                Task::done(Message::Open(self.current_dir.clone()))
            }
            Nav::Back => {
                let Some(mut path) = self.back_history.pop_back() else {
                    return Task::none();
                };
                mem::swap(&mut self.current_dir, &mut path);
                self.forward_history.push_back(path);

                Task::done(Message::Open(self.current_dir.clone()))
            }
            Nav::Forward => {
                let Some(mut path) = self.forward_history.pop_back() else {
                    return Task::none();
                };
                mem::swap(&mut self.current_dir, &mut path);
                self.back_history.push_back(path);

                Task::done(Message::Open(self.current_dir.clone()))
            }
            Nav::Out => {
                self.back_history.push_back(self.current_dir.clone());
                if !self.current_dir.pop() {
                    return Task::none();
                };

                self.forward_history.clear();
                Task::done(Message::Open(self.current_dir.clone()))
            }
            Nav::Symlink(path) => Task::perform(fs::read_link(path), |path| match path {
                Ok(path) => Nav::Folder(path).into(),
                Err(error) => Message::Error(error.to_string()),
            }),
        }
        .chain(Task::done(
            TopBarAction::UpdateBar(self.current_dir.to_string_lossy().to_string()).into(),
        ))
    }
}
