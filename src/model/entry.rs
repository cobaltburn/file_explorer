use crate::actions::file_action::FileAction;
use crate::actions::navigate::Nav;
use crate::actions::open_action::OpenAction;
use crate::components::buttons::hovered;
use freedesktop_icons::lookup;
use iced::alignment::Horizontal;
use iced::widget::{Column, button, column, container, svg, text};
use iced::{Element, Length};
use iced_aw::ContextMenu;
use mime_guess::MimeGuess;
use std::path::PathBuf;

pub const MIN_SIZE: f32 = 75.0;

#[derive(Debug, Clone, Hash)]
pub enum Entry {
    File { path: PathBuf, icon: PathBuf },
    Dir { path: PathBuf, icon: PathBuf },
    Symlink { path: PathBuf, icon: PathBuf },
}

impl Entry {
    fn path(&self) -> &PathBuf {
        match self {
            Entry::File { path, .. } => path,
            Entry::Dir { path, .. } => path,
            Entry::Symlink { path, .. } => path,
        }
    }

    fn get_content(&self) -> (&PathBuf, FileAction) {
        let (icon, message) = match self {
            Entry::Dir { path, icon } | Entry::Symlink { path, icon } => {
                (icon, Nav::Folder(path.clone()).into())
            }
            Entry::File { path, icon } => (icon, OpenAction::Open(path.clone()).into()),
        };

        (icon, message)
    }

    pub fn entry_container(&self, size: f32) -> Element<'static, FileAction> {
        let (icon, on_press) = self.get_content();

        let file_name = self.path().file_name().unwrap_or_default();
        let name = file_name.to_string_lossy().to_string();

        let underlay = button(thumbnail(icon, size, name))
            .height(Length::Shrink)
            .width(size)
            .style(hovered)
            .padding([0, 10])
            .on_press(on_press);

        let entry = self.clone();
        ContextMenu::new(underlay, move || entry.entry_underlay()).into()
    }

    fn entry_underlay(&self) -> Element<'static, FileAction> {
        let menu = match self.clone() {
            Entry::File { .. } => column![].spacing(5),
            Entry::Dir { path, .. } | Entry::Symlink { path, .. } => column![
                button(text!("open in new tab"))
                    .on_press(FileAction::NewTab(path))
                    .style(hovered)
            ]
            .spacing(5),
        };

        container(menu)
            .style(container::rounded_box)
            .padding(10)
            .into()
    }
}

fn thumbnail<T: 'static>(icon: &PathBuf, size: f32, name: String) -> Column<'static, T> {
    column![
        container(svg(icon).height(size).width(size)).center_x(Length::Fill),
        text(name).center().size(13)
    ]
    .align_x(Horizontal::Center)
}

const SIZE: u16 = 100;
impl From<(PathBuf, &str)> for Entry {
    fn from((path, theme): (PathBuf, &str)) -> Self {
        if path.is_dir() {
            let icon = lookup("folder")
                .force_svg()
                .with_theme(theme)
                .with_cache()
                .with_size(SIZE)
                .find()
                .unwrap_or_default();
            Entry::Dir { path, icon }
        } else if path.is_symlink() {
            let icon = lookup("folder")
                .force_svg()
                .with_theme(theme)
                .with_cache()
                .with_size(SIZE)
                .find()
                .unwrap_or_default();
            Entry::Symlink { path, icon }
        } else {
            let icon = get_icon(&path, theme);
            Entry::File { path, icon }
        }
    }
}

pub fn get_icon(path: &PathBuf, theme: &str) -> PathBuf {
    let mime = MimeGuess::from_path(&path).first_or_text_plain();
    let mime = mime.essence_str();
    let icon = mime.replace('/', "-");
    let builder = lookup(&icon)
        .with_theme(theme)
        .with_cache()
        .force_svg()
        .with_size(SIZE);

    if let Some(icon) = builder.find() {
        icon
    } else {
        let builder = lookup("text-plain")
            .with_theme(theme)
            .with_cache()
            .force_svg()
            .with_size(SIZE);
        builder.find().unwrap()
    }
}
