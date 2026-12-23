use crate::components::{HeroLiveOverlay, StatusBadge, VectorRule};
use crate::motion::PageTransition;
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{button, column, container, image, row, space, text, Stack};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length};

pub struct MainMenu;

impl MainMenu {
    pub fn view<'a>(
        hero_art_dark: &'a image::Handle,
        hero_art_light: &'a image::Handle,
        db_connected: bool,
        engine_ready: bool,
        engine_error: Option<&'a str>,
        pulse: f32,
        phase: f32,
        transition: &PageTransition,
    ) -> Element<'a, Message> {
        let p = theme::palette();
        let active_art = if theme::is_dark() {
            hero_art_dark
        } else {
            hero_art_light
        };

        // Both dark & light Vectorheart illustrations match their respective canvas hex seamlessly.
        let art_pane = container(
            image(active_art.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .content_fit(ContentFit::Contain),
        )
        .width(Length::FillPortion(44))
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .align_y(Alignment::End);

        let hero_badge = if engine_error.is_some() {
            StatusBadge::new("Engine Error", p.danger)
                .pulsing(pulse)
                .view()
        } else if db_connected && engine_ready {
            StatusBadge::new("Systems Online", p.success)
                .pulsing(pulse)
                .view()
        } else {
            StatusBadge::new("Initializing", p.accent)
                .pulsing(pulse)
                .view()
        };

        let header = column![
            row![hero_badge, space().width(Length::Fill)].align_y(Alignment::Center),
            space().height(spacing::SM),
            text("Criminal ID")
                .font(fonts::SERIF_BOLD)
                .size(type_scale::HERO)
                .color(p.text_primary),
            text("Biometric Detection & Recognition Workbench")
                .font(fonts::SANS_MEDIUM)
                .size(type_scale::BODY)
                .color(p.text_secondary),
            space().height(spacing::SM),
            VectorRule::new(p.accent).animated(phase).view(),
        ]
        .width(Length::Fill)
        .spacing(4);

        let menu_list = column![
            stagger_wrap(
                menu_row(
                    "Criminal Registry",
                    "MYSQL",
                    "Enroll suspect profiles, poster metadata, and mugshots.",
                    p.accent,
                    Page::Registry,
                ),
                transition.stagger_offset(0),
            ),
            stagger_wrap(
                menu_row(
                    "Image Search",
                    "SCRFD",
                    "Single-frame face detection and 512-d cosine matching.",
                    p.accent,
                    Page::ImageFind,
                ),
                transition.stagger_offset(1),
            ),
            stagger_wrap(
                menu_row(
                    "Video Analytics",
                    "FFMPEG",
                    "Decode footage streams for multi-frame consensus matches.",
                    p.info,
                    Page::VideoFind,
                ),
                transition.stagger_offset(2),
            ),
            stagger_wrap(
                menu_row(
                    "Live Webcam",
                    "V4L2",
                    "Monitor live camera feed with periodic match alerts.",
                    p.accent,
                    Page::WebcamFind,
                ),
                transition.stagger_offset(3),
            ),
        ]
        .width(Length::Fill)
        .spacing(spacing::MD);

        let colophon = row![
            container(
                text("ARCFACE-512")
                    .font(fonts::MONO_BOLD)
                    .size(type_scale::MICRO)
                    .color(p.text_on_ink),
            )
            .padding([5, 10])
            .style(theme::ink_block_style),
            text("InsightFace buffalo_l  •  CUDA  •  Rust & Iced")
                .font(fonts::SANS)
                .size(type_scale::CAPTION)
                .color(p.text_muted),
        ]
        .spacing(spacing::MD)
        .align_y(Alignment::Center);

        let menu_column = container(
            column![
                header,
                space().height(spacing::XL),
                menu_list,
                space().height(spacing::XL),
                colophon,
            ]
            .width(Length::Fill)
            .max_width(640.0),
        )
        .width(Length::FillPortion(56))
        .height(Length::Fill)
        .padding([spacing::LG, spacing::XXL])
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

        // Use align_x/align_y instead of center_x/center_y so width proportions are never overwritten.
        let foreground = container(
            container(
                row![art_pane, menu_column]
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .spacing(spacing::XL)
                    .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .max_width(1320.0)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

        Stack::new()
            .push(HeroLiveOverlay { phase }.view())
            .push(foreground)
            .into()
    }
}

fn stagger_wrap<'a>(content: Element<'a, Message>, offset_px: f32) -> Element<'a, Message> {
    if offset_px > 0.3 {
        row![
            space().width(Length::Fixed(offset_px)),
            container(content).width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    } else {
        content
    }
}

fn menu_row<'a>(
    title: &'a str,
    tag: &'a str,
    description: &'a str,
    accent: Color,
    target: Page,
) -> Element<'a, Message> {
    let p = theme::palette();

    let tag_badge = container(
        text(tag)
            .font(fonts::MONO_BOLD)
            .size(type_scale::MICRO)
            .color(p.text_primary),
    )
    .padding([4, 8])
    .style(|_| {
        let pp = theme::palette();
        container::Style {
            background: Some(Background::Color(pp.bg_elevated)),
            border: Border {
                color: pp.border_subtle,
                width: 1.0,
                radius: radius::SM.into(),
            },
            ..Default::default()
        }
    });

    let body = row![
        container(space().width(4.0).height(44.0)).style(move |_| container::Style {
            background: Some(Background::Color(accent)),
            ..Default::default()
        }),
        column![
            row![
                text(title)
                    .font(fonts::SERIF_BOLD)
                    .size(type_scale::TITLE_SM)
                    .color(p.text_primary),
                space().width(spacing::SM),
                tag_badge,
            ]
            .align_y(Alignment::Center),
            text(description)
                .font(fonts::SANS)
                .size(type_scale::BODY)
                .color(p.text_secondary),
        ]
        .spacing(4)
        .width(Length::Fill),
        text("→")
            .font(fonts::SANS_BOLD)
            .size(type_scale::TITLE_MD)
            .color(accent),
    ]
    .width(Length::Fill)
    .spacing(spacing::LG)
    .padding([spacing::LG, spacing::XL])
    .align_y(Alignment::Center);

    button(body)
        .width(Length::Fill)
        .padding(0)
        .on_press(Message::GoTo(target))
        .style(theme::index_row_button_style(accent))
        .into()
}
