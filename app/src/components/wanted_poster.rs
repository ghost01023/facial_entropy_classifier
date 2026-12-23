use crate::entities::criminal;
use crate::theme::{self, fonts, radius, type_scale};
use crate::Message;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{button, column, container, image, row, scrollable, space, text, Stack};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Shadow, Vector};

/// Colored WANTED poster with a center-aligned horizontally scrollable photo carousel.
/// The active center portrait is magnified and sharp; adjacent portraits are smaller and dimmed.
pub struct WantedPoster<'a> {
    data: &'a criminal::Model,
    portraits: &'a [image::Handle],
    active_index: usize,
    fallback_path: Option<&'a str>,
}

impl<'a> WantedPoster<'a> {
    pub fn new(
        data: &'a criminal::Model,
        portraits: &'a [image::Handle],
        active_index: usize,
        fallback_path: Option<&'a str>,
    ) -> Self {
        Self {
            data,
            portraits,
            active_index,
            fallback_path,
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        let p = theme::palette();
        let paper = p.poster_paper;
        let panel = p.poster_panel;
        let ink = p.poster_ink;
        let muted = p.poster_muted;
        let crimson = p.poster_crimson;

        // Top 3-column masthead
        let masthead = row![
            column![
                text("DETECTIVE BUREAU")
                    .font(fonts::MONO_BOLD)
                    .size(18)
                    .color(muted),
                text("BIOMETRIC UNIT")
                    .font(fonts::MONO)
                    .size(18)
                    .color(muted),
            ]
            .width(Length::FillPortion(25))
            .align_x(Alignment::Start),
            column![
                text("POLICE DEPARTMENT")
                    .font(fonts::SANS_BOLD)
                    .size(28)
                    .color(ink),
                text("IDENTIFICATION DIVISION")
                    .font(fonts::SANS_SEMIBOLD)
                    .size(20)
                    .color(muted),
            ]
            .width(Length::FillPortion(50))
            .align_x(Alignment::Center),
            column![
                text("ACTIVE RECORD")
                    .font(fonts::MONO_BOLD)
                    .size(18)
                    .color(crimson),
                text(format!("ID #{:04}", self.data.criminal_id))
                    .font(fonts::MONO_BOLD)
                    .size(18)
                    .color(ink),
            ]
            .width(Length::FillPortion(25))
            .align_x(Alignment::End),
        ]
        .align_y(Alignment::Center)
        .padding([8, 12]);

        let charge_text = self
            .data
            .charge
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("OFFENSE PENDING CLASSIFICATION")
            .to_uppercase();

        let banner = column![
            container(
                text("WANTED")
                    .font(fonts::SERIF_BOLD)
                    .size(52)
                    .color(crimson),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
            container(
                text(charge_text)
                    .font(fonts::SANS_BOLD)
                    .size(28)
                    .color(ink),
            )
            .width(Length::Fill)
            .align_x(Alignment::Center),
        ]
        .spacing(0)
        .padding([2, 8]);

        // Horizontal scrollable center-aligned portrait carousel
        let carousel_widget: Element<'a, Message> = if !self.portraits.is_empty() {
            let count = self.portraits.len();
            let active = self.active_index.min(count - 1);

            let mut strip = row![]
                .spacing(12)
                .padding([8, 12])
                .align_y(Alignment::Center);

            for (i, handle) in self.portraits.iter().enumerate() {
                let is_center = i == active;
                let (w, h) = if is_center {
                    (196.0, 204.0)
                } else {
                    (112.0, 128.0)
                };

                let img_view = container(
                    image(handle.clone())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .border_radius(6.0)
                        .opacity(if is_center { 1.0_f32 } else { 0.45_f32 })
                        .content_fit(ContentFit::Contain),
                )
                .width(Length::Fixed(w))
                .height(Length::Fixed(h))
                .padding(4)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center);

                // Side images get a soft unfocused dimming scrim overlay
                let card_content: Element<'a, Message> = if is_center {
                    img_view.into()
                } else {
                    Stack::new()
                        .push(img_view)
                        .push(
                            container(space().width(Length::Fill).height(Length::Fill))
                                .width(Length::Fixed(w))
                                .height(Length::Fixed(h))
                                .style(|_| container::Style {
                                    background: Some(Background::Color(Color::from_rgba(
                                        0.10, 0.10, 0.12, 0.28,
                                    ))),
                                    border: Border {
                                        radius: 6.0.into(),
                                        ..Default::default()
                                    },
                                    ..Default::default()
                                }),
                        )
                        .into()
                };

                let tile = button(card_content)
                    .padding(0)
                    .on_press(Message::SelectWantedPhoto(i))
                    .style(move |_theme, status| {
                        let bc = if is_center {
                            crimson
                        } else {
                            match status {
                                button::Status::Hovered => ink,
                                _ => theme::with_alpha(ink, 0.35),
                            }
                        };
                        button::Style {
                            snap: true,
                            background: Some(Background::Color(paper)),
                            border: Border {
                                color: bc,
                                width: if is_center { 2.5 } else { 1.0 },
                                radius: 8.0.into(),
                            },
                            text_color: ink,
                            shadow: if is_center {
                                Shadow {
                                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.28),
                                    offset: Vector::new(0.0, 4.0),
                                    blur_radius: 10.0,
                                }
                            } else {
                                Shadow::default()
                            },
                        }
                    });

                strip = strip.push(tile);
            }

            let scroller = scrollable(
                container(strip)
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
            )
            .direction(Direction::Horizontal(Scrollbar::new().width(4).scroller_width(4)))
            .width(Length::Fill);

            if count > 1 {
                let prev_idx = if active == 0 { count - 1 } else { active - 1 };
                let next_idx = (active + 1) % count;

                let nav_row = row![
                    carousel_nav_btn("‹", prev_idx, ink, paper, crimson),
                    container(scroller).width(Length::Fill),
                    carousel_nav_btn("›", next_idx, ink, paper, crimson),
                ]
                .spacing(6)
                .align_y(Alignment::Center);

                let counter = container(
                    text(format!("{} / {}", active + 1, count))
                        .font(fonts::MONO_BOLD)
                        .size(20)
                        .color(ink),
                )
                .width(Length::Fill)
                .align_x(Alignment::Center);

                column![nav_row, counter].spacing(4).into()
            } else {
                scroller.into()
            }
        } else if let Some(path) = self.fallback_path {
            container(
                image(path.to_string())
                    .width(Length::Fixed(196.0))
                    .height(Length::Fixed(204.0))
                    .border_radius(6.0)
                    .content_fit(ContentFit::Contain),
            )
            .width(Length::Fill)
            .padding(8)
            .align_x(Alignment::Center)
            .into()
        } else {
            container(
                text("NO PORTRAIT ON FILE")
                    .font(fonts::MONO_BOLD)
                    .size(type_scale::CAPTION * 2)
                    .color(muted),
            )
            .width(Length::Fill)
            .height(Length::Fixed(170.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
        };

        let portrait_frame = container(carousel_widget)
            .width(Length::Fill)
            .padding(4)
            .style(move |_| container::Style {
                background: Some(Background::Color(panel)),
                border: Border {
                    color: ink,
                    width: 1.5,
                    radius: 0.0.into(),
                },
                ..Default::default()
            });

        let name_strip = container(
            row![
                text(self.data.name.to_uppercase())
                    .font(fonts::SERIF_BOLD)
                    .size(40)
                    .color(Color::WHITE),
                space().width(Length::Fill),
                text(format!("{} FELONIES", self.data.no_of_crimes))
                    .font(fonts::MONO_BOLD)
                    .size(22)
                    .color(Color::from_rgb(1.0, 0.85, 0.85)),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([6, 12])
        .style(move |_| container::Style {
            background: Some(Background::Color(ink)),
            ..Default::default()
        });

        let desc_header = container(
            text("DESCRIPTION")
                .font(fonts::SANS_BOLD)
                .size(22)
                .color(ink),
        )
        .width(Length::Fill)
        .align_x(Alignment::Center)
        .padding([4, 0])
        .style(move |_| container::Style {
            background: Some(Background::Color(panel)),
            border: Border {
                color: ink,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

        let sex = opt_upper(self.data.sex.as_deref());
        let age = self
            .data
            .age
            .map(|a| a.to_string())
            .unwrap_or_else(|| "N/A".to_string());
        let race = opt_upper(self.data.race.as_deref());
        let height = self
            .data
            .height_cm
            .map(|h| format!("{h} CM"))
            .unwrap_or_else(|| "N/A".to_string());
        let weight = self
            .data
            .weight_kg
            .map(|w| format!("{w} KG"))
            .unwrap_or_else(|| "N/A".to_string());
        let hair = opt_upper(self.data.hair.as_deref());
        let eyes = opt_upper(self.data.eyes.as_deref());
        let complexion = opt_upper(self.data.complexion.as_deref());

        let grid = row![
            column![
                desc_item("SEX", sex, ink, muted),
                desc_item("AGE", age, ink, muted),
            ]
            .spacing(4)
            .width(Length::FillPortion(22)),
            column![
                desc_item("RACE", race, ink, muted),
                desc_item("HEIGHT", height, ink, muted),
            ]
            .spacing(4)
            .width(Length::FillPortion(26)),
            column![
                desc_item("WEIGHT", weight, ink, muted),
                desc_item("HAIR", hair, ink, muted),
            ]
            .spacing(4)
            .width(Length::FillPortion(26)),
            column![
                desc_item("EYES", eyes, ink, muted),
                desc_item("COMP", complexion, ink, muted),
            ]
            .spacing(4)
            .width(Length::FillPortion(26)),
        ]
        .spacing(8)
        .padding([8, 10]);

        let location_str = self
            .data
            .arrested_location
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unknown location");
        let father_str = self
            .data
            .fathers_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unknown");

        let narrative_text = self
            .data
            .description
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_uppercase())
            .unwrap_or_else(|| {
                format!(
                    "SUBJECT {} (SON/DAUGHTER OF {}) HAS {} RECORDED FELONY COUNT(S). LAST KNOWN LOCATION: {}. REPORT ANY SIGHTINGS IMMEDIATELY TO THE ASSIGNED UNIT.",
                    self.data.name.to_uppercase(),
                    father_str.to_uppercase(),
                    self.data.no_of_crimes,
                    location_str.to_uppercase(),
                )
            });

        let narrative = container(
            text(narrative_text)
                .font(fonts::SANS_MEDIUM)
                .size(22)
                .color(ink),
        )
        .width(Length::Fill)
        .padding([6, 10]);

        let case_num = self
            .data
            .case_number
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("CASE #{:04}", self.data.criminal_id));
        let officer = self
            .data
            .officer_assigned
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unassigned Detective");

        let footer = container(
            row![
                container(
                    text("PD")
                        .font(fonts::SERIF_BOLD)
                        .size(26)
                        .color(paper),
                )
                .padding([8, 12])
                .style(move |_| container::Style {
                    background: Some(Background::Color(crimson)),
                    border: Border {
                        color: ink,
                        width: 1.5,
                        radius: radius::PILL.into(),
                    },
                    ..Default::default()
                }),
                column![
                    text(format!("ASSIGNED: {}", officer.to_uppercase()))
                        .font(fonts::MONO_BOLD)
                        .size(18)
                        .color(ink),
                    text(format!(
                        "{}  •  LAST SEEN: {}",
                        case_num.to_uppercase(),
                        self.data
                            .last_seen
                            .map(|d| d.format("%Y-%m-%d").to_string())
                            .unwrap_or_else(|| self.data.date_of_arrest.format("%Y-%m-%d").to_string())
                    ))
                    .font(fonts::MONO)
                    .size(18)
                    .color(muted),
                ]
                .spacing(4),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 10])
        .style(move |_| container::Style {
            background: Some(Background::Color(panel)),
            border: Border {
                color: ink,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

        let poster_body = column![
            masthead,
            poster_rule(ink),
            banner,
            container(portrait_frame).padding([4, 10]),
            container(name_strip).padding([0, 10]),
            container(desc_header).padding([4, 10]),
            grid,
            poster_rule(theme::with_alpha(ink, 0.35)),
            narrative,
            footer,
        ]
        .spacing(2);

        scrollable(
            container(poster_body)
                .width(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(paper)),
                    border: Border {
                        color: ink,
                        width: 2.0,
                        radius: radius::SM.into(),
                    },
                    shadow: Shadow {
                        color: Color::from_rgba(0.0, 0.0, 0.0, 0.32),
                        offset: Vector::new(0.0, 6.0),
                        blur_radius: 16.0,
                    },
                    ..Default::default()
                }),
        )
        .height(Length::Fill)
        .into()
    }
}

fn carousel_nav_btn<'a>(
    glyph: &'static str,
    target_idx: usize,
    ink: Color,
    paper: Color,
    crimson: Color,
) -> Element<'a, Message> {
    button(
        container(text(glyph).font(fonts::SANS_BOLD).size(20).color(ink))
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(48.0))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
    )
    .padding(0)
    .on_press(Message::SelectWantedPhoto(target_idx))
    .style(move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => crimson,
            _ => paper,
        };
        let tc = match status {
            button::Status::Hovered => Color::WHITE,
            _ => ink,
        };
        button::Style {
            snap: true,
            background: Some(Background::Color(bg)),
            border: Border {
                color: ink,
                width: 1.0,
                radius: 4.0.into(),
            },
            text_color: tc,
            ..Default::default()
        }
    })
    .into()
}

fn opt_upper(val: Option<&str>) -> String {
    val.filter(|s| !s.trim().is_empty())
        .map(|s| s.to_uppercase())
        .unwrap_or_else(|| "N/A".to_string())
}

fn desc_item<'a>(
    label: &'static str,
    value: String,
    ink: Color,
    muted: Color,
) -> Element<'a, Message> {
    row![
        text(format!("{label}: "))
            .font(fonts::MONO_BOLD)
            .size(20)
            .color(muted),
        text(value).font(fonts::SANS_BOLD).size(22).color(ink),
    ]
    .align_y(Alignment::Center)
    .into()
}

fn poster_rule<'a>(color: Color) -> Element<'a, Message> {
    container(space().width(Length::Fill).height(1.5))
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..Default::default()
        })
        .into()
}
