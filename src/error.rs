use iced::Task;
use thiserror::Error;

use crate::message::Message;

#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
}

impl Into<Task<Message>> for Error {
    fn into(self) -> Task<Message> {
        Task::done(Message::Error(self.to_string()))
    }
}
