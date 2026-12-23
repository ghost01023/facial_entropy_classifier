use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{DropdownField, Message};
use iced::widget::{button, column, container, row, scrollable, space, text, text_input, Stack};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};

/// Non-typable searchable dropdown picker.
/// `trigger_view()` renders only the trigger button inside the form (zero layout expansion),
/// while `overlay_view()` renders the floating dropdown panel above the form in a `Stack`.
pub struct SearchableSelect<'a> {
    pub field: DropdownField,
    pub label: &'a str,
    pub selected: &'a str,
    pub options: &'a [String],
    pub is_open: bool,
    pub is_error: bool,
    pub search_query: &'a str,
}

impl<'a> SearchableSelect<'a> {
    pub fn trigger_view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let has_value = !self.selected.is_empty();
        let floated = has_value || self.is_open;
        let t = if floated { 1.0f32 } else { 0.0f32 };
        let is_error = self.is_error;

        let border_color = if is_error {
            p.danger
        } else if has_value {
            p.success
        } else if self.is_open {
            p.accent
        } else {
            p.border_strong
        };

        let field = self.field;
        let display_value = if has_value { self.selected } else { "" };

        let trigger = button(
            row![
                text(display_value)
                    .font(fonts::SANS_MEDIUM)
                    .size(type_scale::BODY)
                    .color(p.text_primary)
                    .width(Length::Fill),
                text(if self.is_open { "▲" } else { "▼" })
                    .font(fonts::MONO_BOLD)
                    .size(11)
                    .color(if self.is_open {
                        p.accent
                    } else if has_value {
                        p.success
                    } else {
                        p.text_muted
                    }),
            ]
            .align_y(Alignment::Center)
            .padding([15, 16]),
        )
        .width(Length::Fill)
        .padding(0)
        .on_press(Message::DropdownToggled(field))
        .style(move |_theme, status| {
            let pp = theme::palette();
            let bc = if is_error {
                pp.danger
            } else if has_value {
                pp.success
            } else {
                match status {
                    button::Status::Hovered => pp.accent_bright,
                    _ => border_color,
                }
            };
            button::Style {
                snap: true,
                background: Some(Background::Color(pp.bg_surface)),
                border: Border {
                    color: bc,
                    width: 1.5,
                    radius: 14.0.into(),
                },
                text_color: pp.text_primary,
                ..Default::default()
            }
        });

        let label_top = (1.0 - t) * 23.0;
        let label_size = if floated { 11 } else { 15 };
        let label_color = if is_error {
            p.danger
        } else if has_value {
            p.success
        } else if floated {
            p.accent_bright
        } else {
            p.text_muted
        };

        let label_chip = container(
            text(self.label)
                .font(if floated {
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
                background: Some(Background::Color(if floated {
                    pp.bg_surface
                } else {
                    Color::TRANSPARENT
                })),
                ..Default::default()
            }
        });

        let stack = Stack::new()
            .push(column![space().height(Length::Fixed(8.0)), trigger])
            .push(column![
                space().height(Length::Fixed(label_top)),
                row![space().width(Length::Fixed(13.0)), label_chip],
            ]);

        container(stack).width(Length::Fill).into()
    }

    pub fn overlay_view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let field = self.field;
        let query = self.search_query.trim().to_lowercase();
        let filtered: Vec<&String> = self
            .options
            .iter()
            .filter(|opt| query.is_empty() || opt.to_lowercase().contains(&query))
            .collect();

        let search_input = text_input("Filter options...", self.search_query)
            .on_input(move |q| Message::DropdownSearchChanged(field, q))
            .padding([10, 12])
            .size(type_scale::CALLOUT)
            .font(fonts::SANS)
            .style(theme::input_style);

        let mut list = column![].spacing(4);
        if filtered.is_empty() {
            list = list.push(
                container(
                    text("No matches found")
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.text_muted),
                )
                .padding([8, 10]),
            );
        } else {
            for option in filtered {
                let opt_val = option.clone();
                let is_selected = opt_val == self.selected;
                let item = button(
                    row![
                        text(opt_val.clone())
                            .font(if is_selected {
                                fonts::SANS_BOLD
                            } else {
                                fonts::SANS
                            })
                            .size(type_scale::CALLOUT)
                            .color(if is_selected {
                                p.success
                            } else {
                                p.text_primary
                            })
                            .width(Length::Fill),
                        if is_selected {
                            text("✓")
                                .font(fonts::MONO_BOLD)
                                .size(12)
                                .color(p.success)
                        } else {
                            text("").size(12)
                        },
                    ]
                    .align_y(Alignment::Center)
                    .padding([8, 12]),
                )
                .width(Length::Fill)
                .padding(0)
                .on_press(Message::DropdownSelected(field, opt_val))
                .style(move |_theme, status| {
                    let pp = theme::palette();
                    let bg = match status {
                        button::Status::Hovered => pp.bg_hover,
                        button::Status::Pressed => pp.bg_elevated,
                        _ if is_selected => theme::with_alpha(pp.success, 0.14),
                        _ => pp.bg_surface,
                    };
                    button::Style {
                        snap: true,
                        background: Some(Background::Color(bg)),
                        border: Border {
                            color: if is_selected {
                                pp.success
                            } else {
                                pp.border_subtle
                            },
                            width: 1.0,
                            radius: radius::SM.into(),
                        },
                        text_color: pp.text_primary,
                        ..Default::default()
                    }
                });
                list = list.push(item);
            }
        }

        let header = row![
            text(self.label)
                .font(fonts::SANS_BOLD)
                .size(type_scale::BODY)
                .color(p.text_primary),
            space().width(Length::Fill),
            button(
                text("Close ✕")
                    .font(fonts::MONO_BOLD)
                    .size(type_scale::MICRO)
                    .color(p.text_secondary),
            )
            .padding([4, 8])
            .on_press(Message::DropdownToggled(field))
            .style(|_theme, status| {
                let pp = theme::palette();
                button::Style {
                    snap: true,
                    background: Some(Background::Color(match status {
                        button::Status::Hovered => pp.bg_hover,
                        _ => pp.bg_surface,
                    })),
                    border: Border {
                        color: pp.border_subtle,
                        width: 1.0,
                        radius: radius::SM.into(),
                    },
                    text_color: pp.text_secondary,
                    ..Default::default()
                }
            }),
        ]
        .align_y(Alignment::Center);

        let panel = container(
            column![
                header,
                search_input,
                scrollable(list).height(Length::Fixed(220.0)),
            ]
            .spacing(spacing::SM)
            .padding(spacing::MD),
        )
        .width(Length::Fill)
        .max_width(440.0)
        .style(|_| {
            let pp = theme::palette();
            container::Style {
                background: Some(Background::Color(pp.bg_elevated)),
                border: Border {
                    color: pp.accent,
                    width: 2.0,
                    radius: 14.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
                    offset: Vector::new(0.0, 10.0),
                    blur_radius: 26.0,
                },
                ..Default::default()
            }
        });

        // Floating overlay layer above the form — never expands or shifts the form layout
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(spacing::XL)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|_| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.35))),
                ..Default::default()
            })
            .into()
    }
}
