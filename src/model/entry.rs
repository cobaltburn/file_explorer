use crate::{actions::file_action::Nav, components::buttons::file_button, message::Message};
use iced::{
    Element,
    alignment::Horizontal,
    widget::{column, container, text},
};
use std::path::PathBuf;

#[derive(Debug, Clone, Hash)]
pub enum Entry {
    File(PathBuf),
    Dir(PathBuf),
    Symlink(PathBuf),
    Unknown(PathBuf),
}

pub const MIN_CONTAINER_WIDTH: f32 = 75.0;

impl Entry {
    fn get_content(&self) -> (&PathBuf, &str, Option<Message>) {
        match self {
            Entry::File(path) => (path, "16/folder-documents.svg", None),
            Entry::Dir(path) => (
                path,
                "48/folder.svg",
                Some(Nav::Folder(path.clone()).into()),
            ),
            Entry::Symlink(path) => (
                path,
                "48/folder.svg",
                Some(Nav::Folder(path.clone()).into()),
            ),
            Entry::Unknown(path) => (path, "16/folder-documents.svg", None),
        }
    }

    pub fn entry_container<'a>(&self, icons: &PathBuf, image_size: f32) -> Element<'a, Message> {
        let (path, icon_file, on_press) = self.get_content();
        let icon = icons.join(icon_file);
        let file_name = path.file_name().unwrap_or_default();
        let name = file_name.to_string_lossy().to_string();
        let mut container_width = image_size + 25.0;
        if container_width < MIN_CONTAINER_WIDTH {
            container_width = MIN_CONTAINER_WIDTH;
        }

        container(
            column![
                file_button(icon, image_size).on_press_maybe(on_press),
                text(name)
            ]
            .align_x(Horizontal::Center),
        )
        .width(container_width)
        .into()
    }
}

impl From<std::path::PathBuf> for Entry {
    fn from(path: std::path::PathBuf) -> Self {
        if path.is_file() {
            Entry::File(path)
        } else if path.is_dir() {
            Entry::Dir(path)
        } else if path.is_symlink() {
            Entry::Symlink(path)
        } else {
            Entry::Unknown(path)
        }
    }
}
