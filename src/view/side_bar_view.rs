use crate::{message::Message, model::explorer::Explorer};
use iced::widget::{Container, container::bordered_box};
use iced::widget::{column, container, scrollable, text};
use iced::{Background, Color, Length};

pub fn side_bar(state: &Explorer) -> Container<'_, Message> {
    container(scrollable(column![text("filler text")]))
        .style(|theme| bordered_box(theme).background(Background::Color(Color::TRANSPARENT)))
        .width(200)
        .height(Length::Fill)
        .padding(5)
}
