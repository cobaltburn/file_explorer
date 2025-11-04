use crate::message::Message;
use iced::widget::Button;
use iced::widget::{button, container, row, svg, text};
use std::path::PathBuf;

pub fn file_button<'a>(svg_icon: PathBuf, size: f32) -> Button<'a, Message> {
    button(container(svg(svg_icon).width(size))).style(|theme, status| match status {
        button::Status::Hovered => button::primary(theme, status),
        _ => button::text(theme, status),
    })
}

pub fn svg_button(svg_icon: &str) -> Button<'_, Message> {
    button(container(svg(svg_icon))).style(|theme, status| match status {
        button::Status::Hovered => button::primary(theme, status),
        _ => button::text(theme, status),
    })
}

pub fn side_bar_button<'a>(icon: &'static str, name: &'static str) -> Button<'a, Message> {
    button(row![container(svg(icon)), text(name)]).style(|theme, status| match status {
        button::Status::Hovered => button::primary(theme, status),
        _ => button::text(theme, status),
    })
}
