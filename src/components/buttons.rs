use crate::components::thumbnail::thumbnail;
use crate::message::Message;
use iced::Theme;
use iced::alignment::Horizontal;
use iced::widget::Button;
use iced::widget::{button, column, container, row, svg, text};
use std::path::PathBuf;

pub const MIN_SIZE: f32 = 75.0;

pub fn file_button(
    path: &PathBuf,
    svg_icon: PathBuf,
    name: String,
    size: f32,
) -> Button<'static, Message> {
    let mut width = size + 25.0;
    if width < MIN_SIZE {
        width = MIN_SIZE;
    }
    // let x = column![thumbnail(path, svg_icon, size)];

    button(
        column![
            // svg(svg_icon).width(size).height(size),Z
            thumbnail(path, svg_icon, size),
            text(name).center().size(13)
        ]
        .align_x(Horizontal::Center),
    )
    .width(width)
    .style(hovered)
}

pub fn svg_button<T: 'static>(svg_icon: &str) -> Button<'_, T> {
    button(container(svg(svg_icon))).style(hovered)
}

pub fn side_bar_button<T: 'static>(icon: &'static str, name: &'static str) -> Button<'static, T> {
    button(row![container(svg(icon)), text(name)]).style(hovered)
}

pub fn hovered(theme: &Theme, status: button::Status) -> button::Style {
    match status {
        button::Status::Hovered => button::primary(theme, status),
        _ => button::text(theme, status),
    }
}
