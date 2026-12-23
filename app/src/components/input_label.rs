use crate::theme::{self, type_scale};
use iced::widget::text;
use iced::{Color, Element};

pub struct GlassInputLabel<'a> {
    label: &'a str,
    size: u32,
    color: Option<Color>,
}

impl<'a> GlassInputLabel<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            size: type_scale::CAPTION,
            color: None,
        }
    }

    pub fn size(mut self, size: u32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: impl Into<Color>) -> Self {
        self.color = Some(color.into());
        self
    }

    pub fn view<Message: 'static>(self) -> Element<'a, Message> {
        let col = self.color.unwrap_or_else(|| theme::palette().text_secondary);
        text(self.label).size(self.size).color(col).into()
    }
}

impl<'a, Message: 'static> From<GlassInputLabel<'a>> for Element<'a, Message> {
    fn from(input_label: GlassInputLabel<'a>) -> Self {
        input_label.view()
    }
}
