use crate::components::{VectorBrandMark, VectorRule};
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{button, canvas, column, container, row, space, text, Stack};
use iced::{mouse, Alignment, Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

const NAV_ITEMS: [(Page, &str); 6] = [
    (Page::MainMenu, "Overview"),
    (Page::Registry, "Registry"),
    (Page::ImageFind, "Image"),
    (Page::VideoFind, "Video"),
    (Page::WebcamFind, "Webcam"),
    (Page::SignIn, "System"),
];

pub fn page_index(page: Page) -> usize {
    NAV_ITEMS.iter().position(|(p, _)| *p == page).unwrap_or(0)
}

/// Prominent editorial navigation bar with IBM Plex Serif brand mark,
/// clean label-only tabs (no numeric/slash prefixes), gliding spring indicator,
/// live status chips, and on-the-fly Dark / Light mode switch.
pub struct NavDock {
    pub active_page: Page,
    pub pill_pos: f32,
    pub pill_velocity: f32,
    pub db_connected: bool,
    pub engine_ready: bool,
    pub engine_error: bool,
    pub pulse: f32,
    pub phase: f32,
}

impl NavDock {
    pub fn view(self) -> Element<'static, Message> {
        let p = theme::palette();
        let dark = theme::is_dark();

        let brand = row![
            VectorBrandMark { phase: self.phase }.view(),
            column![
                text("Criminal ID")
                    .font(fonts::SERIF_BOLD)
                    .size(23)
                    .color(p.text_primary),
                text("Biometric Recognition")
                    .font(fonts::SANS)
                    .size(type_scale::MICRO)
                    .color(p.text_muted),
            ]
            .spacing(0),
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center);

        let tab_count = NAV_ITEMS.len();
        let tab_buttons = row(NAV_ITEMS.into_iter().map(|(page, label)| {
            let is_active = self.active_page == page;
            let text_color = if is_active {
                p.text_on_ink
            } else {
                p.text_primary
            };

            button(
                container(
                    text(label)
                        .font(fonts::SANS_SEMIBOLD)
                        .size(type_scale::NAV)
                        .color(text_color),
                )
                .width(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(40.0))
            .padding([0, 12])
            .on_press(Message::GoTo(page))
            .style(move |_theme: &Theme, status: button::Status| {
                let pp = theme::palette();
                let hover_bg = match status {
                    button::Status::Hovered if !is_active => {
                        Some(Background::Color(pp.bg_elevated))
                    }
                    _ => None,
                };
                button::Style {
                    snap: true,
                    background: hover_bg,
                    border: Border {
                        radius: radius::SM.into(),
                        ..Default::default()
                    },
                    text_color,
                    ..Default::default()
                }
            })
            .into()
        }))
        .spacing(2.0)
        .align_y(Alignment::Center);

        let indicator_canvas = canvas(ActiveBlockCanvas {
            pos: self.pill_pos,
            velocity: self.pill_velocity,
            count: tab_count,
            phase: self.phase,
        })
        .width(Length::Fill)
        .height(Length::Fixed(40.0));

        let tabs_stack = container(Stack::new().push(indicator_canvas).push(tab_buttons))
            .width(Length::Fixed(600.0))
            .height(Length::Fixed(46.0))
            .padding(2)
            .style(|_| {
                let pp = theme::palette();
                container::Style {
                    background: Some(Background::Color(pp.bg_surface)),
                    border: Border {
                        color: pp.border_strong,
                        width: 1.5,
                        radius: radius::SM.into(),
                    },
                    ..Default::default()
                }
            });

        let db_dot = status_chip(
            if self.db_connected { "DB OK" } else { "DB ..." },
            if self.db_connected {
                p.success
            } else {
                p.warning
            },
            if self.db_connected {
                0.8 + 0.2 * self.pulse
            } else {
                0.35 + 0.65 * self.pulse
            },
        );

        let ai_dot = status_chip(
            if self.engine_error {
                "AI ERR"
            } else if self.engine_ready {
                "CUDA OK"
            } else {
                "AI ..."
            },
            if self.engine_error {
                p.danger
            } else if self.engine_ready {
                p.accent
            } else {
                p.bg_ink
            },
            if self.engine_ready {
                0.8 + 0.2 * self.pulse
            } else if self.engine_error {
                1.0
            } else {
                0.35 + 0.65 * self.pulse
            },
        );

        let theme_toggle = button(
            text(if dark { "Light Mode" } else { "Dark Mode" })
                .font(fonts::SANS_SEMIBOLD)
                .size(type_scale::CAPTION)
                .color(p.text_primary),
        )
        .padding([7, 12])
        .on_press(Message::ToggleThemeMode)
        .style(|_theme, status| {
            let pp = theme::palette();
            let bg = match status {
                button::Status::Hovered => pp.bg_hover,
                _ => pp.bg_surface,
            };
            button::Style {
                snap: true,
                background: Some(Background::Color(bg)),
                border: Border {
                    color: pp.border_strong,
                    width: 1.25,
                    radius: radius::SM.into(),
                },
                text_color: pp.text_primary,
                ..Default::default()
            }
        });

        let top_row = row![
            brand,
            space().width(Length::Fill),
            tabs_stack,
            space().width(Length::Fill),
            row![db_dot, ai_dot, theme_toggle]
                .spacing(spacing::SM)
                .align_y(Alignment::Center),
        ]
        .align_y(Alignment::Center)
        .padding([12, 24]);

        container(
            column![
                top_row,
                VectorRule::new(p.accent).animated(self.phase).view(),
            ]
            .spacing(0),
        )
        .width(Length::Fill)
        .padding([0, 18])
        .style(|_| {
            let pp = theme::palette();
            container::Style {
                background: Some(Background::Color(pp.glass_fill)),
                ..Default::default()
            }
        })
        .into()
    }
}

fn status_chip(label: &'static str, color: Color, alpha: f32) -> Element<'static, Message> {
    let p = theme::palette();
    container(
        row![
            container(space().width(7.0).height(7.0)).style(move |_| container::Style {
                background: Some(Background::Color(theme::with_alpha(color, alpha))),
                border: Border {
                    radius: radius::SM.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
            text(label)
                .font(fonts::MONO_BOLD)
                .size(type_scale::CAPTION)
                .color(p.text_primary),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([6, 10])
    .style(move |_| {
        let pp = theme::palette();
        container::Style {
            background: Some(Background::Color(pp.bg_surface)),
            border: Border {
                color: pp.border_strong,
                width: 1.25,
                radius: radius::SM.into(),
            },
            ..Default::default()
        }
    })
    .into()
}

struct ActiveBlockCanvas {
    pos: f32,
    velocity: f32,
    count: usize,
    phase: f32,
}

impl canvas::Program<Message> for ActiveBlockCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let p = theme::palette();
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        if self.count == 0 {
            return vec![frame.into_geometry()];
        }

        let gap = 2.0;
        let total_gaps = gap * (self.count.saturating_sub(1)) as f32;
        let tab_width = ((bounds.width - total_gaps) / self.count as f32).max(12.0);

        let stretch = (self.velocity.abs() * 3.4).min(tab_width * 0.30);
        let base_x = self.pos * (tab_width + gap);
        let x = (base_x - stretch * 0.5).max(0.0);
        let width = (tab_width + stretch).min(bounds.width - x);

        frame.fill(
            &canvas::Path::rectangle(Point::new(x, 0.0), Size::new(width, bounds.height)),
            p.bg_ink,
        );

        // Subtle crimson bottom bar pulse
        let pulse = ((self.phase * 2.0).sin() + 1.0) * 0.5;
        frame.fill(
            &canvas::Path::rectangle(
                Point::new(x, bounds.height - 3.5),
                Size::new(width, 3.5),
            ),
            theme::mix(p.accent, p.accent_bright, pulse * 0.45),
        );

        vec![frame.into_geometry()]
    }
}

/// Editorial Serif panel header without numeric/slash prefixes.
pub fn section_header<'a>(title: &'a str, subtitle: &'a str, phase: f32) -> Element<'a, Message> {
    let p = theme::palette();
    column![
        text(title)
            .font(fonts::SERIF_BOLD)
            .size(type_scale::TITLE_MD)
            .color(p.text_primary),
        text(subtitle)
            .font(fonts::SANS)
            .size(type_scale::CALLOUT)
            .color(p.text_secondary),
        space().height(4.0),
        VectorRule::new(p.accent).animated(phase).view(),
    ]
    .spacing(3)
    .into()
}
