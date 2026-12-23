use crate::components::ScanHudOverlay;
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::Message;
use iced::widget::{column, container, row, space, text, Stack};
use iced::{Alignment, Background, Border, Element, Length};
use iced_video_player::{Video, VideoPlayer};
use std::path::Path;

pub struct VideoViewer<'a> {
    video: &'a Video,
    path: String,
    scanning: bool,
    phase: f32,
}

impl<'a> VideoViewer<'a> {
    pub fn new(video: &'a Video, path: String) -> Self {
        Self {
            video,
            path,
            scanning: false,
            phase: 0.0,
        }
    }

    pub fn scanning(mut self, active: bool, phase: f32) -> Self {
        self.scanning = active;
        self.phase = phase;
        self
    }

    pub fn view(&self) -> Element<'a, Message> {
        let p = theme::palette();
        let player = VideoPlayer::new(self.video)
            .width(Length::Fill)
            .height(Length::Fill);

        let filename = Path::new(&self.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(&self.path)
            .to_string();

        let source_bar = row![
            container(
                text(if self.scanning { "SCAN" } else { "VIDEO" })
                    .font(fonts::MONO_BOLD)
                    .size(type_scale::MICRO)
                    .color(p.text_on_accent),
            )
            .padding([4, 8])
            .style(move |_| {
                let pp = theme::palette();
                container::Style {
                    background: Some(Background::Color(pp.accent)),
                    border: Border {
                        radius: radius::SM.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }),
            text(filename)
                .font(fonts::MONO)
                .size(type_scale::CAPTION)
                .color(p.text_primary),
            space().width(Length::Fill),
            text("FFmpeg RGB24")
                .font(fonts::MONO)
                .size(type_scale::MICRO)
                .color(p.text_muted),
        ]
        .spacing(spacing::SM)
        .align_y(Alignment::Center);

        let video_stack = Stack::new().push(player).push(
            ScanHudOverlay {
                phase: self.phase,
                active: self.scanning,
                reveal_progress: 1.0,
                accent: p.accent,
            }
            .view(),
        );

        let border_color = if self.scanning {
            p.accent
        } else {
            p.border_strong
        };

        container(
            column![source_bar, video_stack]
                .spacing(spacing::MD)
                .padding(spacing::MD)
                .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::media_stage_style(border_color))
        .into()
    }
}
