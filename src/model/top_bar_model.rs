use crate::{actions::file_action::Nav, message::Message};
use iced::{
    Length,
    widget::{Row, button, container, row, svg, text},
};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct TopBarModel {
    pub path_bar: String,
    pub edit_bar: bool,
}

impl TopBarModel {
    pub fn new(bar_path: String) -> TopBarModel {
        TopBarModel {
            path_bar: bar_path,
            edit_bar: false,
        }
    }
}

impl TopBarModel {
    pub fn path_bar_buttons(&self) -> Row<'_, Message> {
        let full_path = Path::new(&self.path_bar);
        let mut path = PathBuf::new();
        let mut path_row = Row::new();

        for part in full_path {
            path = path.join(part);
            let arrow = (full_path != path).then_some(
                container(svg("./icons/right-arrow.svg"))
                    .width(10)
                    .center_y(Length::Fill),
            );

            let part_button = button(
                row![text(part.to_string_lossy()).size(14).center(),]
                    .push_maybe(arrow)
                    .spacing(10),
            )
            .on_press(Nav::Folder(path.clone()).into())
            .style(|theme, status| match status {
                button::Status::Hovered => button::primary(theme, status),
                _ => button::text(theme, status),
            });

            path_row = path_row.push(part_button);
        }

        path_row
    }
}
