use crate::{message::Message, model::explorer::Explorer};
use iced::widget::{Row, container, lazy, scrollable};
use iced::{Length, widget::Container};

pub const SPACING: f32 = 10.0;

pub fn file_view(state: &Explorer) -> Container<'_, Message> {
    container(lazy(
        (&state.file_model.entries, &state.file_model.icons),
        |(entries, icons)| {
            let image_size = state.file_model.image_size;
            let entires: Row<Message> = entries
                .iter()
                .map(|e| e.entry_container(icons, image_size))
                .collect();

            scrollable(
                entires
                    .spacing(SPACING)
                    .padding(10)
                    .width(Length::Fill)
                    .wrap(),
            )
        },
    ))
    .height(Length::Fill)
    .width(Length::Fill)
}
