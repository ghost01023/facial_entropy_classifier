use crate::theme::{button_style, fonts, type_scale, ButtonVariant};
use iced::widget::{button, text, Button};
use iced::{Alignment, Element, Length};

pub struct GlassButton<'a, Message> {
    label: &'a str,
    on_press: Option<Message>,
    variant: ButtonVariant,
    width: Length,
}

impl<'a, Message: Clone + 'a> GlassButton<'a, Message> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            on_press: None,
            variant: ButtonVariant::Soft,
            width: Length::Shrink,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn solid(mut self) -> Self {
        self.variant = ButtonVariant::Solid;
        self
    }

    pub fn soft(mut self) -> Self {
        self.variant = ButtonVariant::Soft;
        self
    }

    pub fn outline(mut self) -> Self {
        self.variant = ButtonVariant::Outline;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.variant = ButtonVariant::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.variant = ButtonVariant::Danger;
        self
    }

    pub fn width(mut self, width: Length) -> Self {
        self.width = width;
        self
    }

    pub fn on_press(mut self, msg: Message) -> Self {
        self.on_press = Some(msg);
        self
    }

    pub fn view(self) -> Button<'a, Message> {
        let btn = button(
            text(self.label.to_uppercase())
                .font(fonts::SANS_BOLD)
                .size(type_scale::CAPTION)
                .align_x(Alignment::Center),
        )
        .width(self.width)
        .padding([11, 20])
        .style(button_style(self.variant));

        if let Some(msg) = self.on_press {
            btn.on_press(msg)
        } else {
            btn
        }
    }
}

impl<'a, Message: Clone + 'a> From<GlassButton<'a, Message>> for Element<'a, Message> {
    fn from(button: GlassButton<'a, Message>) -> Self {
        button.view().into()
    }
}
