use crate::message::Message;
use iced::Task;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum OpenAction {
    Open(PathBuf),
}

impl OpenAction {
    pub fn perform(self) -> Task<Message> {
        match self {
            OpenAction::Open(path) => Task::done(open::that_detached(path)).then(|r| match r {
                Ok(_) => Task::none(),
                Err(err) => Task::done(Message::Error(err.to_string())),
            }),
        }
    }
}
