use crate::actions::file_action::FileAction;
use crate::actions::navigate::Nav;
use crate::components::buttons::hovered;
use crate::model::top_bar_model::{TopBar, UrlBar};
use crate::{components::buttons::svg_button, model::explorer::Explorer};
use iced::Element;
use iced::widget::{Button, button, combo_box, container, row, svg};
use iced::{Length, widget::Container};
use std::ops::Not;
use std::path::PathBuf;

pub fn top_bar(
    Explorer {
        file_models,
        active_tab,
        ..
    }: &Explorer,
) -> Element<'_, FileAction> {
    let file_model = file_models.get(*active_tab).expect("Invalid tab index");
    let back_press = (file_model.top_bar.back_history.is_empty().not()).then_some(Nav::Back.into());
    let forward_press =
        (file_model.top_bar.forward_history.is_empty().not()).then_some(Nav::Forward.into());
    let out_press = (file_model.current_dir != PathBuf::from("/")).then_some(Nav::Out.into());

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

    let part = match &file_model.top_bar.url_bar {
        UrlBar::Search { .. } => url_bar_input(&file_model.top_bar),
        UrlBar::Select { .. } => url_bar_buttons(&file_model.top_bar),
    };

    container(
        bar.push(part)
            .push(edit_button(&file_model.top_bar.url_bar)),
    )
    .height(25)
    .width(Length::Fill)
    .style(|theme| container::bordered_box(theme))
    .into()
}

pub fn url_bar_input(TopBar { url_bar, .. }: &TopBar) -> Container<'_, FileAction> {
    let UrlBar::Search { url, urls } = url_bar else {
        panic!();
    };
    container(
        combo_box(urls, url, Some(url), FileAction::Search)
            .on_input(|p| FileAction::UpdateUrl(p))
            .size(14.0),
    )
    .height(Length::Fill)
    .width(Length::Fill)
}

pub fn url_bar_buttons(model: &TopBar) -> Container<'_, FileAction> {
    container(model.url_bar_buttons())
        .height(Length::Fill)
        .width(Length::Fill)
}

pub fn edit_button(url_bar: &UrlBar) -> Button<'_, FileAction> {
    let (img_path, action) = match url_bar {
        UrlBar::Search { url, .. } => ("./icons/check-mark.svg", FileAction::Search(url.clone())),
        UrlBar::Select { .. } => ("./icons/edit-mark.svg", FileAction::SearchMode),
    };

    button(container(svg(img_path)).width(20))
        .on_press(action.into())
        .style(hovered)
}
