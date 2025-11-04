use crate::{message::Message, model::explorer::Explorer};
use iced::Task;

#[derive(Debug, Clone)]
pub enum ExplorerAction {}

impl Explorer {
    pub fn perform(&mut self, action: ExplorerAction) -> Task<Message> {
        match action {}
    }
}
