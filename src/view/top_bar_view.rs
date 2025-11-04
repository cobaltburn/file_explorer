use crate::actions::file_action::Nav;
use crate::actions::top_bar_action::TopBarAction;
use crate::{components::buttons::svg_button, message::Message, model::explorer::Explorer};
use iced::widget::{container, row, text_input};
use iced::{Length, widget::Container};
use std::ops::Not;
use std::path::PathBuf;

pub fn top_bar(state: &Explorer) -> Container<'_, Message> {
    let back_press = (state.file_model.back_history.is_empty().not()).then_some(Nav::Back.into());
    let forward_press =
        (state.file_model.forward_history.is_empty().not()).then_some(Nav::Forward.into());
    let out_press = (state.file_model.current_dir != PathBuf::from("/")).then_some(Nav::Out.into());

    let width = 40;
    let bar = row![
        svg_button("./icons/left-arrow.svg")
            .width(width)
            .on_press_maybe(back_press),
        svg_button("./icons/right-arrow.svg")
            .width(width)
            .on_press_maybe(forward_press),
        svg_button("./icons/up-arrow.svg")
            .width(width)
            .on_press_maybe(out_press),
    ];

    let part = match state.top_bar_model.edit_bar {
        true => path_bar_input(state),
        false => path_bar_buttons(state),
    };

    container(bar.push(part))
        .height(25)
        .width(Length::Fill)
        .style(|theme| container::bordered_box(theme))
}

pub fn path_bar_input(state: &Explorer) -> Container<'_, Message> {
    container(row![
        text_input("/", &state.top_bar_model.path_bar)
            .on_input(|p| TopBarAction::UpdateBar(p).into())
            .size(14)
    ])
    .height(Length::Fill)
    .width(Length::Fill)
}

pub fn path_bar_buttons(state: &Explorer) -> Container<'_, Message> {
    container(state.top_bar_model.path_bar_buttons())
        .height(Length::Fill)
        .width(Length::Fill)
}
