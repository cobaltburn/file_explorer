use crate::{
    actions::{file_action::FileAction, navigate::Nav},
    components::buttons::hovered,
};
use iced::{
    Length, Padding,
    alignment::Vertical,
    widget::{Row, button, combo_box, container, row, svg, text},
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
}

#[derive(Debug, Clone)]
pub enum UrlBar {
    Search {
        url: String,
        urls: combo_box::State<String>,
    },
    Select {
        url: String,
    },
}

impl UrlBar {
    pub fn url(&self) -> &String {
        match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { url } => url,
        }
    }

    pub fn mut_url(&mut self) -> &mut String {
        match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { url } => url,
        }
    }

    pub fn to_select(&mut self) {
        let url = match self {
            UrlBar::Search { url, .. } => url,
            UrlBar::Select { .. } => return,
        };
        let url = mem::take(url);
        mem::swap(self, &mut UrlBar::Select { url });
    }

    pub fn to_search(&mut self) {
        let url = self.mut_url();
        let url = mem::take(url);
        mem::swap(
            self,
            &mut UrlBar::Search {
                urls: combo_box::State::with_selection(Vec::new(), Some(&url)),
                url,
            },
        );
    }

    pub fn edit_url(&mut self, new_url: String) {
        match self {
            UrlBar::Select { url } => *url = new_url,
            UrlBar::Search { url, .. } => {
                *url = new_url;
            }
        }
    }
}
