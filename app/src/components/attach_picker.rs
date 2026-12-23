use crate::components::{GlassButton, NearestNeighborVisualizer};
use crate::entities::criminal;
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::Message;
use iced::widget::{button, column, container, row, scrollable, space, text, text_input};
use iced::{Alignment, Background, Border, Element, Length};

#[derive(Debug, Clone, Default)]
pub struct AttachSuspectState {
    pub picker_open: bool,
    pub search_query: String,
    pub is_attaching: bool,
    pub attach_success: Option<u32>,
    pub attach_error: Option<String>,
}

impl AttachSuspectState {
    pub fn reset(&mut self) {
        self.picker_open = false;
        self.search_query.clear();
        self.is_attaching = false;
        self.attach_success = None;
        self.attach_error = None;
    }

    pub fn view<'a>(
        &'a self,
        image_path: &'a str,
        matched_id: Option<u32>,
        suspects: &'a [criminal::Model],
        phase: f32,
        reveal_offset: f32,
    ) -> Element<'a, Message> {
        let p = theme::palette();
        let mut col = column![].spacing(spacing::SM);

        if let Some(id) = self.attach_success {
            col = col.push(
                container(
                    text(format!("Image stored and enrolled to #{id:04}"))
                        .font(fonts::MONO_BOLD)
                        .size(type_scale::CAPTION)
                        .color(p.success),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(theme::banner_style(p.success)),
            );
        } else if let Some(err) = &self.attach_error {
            col = col.push(
                container(
                    text(err.clone())
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.danger),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(theme::banner_style(p.danger)),
            );
        } else if self.is_attaching {
            col = col.push(
                container(
                    column![
                        text("Enrolling image to suspect profile...")
                            .font(fonts::MONO_BOLD)
                            .size(type_scale::MICRO)
                            .color(p.accent),
                        NearestNeighborVisualizer {
                            phase,
                            active: true,
                            accent: p.accent,
                            width: 0.0,
                            height: 28.0,
                        }
                        .view(),
                    ]
                    .spacing(6),
                )
                .width(Length::Fill)
                .padding(spacing::SM)
                .style(theme::elevated_card_style),
            );
        }

        let mut actions = row![].spacing(spacing::SM).align_y(Alignment::Center);
        if let Some(id) = matched_id {
            actions = actions.push(
                GlassButton::new("Add Photo to Match")
                    .soft()
                    .on_press(Message::AttachPhotoToSuspect {
                        criminal_id: id,
                        image_path: image_path.to_string(),
                    }),
            );
        }
        actions = actions.push(
            GlassButton::new(if self.picker_open {
                "Close Suspect List"
            } else if matched_id.is_some() {
                "Add to Other Suspect"
            } else {
                "Add to Existing Suspect"
            })
            .outline()
            .on_press(Message::ToggleAttachPicker),
        );
        col = col.push(actions);

        if self.picker_open {
            let query = self.search_query.trim().to_lowercase();
            let filtered: Vec<&criminal::Model> = suspects
                .iter()
                .filter(|c| {
                    query.is_empty()
                        || c.name.to_lowercase().contains(&query)
                        || c.criminal_id.to_string().contains(&query)
                })
                .take(30)
                .collect();

            let search = text_input("Filter by ID or name...", &self.search_query)
                .on_input(Message::AttachSearchChanged)
                .padding([8, 10])
                .size(type_scale::CALLOUT)
                .style(theme::input_style);

            let mut list_col = column![].spacing(4);
            if suspects.is_empty() {
                list_col = list_col.push(
                    text("Loading suspects from database...")
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.text_muted),
                );
            } else if filtered.is_empty() {
                list_col = list_col.push(
                    text("No matching suspects found.")
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.text_muted),
                );
            } else {
                for suspect in filtered {
                    let cid = suspect.criminal_id;
                    let name = suspect.name.clone();
                    let path_owned = image_path.to_string();

                    let row_btn = button(
                        row![
                            text(format!("#{cid:04}"))
                                .font(fonts::MONO_BOLD)
                                .size(type_scale::CAPTION)
                                .color(p.accent)
                                .width(Length::Fixed(52.0)),
                            text(name)
                                .font(fonts::SANS_MEDIUM)
                                .size(type_scale::CALLOUT)
                                .color(p.text_primary)
                                .width(Length::Fill),
                            text("+ ADD")
                                .font(fonts::MONO_BOLD)
                                .size(type_scale::MICRO)
                                .color(p.text_primary),
                        ]
                        .spacing(spacing::SM)
                        .padding([6, 10])
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding(0)
                    .on_press(Message::AttachPhotoToSuspect {
                        criminal_id: cid,
                        image_path: path_owned,
                    })
                    .style(|_theme, status| {
                        let pp = theme::palette();
                        let bg = match status {
                            button::Status::Hovered => pp.bg_hover,
                            button::Status::Pressed => pp.bg_elevated,
                            _ => pp.bg_surface,
                        };
                        button::Style {
                            snap: true,
                            background: Some(Background::Color(bg)),
                            border: Border {
                                color: pp.border_subtle,
                                width: 1.0,
                                radius: radius::SM.into(),
                            },
                            text_color: pp.text_primary,
                            ..Default::default()
                        }
                    });
                    list_col = list_col.push(row_btn);
                }
            }

            let panel = container(
                column![
                    text("SELECT PRE-ADDED SUSPECT")
                        .font(fonts::MONO_BOLD)
                        .size(type_scale::MICRO)
                        .color(p.text_muted),
                    search,
                    scrollable(list_col).height(Length::Fixed(140.0)),
                ]
                .spacing(spacing::SM)
                .padding(spacing::MD),
            )
            .width(Length::Fill)
            .style(theme::elevated_card_style);

            let shifted_panel: Element<'a, Message> = if reveal_offset > 0.5 {
                column![space().height(Length::Fixed(reveal_offset.min(24.0))), panel].into()
            } else {
                panel.into()
            };
            col = col.push(shifted_panel);
        }

        col.into()
    }
}
