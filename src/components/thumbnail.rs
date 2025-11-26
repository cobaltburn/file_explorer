use crate::message::Message;
use file_format::{FileFormat, Kind};
use iced::Element;
use iced::widget::{image, svg};
use std::path::PathBuf;

pub fn thumbnail(path: &PathBuf, svg_icon: PathBuf, size: f32) -> Element<'static, Message> {
    let Some(fmt) = FileFormat::from_file(path).ok() else {
        return svg(svg_icon).height(size).into();
    };
    match fmt.kind() {
        Kind::Image => match fmt {
            FileFormat::ScalableVectorGraphics => svg(&path).height(size).into(),
            _ => image(&path).height(size).into(),
        },
        _ => svg(svg_icon).height(size).into(),
    }
}
