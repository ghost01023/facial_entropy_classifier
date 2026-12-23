use crate::components::ScanHudOverlay;
use crate::theme::{self, fonts, spacing, type_scale};
use crate::Message;
use iced::widget::{button, column, container, image, row, scrollable, space, text, Stack};
use iced::{Alignment, Background, Border, Color, Element, Length};

const THUMB_RADIUS: f32 = 10.0;
const THUMB_ROW_HEIGHT: f32 = 116.0;
const MAIN_RADIUS: f32 = 12.0;

pub struct GlassImageViewer {
    images: Vec<String>,
    current_index: usize,
    offset_px: f32,
    reveal_progress: f32,
    scanning: bool,
    scan_label: Option<String>,
    phase: f32,
    accent: Color,
    use_grid_select: bool,
}

impl GlassImageViewer {
    pub fn new(images: Vec<String>, current_index: usize) -> Self {
        let p = theme::palette();
        Self {
            images,
            current_index,
            offset_px: 0.0,
            reveal_progress: 1.0,
            scanning: false,
            scan_label: None,
            phase: 0.0,
            accent: p.accent,
            use_grid_select: true,
        }
    }

    pub fn animated(mut self, offset_px: f32, reveal_progress: f32, phase: f32) -> Self {
        self.offset_px = offset_px;
        self.reveal_progress = reveal_progress;
        self.phase = phase;
        self
    }

    pub fn scanning(mut self, active: bool, label: impl Into<String>, accent: Color) -> Self {
        self.scanning = active;
        if active {
            self.scan_label = Some(label.into());
        }
        self.accent = accent;
        self
    }

    pub fn view(self, _next_msg: Message, _prev_msg: Message) -> Element<'static, Message> {
        let p = theme::palette();
        let total = self.images.len();
        let has_multiple = total > 1;

        let raw_image: Element<Message> = if let Some(path) = self.images.get(self.current_index) {
            image(path.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .border_radius(MAIN_RADIUS)
                .content_fit(iced::ContentFit::Contain)
                .into()
        } else {
            container(
                text("No image data")
                    .font(fonts::SANS)
                    .size(type_scale::CALLOUT)
                    .color(p.text_muted),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
        };

        let offset = self.offset_px;
        let shifted_image: Element<Message> = if offset.abs() > 0.4 {
            if offset > 0.0 {
                row![
                    space().width(Length::Fixed(offset.min(72.0))),
                    container(raw_image).width(Length::Fill).height(Length::Fill),
                ]
                .into()
            } else {
                row![
                    container(raw_image).width(Length::Fill).height(Length::Fill),
                    space().width(Length::Fixed((-offset).min(72.0))),
                ]
                .into()
            }
        } else {
            raw_image
        };

        let hud = ScanHudOverlay {
            phase: self.phase,
            active: self.scanning,
            reveal_progress: self.reveal_progress,
            accent: self.accent,
        }
        .view();

        let mut media_stack = Stack::new()
            .push(
                container(shifted_image)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(spacing::MD)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::Center),
            )
            .push(hud);

        if let Some(label) = self.scan_label {
            let accent = self.accent;
            let pill = container(
                container(
                    text(label.to_uppercase())
                        .font(fonts::MONO_BOLD)
                        .size(type_scale::MICRO)
                        .color(p.text_on_accent),
                )
                .padding([5, 10])
                .style(move |_| container::Style {
                    background: Some(Background::Color(accent)),
                    border: Border {
                        radius: 6.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }),
            )
            .padding(spacing::MD);
            media_stack = media_stack.push(pill);
        }

        let border_color = if self.scanning {
            self.accent
        } else {
            p.border_strong
        };

        let main_stage = container(media_stack)
            .width(Length::Fill)
            .height(if has_multiple {
                Length::FillPortion(60)
            } else {
                Length::Fill
            })
            .style(move |_| {
                let pp = theme::palette();
                container::Style {
                    background: Some(Background::Color(pp.bg_surface)),
                    border: Border {
                        color: border_color,
                        width: 2.0,
                        radius: MAIN_RADIUS.into(),
                    },
                    ..Default::default()
                }
            });

        if !has_multiple || !self.use_grid_select {
            return main_stage.into();
        }

        // 3-column variable-row grid, left-aligned. Each tile has a constant row height
        // and uses ContentFit::Contain so images NEVER overflow or clip.
        let mut grid_rows = column![].spacing(spacing::SM);
        for (chunk_idx, chunk) in self.images.chunks(3).enumerate() {
            let mut r = row![].spacing(spacing::SM).align_y(Alignment::Start);
            for (local_idx, path) in chunk.iter().enumerate() {
                let abs_idx = chunk_idx * 3 + local_idx;
                let is_active = abs_idx == self.current_index;
                let path_owned = path.clone();

                let thumb_img = container(
                    image(path_owned)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .border_radius(THUMB_RADIUS - 3.0)
                        .content_fit(iced::ContentFit::Contain),
                )
                .width(Length::Fill)
                .height(Length::Fixed(THUMB_ROW_HEIGHT))
                .padding(6)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center);

                // Subtle dark scrim + index badge overlaid cleanly inside the square tile
                let scrim = container(
                    container(
                        text(format!("{}", abs_idx + 1))
                            .font(fonts::MONO_BOLD)
                            .size(10)
                            .color(Color::WHITE),
                    )
                    .padding([2, 6])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(if is_active {
                            theme::palette().accent
                        } else {
                            Color::from_rgba(0.0, 0.0, 0.0, 0.62)
                        })),
                        border: Border {
                            radius: 5.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                )
                .width(Length::Fill)
                .height(Length::Fixed(THUMB_ROW_HEIGHT))
                .padding(6)
                .align_x(Alignment::Start)
                .align_y(Alignment::End)
                .style(|_| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.14))),
                    border: Border {
                        radius: (THUMB_RADIUS - 2.0).into(),
                        ..Default::default()
                    },
                    ..Default::default()
                });

                let tile = button(Stack::new().push(thumb_img).push(scrim))
                    .width(Length::Fill)
                    .height(Length::Fixed(THUMB_ROW_HEIGHT))
                    .padding(0)
                    .on_press(Message::SelectPreviewImage(abs_idx))
                    .style(move |_theme, status| {
                        let pp = theme::palette();
                        let bc = if is_active {
                            pp.accent
                        } else {
                            match status {
                                button::Status::Hovered => pp.accent_bright,
                                _ => pp.border_strong,
                            }
                        };
                        button::Style {
                            snap: true,
                            background: Some(Background::Color(pp.bg_canvas)),
                            border: Border {
                                color: bc,
                                width: 2.0,
                                radius: THUMB_RADIUS.into(),
                            },
                            text_color: pp.text_primary,
                            ..Default::default()
                        }
                    });

                r = r.push(tile);
            }
            for _ in chunk.len()..3 {
                r = r.push(space().width(Length::Fill));
            }
            grid_rows = grid_rows.push(r);
        }

        let grid_panel = container(scrollable(grid_rows).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::FillPortion(40))
            .padding(spacing::SM)
            .style(|_| {
                let pp = theme::palette();
                container::Style {
                    background: Some(Background::Color(pp.bg_elevated)),
                    border: Border {
                        color: pp.border_subtle,
                        width: 1.5,
                        radius: MAIN_RADIUS.into(),
                    },
                    ..Default::default()
                }
            });

        column![main_stage, grid_panel]
            .spacing(spacing::MD)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
