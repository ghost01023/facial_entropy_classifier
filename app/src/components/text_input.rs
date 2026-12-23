use crate::theme::{self, fonts, type_scale};
use iced::widget::{column, container, row, space, text, text_input, Stack};
use iced::{Background, Border, Color, Element, Length};

/// Uiverse-style floating label input (`alexruix` pattern).
///
/// - Filled/valid: green border & green label.
/// - Error (incomplete mandatory submit): red border & red label.
/// - Focused: accent border.
pub struct GlassTextInput<'a, Message> {
    id: Option<iced::widget::Id>,
    label: &'a str,
    value: &'a str,
    float_progress: f32,
    is_error: bool,
    on_input: Option<Box<dyn Fn(String) -> Message + 'a>>,
}

impl<'a, Message> GlassTextInput<'a, Message>
where
    Message: Clone + 'a,
{
    pub fn new(label: &'a str, value: &'a str) -> Self {
        let initial_float = if value.is_empty() { 0.0 } else { 1.0 };
        Self {
            id: None,
            label,
            value,
            float_progress: initial_float,
            is_error: false,
            on_input: None,
        }
    }

    pub fn id(mut self, id: iced::widget::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn float_progress(mut self, progress: f32) -> Self {
        self.float_progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn is_error(mut self, is_error: bool) -> Self {
        self.is_error = is_error;
        self
    }

    pub fn on_input<F>(mut self, f: F) -> Self
    where
        F: Fn(String) -> Message + 'a,
    {
        self.on_input = Some(Box::new(f));
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let has_value = !self.value.is_empty();
        let is_error = self.is_error;
        let t = if has_value {
            self.float_progress.max(1.0)
        } else {
            self.float_progress
        };

        let resting_border = if is_error {
            p.danger
        } else if has_value {
            p.success
        } else if t > 0.4 {
            p.accent
        } else {
            p.border_strong
        };

        let mut input = text_input("", self.value)
            .padding([15, 16])
            .size(type_scale::BODY)
            .font(fonts::SANS)
            .style(move |_theme, status| {
                let pp = theme::palette();
                let border_color = if is_error {
                    pp.danger
                } else if has_value {
                    pp.success
                } else {
                    match status {
                        text_input::Status::Focused { .. } => pp.accent,
                        text_input::Status::Hovered { .. } => pp.text_secondary,
                        _ => resting_border,
                    }
                };
                text_input::Style {
                    background: Background::Color(pp.bg_surface),
                    border: Border {
                        color: border_color,
                        width: 1.5,
                        radius: 14.0.into(),
                    },
                    icon: pp.text_secondary,
                    placeholder: Color::TRANSPARENT,
                    value: pp.text_primary,
                    selection: theme::with_alpha(pp.accent, 0.28),
                }
            });

        if let Some(id) = self.id {
            input = input.id(id);
        }
        if let Some(on_input) = self.on_input {
            input = input.on_input(on_input);
        }

        let label_top = (1.0 - t) * 23.0;
        let label_size = (15.0 - t * 4.0).round() as u32;
        let active_label_color = if is_error {
            p.danger
        } else if has_value {
            p.success
        } else {
            p.accent_bright
        };
        let label_color = theme::mix(
            if is_error { p.danger } else { p.text_muted },
            active_label_color,
            t,
        );
        let notch_alpha = ((t - 0.35) / 0.65).clamp(0.0, 1.0);

        let label_chip = container(
            text(self.label)
                .font(if t > 0.5 {
                    fonts::SANS_SEMIBOLD
                } else {
                    fonts::SANS
                })
                .size(label_size)
                .color(label_color),
        )
        .padding([0, 5])
        .style(move |_| {
            let pp = theme::palette();
            container::Style {
                background: Some(Background::Color(theme::with_alpha(
                    pp.bg_surface,
                    notch_alpha,
                ))),
                ..Default::default()
            }
        });

        let label_layer = column![
            space().height(Length::Fixed(label_top)),
            row![space().width(Length::Fixed(13.0)), label_chip],
        ];

        let input_layer = column![space().height(Length::Fixed(8.0)), input];

        Stack::new().push(input_layer).push(label_layer).into()
    }
}

impl<'a, Message: Clone + 'a> From<GlassTextInput<'a, Message>> for Element<'a, Message> {
    fn from(input: GlassTextInput<'a, Message>) -> Self {
        input.view()
    }
}
