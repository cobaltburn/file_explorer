use crate::actions::file_action::FileAction;
use crate::model::explorer::Explorer;
use iced::alignment::Horizontal;
use iced::widget::container::bordered_box;
use iced::widget::{column, container, scrollable, text};
use iced::{Background, Color, Element, Length};

pub fn side_bar(Explorer { side_bar_model, .. }: &Explorer) -> Element<'_, FileAction> {
    let side_column = column![text("Places")].extend(side_bar_model.place_buttons());
    container(scrollable(side_column.spacing(2).align_x(Horizontal::Left)))
        .style(|theme| bordered_box(theme).background(Background::Color(Color::TRANSPARENT)))
        .width(200)
        .height(Length::Fill)
        .padding(5)
        .into()
}
