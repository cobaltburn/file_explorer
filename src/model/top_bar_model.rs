use crate::{
    actions::{file_action::FileAction, navigate::Nav},
    components::buttons::hovered,
};
use iced::{
    Length, Padding,
    alignment::Vertical,
    widget::{Column, Row, button, container, row, svg, text},
};
use std::{
    collections::VecDeque,
    mem,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct TopBar {
    pub url_bar: UrlBar,
    pub search_urls: Vec<PathBuf>,
    pub back_history: VecDeque<PathBuf>,
    pub forward_history: VecDeque<PathBuf>,
}

impl TopBar {
    pub fn new(bar_path: String) -> TopBar {
        TopBar {
            url_bar: UrlBar::Select { url: bar_path },
            search_urls: Vec::new(),
            back_history: VecDeque::new(),
            forward_history: VecDeque::new(),
        }
    }
}

impl TopBar {
    pub fn url_bar_buttons(&self) -> Row<'_, FileAction> {
        let full_path = Path::new(self.url_bar.url());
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
                row![text(part.to_string_lossy()).size(14).center()]
                    .align_y(Vertical::Center)
                    .push_maybe(arrow)
                    .spacing(5),
            )
            .padding(Padding::new(5.0).right(2).left(3))
            .on_press(Nav::Folder(path.clone()).into())
            .style(hovered);

            path_row = path_row.push(part_button);
        }

        path_row
    }

    pub fn search_urls_options(&self) -> Column<'_, FileAction> {
        let mut paths = Vec::new();
        if self.url_bar.url().ends_with('/') {
            paths = self.search_urls.iter().collect();
        } else if let Some(path) = PathBuf::from(self.url_bar.url()).file_name() {
            let path = path.to_string_lossy().to_string();
            paths = self
                .search_urls
                .iter()
                .filter(|&dir| {
                    dir.file_name().is_some_and(|name| {
                        name.to_string_lossy().to_lowercase().starts_with(&path)
                    })
                })
                .collect();
        }

        paths
            .into_iter()
            .map(|path| {
                button(text(path.to_string_lossy()))
                    .on_press(FileAction::UpdateUrl(path.to_string_lossy().into_owned()).into())
                    .style(hovered)
                    .width(Length::Fill)
                    .into()
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub enum UrlBar {
    Search { url: String, active: bool },
    Select { url: String },
}

impl UrlBar {
    pub fn url(&self) -> &String {
        match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { url } => url,
        }
    }

    pub fn active(&self) -> &bool {
        match self {
            UrlBar::Search { active, .. } => active,
            UrlBar::Select { .. } => &false,
        }
    }

    pub fn to_select(&mut self) {
        let url = match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { url } => url,
        };
        let url = mem::take(url);
        mem::swap(self, &mut UrlBar::Select { url });
    }

    pub fn to_search(&mut self) {
        let url = match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { url } => url,
        };
        let url = mem::take(url);
        mem::swap(self, &mut UrlBar::Search { url, active: false });
    }

    pub fn dismiss(&mut self) {
        match self {
            UrlBar::Search { active, .. } => *active = false,
            UrlBar::Select { .. } => (),
        }
    }

    pub fn edit_url(&mut self, new_url: String) {
        match self {
            UrlBar::Select { url } => *url = new_url,
            UrlBar::Search { url, active } => {
                *url = new_url;
                *active = true;
            }
        }
    }
}
