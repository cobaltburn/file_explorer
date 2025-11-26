use crate::actions::file_action::FileAction;
use crate::actions::navigate::Nav;
use crate::actions::open_action::OpenAction;
use crate::components::buttons::hovered;
use iced::advanced::overlay;
use iced::alignment::Horizontal;
use iced::widget::{Column, button, column, container, svg, text};
use iced::{Element, Length, Padding};
use iced_aw::ContextMenu;
use std::path::PathBuf;

pub const MIN_SIZE: f32 = 75.0;

#[derive(Debug, Clone, Hash)]
pub enum Entry {
    File(PathBuf),
    Dir(PathBuf),
    Symlink(PathBuf),
}

impl Entry {
    fn path(&self) -> &PathBuf {
        match self {
            Entry::File(path) => path,
            Entry::Dir(path) => path,
            Entry::Symlink(path) => path,
        }
    }

    fn get_content(&self, icons: &PathBuf) -> (PathBuf, FileAction) {
        let (file, message) = match self {
            Entry::Dir(path) => ("48/folder.svg", Nav::Folder(path.clone()).into()),
            Entry::Symlink(path) => ("48/folder.svg", Nav::Folder(path.clone()).into()),
            Entry::File(path) => (
                "16/folder-documents.svg",
                OpenAction::Open(path.clone()).into(),
            ),
        };

        (icons.join(file), message)
    }

    pub fn entry_container(&self, icons: &PathBuf, size: f32) -> Element<'static, FileAction> {
        let (icon, on_press) = self.get_content(icons);

        let file_name = self.path().file_name().unwrap_or_default();
        let name = file_name.to_string_lossy().to_string();

        let underlay = button(thumbnail(icon, size, name))
            .height(Length::Shrink)
            .width(size)
            .style(hovered)
            .padding([0, 10])
            .on_press(on_press);

        let overlay = match self {
            Entry::File(path_buf) => || {
                container(column![].spacing(5))
                    .style(container::rounded_box)
                    .padding(10)
                    .into()
            },
            Entry::Dir(path) | Entry::Symlink(path) => || {
                container(column![button(text!("open in new tab"))].spacing(5))
                    .style(container::rounded_box)
                    .padding(10)
                    .into()
            },
        };

        ContextMenu::new(underlay, overlay).into()
    }
}

fn thumbnail<T: 'static>(icon: PathBuf, size: f32, name: String) -> Column<'static, T> {
    column![
        container(svg(icon).height(size).width(size)).center_x(Length::Fill),
        text(name).center().size(13)
    ]
    .align_x(Horizontal::Center)
}

impl From<std::path::PathBuf> for Entry {
    fn from(path: std::path::PathBuf) -> Self {
        if path.is_dir() {
            Entry::Dir(path)
        } else if path.is_symlink() {
            Entry::Symlink(path)
        } else {
            Entry::File(path)
        }
    }
}
