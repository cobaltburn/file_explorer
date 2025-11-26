use crate::{
    actions::{file_action::FileAction, navigate::Nav},
    components::buttons::hovered,
};
use iced::{
    Element, Length,
    alignment::Vertical,
    widget::{button, container, row, svg, text},
};
use std::{env, path::PathBuf};

pub const HOME: &str = "Home";
pub const DESKTOP: &str = "Desktop";
pub const DOCUMENTS: &str = "Documents";
pub const DOWNLOADS: &str = "Downloads";
pub const MUSIC: &str = "Music";
pub const PICTURES: &str = "Pictures";
pub const VIDEOS: &str = "Videos";
pub const TRASH: &str = "Trash";

#[derive(Debug, Clone)]
pub struct SideBarModel {
    pub places: Vec<Place>,
}

impl SideBarModel {
    pub fn new() -> Self {
        let home = env::home_dir().unwrap_or_default();
        let places = vec![
            Place::home(&home),
            Place::desktop(&home),
            Place::documents(&home),
            Place::downloads(&home),
            Place::music(&home),
            Place::pictures(&home),
            Place::videos(&home),
        ];
        SideBarModel { places }
    }
}

impl SideBarModel {
    pub fn place_buttons(&self) -> Vec<Element<'_, FileAction>> {
        self.places
            .iter()
            .map(|place| {
                button(
                    row![
                        container(svg(&place.icon)).width(25),
                        text(&place.name).center()
                    ]
                    .spacing(5)
                    .align_y(Vertical::Center),
                )
                .on_press(Nav::Folder(place.path.clone()).into())
                .style(hovered)
                .padding(0)
                .width(Length::Fill)
                .into()
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct Place {
    pub path: PathBuf,
    pub name: String,
    pub icon: PathBuf,
}

impl Place {
    pub fn new(path: PathBuf, name: String, icon: PathBuf) -> Self {
        Place { path, name, icon }
    }

    pub fn home(home: &PathBuf) -> Self {
        Place {
            path: home.clone(),
            name: HOME.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("user-home.svg"),
        }
    }

    pub fn desktop(home: &PathBuf) -> Self {
        Place {
            path: home.join(DESKTOP),
            name: DESKTOP.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("user-desktop.svg"),
        }
    }

    pub fn documents(home: &PathBuf) -> Self {
        Place {
            path: home.join(DOCUMENTS),
            name: DOCUMENTS.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("folder-documents.svg"),
        }
    }

    pub fn downloads(home: &PathBuf) -> Self {
        Place {
            path: home.join(DOWNLOADS),
            name: DOWNLOADS.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("folder-documents.svg"),
        }
    }

    pub fn music(home: &PathBuf) -> Self {
        Place {
            path: home.join(MUSIC),
            name: MUSIC.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("folder-music.svg"),
        }
    }

    pub fn pictures(home: &PathBuf) -> Self {
        Place {
            path: home.join(PICTURES),
            name: PICTURES.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("folder-pictures.svg"),
        }
    }

    pub fn videos(home: &PathBuf) -> Self {
        Place {
            path: home.join(VIDEOS),
            name: VIDEOS.to_string(),
            icon: home
                .join(".local/share/icons/Sweet-Purple/Places/48")
                .join("folder-videos.svg"),
        }
    }
}
