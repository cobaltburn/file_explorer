use crate::{
    message::Message,
    model::explorer::Explorer,
    view::{file_view::file_view, side_bar_view::side_bar, top_bar_view::top_bar},
};
use iced::{
    Element, Font, Theme,
    widget::{column, container, row},
};
use iced_aw::iced_fonts;

pub fn run() -> iced::Result {
    iced::application("file explorer", Explorer::update, Explorer::view)
        .default_font(Font::DEFAULT)
        .font(iced_fonts::REQUIRED_FONT_BYTES)
        .theme(|_| Theme::TokyoNightStorm)
        .run()
}

impl Explorer {
    pub fn view(&self) -> Element<'_, Message> {
        container(column![
            top_bar(self).map(Into::into),
            row![side_bar(self).map(Into::into), file_view(self)]
        ])
        .into()
    }
}
