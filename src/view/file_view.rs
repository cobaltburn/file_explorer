use crate::actions::explorer_action::ExplorerAction;
use crate::actions::file_action::FileAction;
use crate::model::file_model::FileModel;
use crate::{message::Message, model::explorer::Explorer};
use iced::alignment::Horizontal;
use iced::widget::{Column, Row, container, lazy, scrollable};
use iced::{Alignment, Element, Length};
use iced_aw::{TabBar, Wrap};

pub const SPACING: f32 = 10.0;

pub fn file_view(
    Explorer {
        file_models,
        active_tab,
        ..
    }: &Explorer,
) -> Element<'_, Message> {
    let tab_bar =
        (file_models.len() > 1).then_some(file_tab_bar(file_models, active_tab).map(Into::into));
    Column::new()
        .push_maybe(tab_bar)
        .push(file_window(file_models.get(*active_tab).unwrap()).map(Into::into))
        .into()
}

pub fn file_tab_bar(
    file_models: &Vec<FileModel>,
    active_tab: &usize,
) -> Element<'static, ExplorerAction> {
    let tab_labels = file_models
        .iter()
        .map(FileModel::tab_label)
        .enumerate()
        .collect();

    let tab_bar = TabBar::with_tab_labels(tab_labels, ExplorerAction::SelectTab)
        .on_close(ExplorerAction::CloseTab)
        .set_active_tab(active_tab)
        .tab_width(Length::Shrink)
        .height(Length::Shrink)
        .text_size(13.0)
        .padding(0);

    container(tab_bar).style(container::bordered_box).into()
}

pub fn file_window(file_model: &FileModel) -> Element<'_, FileAction> {
    container(lazy(
        (&file_model.entries, &file_model.icons),
        |(entries, icons)| {
            let image_size = file_model.image_size;
            let entries: Vec<_> = entries
                .iter()
                .map(|e| e.entry_container(icons, image_size))
                .collect();

            scrollable(
                Wrap::with_elements(entries)
                    .spacing(SPACING)
                    .padding(5)
                    .width_items(Length::Fill),
            )
            .anchor_top()
        },
    ))
    .align_x(Horizontal::Center)
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}
