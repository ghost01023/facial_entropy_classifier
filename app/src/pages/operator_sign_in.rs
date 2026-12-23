use crate::components::{section_header, GlassButton, NearestNeighborVisualizer, StatusBadge};
use crate::motion::PageTransition;
use crate::theme::{self, fonts, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Element, Length};

pub struct OperatorSignInPage;

impl OperatorSignInPage {
    pub fn view<'a>(
        db_connected: bool,
        engine_ready: bool,
        engine_error: Option<&'a str>,
        suspect_count: usize,
        pulse: f32,
        phase: f32,
        transition: &PageTransition,
    ) -> Element<'a, Message> {
        let p = theme::palette();

        let db_badge = if db_connected {
            StatusBadge::new("Connected", p.success)
                .pulsing(pulse)
                .view()
        } else {
            StatusBadge::new("Connecting", p.warning)
                .pulsing(pulse)
                .view()
        };

        let engine_badge = if engine_error.is_some() {
            StatusBadge::new("Init Failed", p.danger)
                .pulsing(pulse)
                .view()
        } else if engine_ready {
            StatusBadge::new("CUDA Active", p.accent)
                .pulsing(pulse)
                .view()
        } else {
            StatusBadge::new("Loading Models", p.info)
                .pulsing(pulse)
                .view()
        };

        let db_card = stagger_wrap(
            container(
                column![
                    row![
                        text("MySQL / MariaDB Storage")
                            .font(fonts::SERIF_SEMIBOLD)
                            .size(type_scale::TITLE_SM)
                            .color(p.text_primary),
                        space().width(Length::Fill),
                        db_badge,
                    ]
                    .align_y(Alignment::Center),
                    space().height(spacing::SM),
                    text(format!(
                        "mysql://crim_user@localhost:3306/criminal_recognizer  •  {} suspect(s) cached",
                        suspect_count
                    ))
                    .font(fonts::MONO)
                    .size(type_scale::CAPTION)
                    .color(p.text_secondary),
                ]
                .padding(spacing::XL),
            )
            .width(Length::Fill)
            .style(theme::card_style)
            .into(),
            transition.stagger_offset(0),
        );

        let ai_detail = engine_error.unwrap_or(
            "InsightFace buffalo_l (det_10g.onnx SCRFD + w600k_r50.onnx ArcFace 512-d)",
        );

        let ai_card = stagger_wrap(
            container(
                column![
                    row![
                        text("ONNX Runtime Face Engine")
                            .font(fonts::SERIF_SEMIBOLD)
                            .size(type_scale::TITLE_SM)
                            .color(p.text_primary),
                        space().width(Length::Fill),
                        engine_badge,
                    ]
                    .align_y(Alignment::Center),
                    space().height(spacing::SM),
                    text(ai_detail)
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(if engine_error.is_some() {
                            p.danger
                        } else {
                            p.text_secondary
                        }),
                    space().height(spacing::SM),
                    NearestNeighborVisualizer {
                        phase,
                        active: engine_ready,
                        accent: p.accent,
                        width: 0.0,
                        height: 36.0,
                    }
                    .view(),
                ]
                .padding(spacing::XL),
            )
            .width(Length::Fill)
            .style(theme::card_style)
            .into(),
            transition.stagger_offset(1),
        );

        let theme_card = stagger_wrap(
            container(
                column![
                    row![
                        text("Appearance & Keyboard")
                            .font(fonts::SERIF_SEMIBOLD)
                            .size(type_scale::TITLE_SM)
                            .color(p.text_primary),
                        space().width(Length::Fill),
                        GlassButton::new(if theme::is_dark() {
                            "Switch to Light Mode"
                        } else {
                            "Switch to Dark Mode"
                        })
                        .outline()
                        .on_press(Message::ToggleThemeMode),
                    ]
                    .align_y(Alignment::Center),
                    space().height(spacing::SM),
                    text("IBM Plex Serif + IBM Plex Sans + IBM Plex Mono  •  Tab / Shift+Tab cycles focus")
                        .font(fonts::MONO)
                        .size(type_scale::CAPTION)
                        .color(p.text_secondary),
                ]
                .padding(spacing::XL),
            )
            .width(Length::Fill)
            .style(theme::card_style)
            .into(),
            transition.stagger_offset(2),
        );

        let content = container(
            column![
                section_header(
                    "System & Diagnostics",
                    "Live database, CUDA inference, and theme settings.",
                    phase,
                ),
                space().height(spacing::XL),
                db_card,
                space().height(spacing::LG),
                ai_card,
                space().height(spacing::LG),
                theme_card,
                space().height(Length::Fill),
                row![
                    GlassButton::new("← Overview")
                        .outline()
                        .on_press(Message::GoTo(Page::MainMenu)),
                    space().width(Length::Fill),
                    if engine_error.is_some() {
                        GlassButton::new("Retry Engine Init")
                            .solid()
                            .on_press(Message::InitializeFaceEngine)
                    } else {
                        GlassButton::new("Open Registry")
                            .soft()
                            .on_press(Message::GoTo(Page::Registry))
                    },
                ]
                .align_y(Alignment::Center),
            ]
            .width(Length::Fill)
            .max_width(880.0),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([spacing::LG, spacing::XXL])
        .center_x(Length::Fill);

        content.into()
    }
}

fn stagger_wrap<'a>(content: Element<'a, Message>, offset_px: f32) -> Element<'a, Message> {
    if offset_px > 0.3 {
        row![
            space().width(Length::Fixed(offset_px)),
            container(content).width(Length::Fill),
        ]
        .into()
    } else {
        content
    }
}
