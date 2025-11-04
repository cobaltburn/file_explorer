use crate::{
    message::Message,
    model::explorer::Explorer,
    view::{file_view::file_view, side_bar_view::side_bar, top_bar_view::top_bar},
};
use iced::{
    Element, Font, Theme,
    widget::{column, container, row},
};

pub fn run() -> iced::Result {
    iced::application("file explorer", Explorer::update, Explorer::view)
        .default_font(Font::DEFAULT)
        .theme(|_| Theme::TokyoNightStorm)
        .run()
}

impl Explorer {
    pub fn view(&self) -> Element<'_, Message> {
        container(column![
            top_bar(self),
            row![side_bar(self), file_view(self)]
        ])
        .into()
    }
}
