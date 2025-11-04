use crate::{message::Message, model::top_bar_model::TopBarModel};
use iced::Task;

#[derive(Debug, Clone)]
pub enum TopBarAction {
    UpdateBar(String),
}

impl TopBarModel {
    pub fn perform(&mut self, action: TopBarAction) -> Task<Message> {
        match action {
            TopBarAction::UpdateBar(content) => self.update_bar(content).into(),
        }
    }

    pub fn update_bar(&mut self, content: String) {
        self.path_bar = content;
    }
}
