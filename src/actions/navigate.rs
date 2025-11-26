use crate::{
    actions::file_action::FileAction,
    message::{Message, display_error},
    model::file_model::FileModel,
};
use iced::Task;
use std::{mem, path::PathBuf};
use tokio::fs;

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
                self.top_bar.back_history.push_back(path);
                self.top_bar.forward_history.clear();

                Task::done(Message::OpenDir(self.current_dir.clone()))
            }
            Nav::Back => {
                let Some(mut path) = self.top_bar.back_history.pop_back() else {
                    return Task::none();
                };
                mem::swap(&mut self.current_dir, &mut path);
                self.top_bar.forward_history.push_back(path);

                Task::done(Message::OpenDir(self.current_dir.clone()))
            }
            Nav::Forward => {
                let Some(mut path) = self.top_bar.forward_history.pop_back() else {
                    return Task::none();
                };
                mem::swap(&mut self.current_dir, &mut path);
                self.top_bar.back_history.push_back(path);

                Task::done(Message::OpenDir(self.current_dir.clone()))
            }
            Nav::Out => {
                self.top_bar
                    .back_history
                    .push_back(self.current_dir.clone());
                if !self.current_dir.pop() {
                    return Task::none();
                };

                self.top_bar.forward_history.clear();
                Task::done(Message::OpenDir(self.current_dir.clone()))
            }
            Nav::Symlink(path) => Task::future(fs::read_link(path)).then(|path| match path {
                Ok(path) => Task::done(Nav::Folder(path).into()),
                Err(error) => Task::future(display_error(error.to_string())).discard(),
            }),
        }
        .chain(Task::done(
            FileAction::UpdateUrl(self.current_dir.to_string_lossy().to_string()).into(),
        ))
    }
}
