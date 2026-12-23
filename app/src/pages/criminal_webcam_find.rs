use crate::components::{
    section_header, AnimatedProgressBar, AttachSuspectState, GlassButton, GlassImageViewer,
    NearestNeighborVisualizer, ScanHudOverlay, StatusBadge, VectorReticleGraphic, WantedPoster,
};
use crate::database::CriminalDB;
use crate::entities::criminal;
use crate::motion::{ImageArrivalMotion, RevealMotion, SpringConfig};
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{column, container, image, row, space, text, Stack};
use iced::{Alignment, Background, Border, Element, Length, Task};
use iced_video_player::{Video, VideoPlayer};
use std::sync::Arc;
use url::Url;

pub struct WebcamFindPage {
    pub is_webcam_on: bool,
    pub last_captured_frame: Option<String>,
    pub identified_data: Option<criminal::Model>,
    pub matched_portraits: Vec<image::Handle>,
    pub wanted_photo_index: usize,
    pub is_identifying: bool,
    pub not_found: bool,
    pub identity_error: Option<String>,
    pub video_source: Option<Video>,
    pub image_motion: ImageArrivalMotion,
    pub result_reveal: RevealMotion,
    pub picker_reveal: RevealMotion,
    pub attach_state: AttachSuspectState,
}

impl WebcamFindPage {
    pub fn new() -> Self {
        Self {
            is_webcam_on: false,
            last_captured_frame: None,
            identified_data: None,
            matched_portraits: Vec::new(),
            wanted_photo_index: 0,
            is_identifying: false,
            not_found: false,
            identity_error: None,
            video_source: None,
            image_motion: ImageArrivalMotion::new(),
            result_reveal: RevealMotion::new(true, SpringConfig::BOUNCY),
            picker_reveal: RevealMotion::new(false, SpringConfig::HEAVY),
            attach_state: AttachSuspectState::default(),
        }
    }

    pub fn update(&mut self, message: Message, db: Option<Arc<CriminalDB>>) -> Task<Message> {
        match message {
            Message::ToggleWebcam(on) => {
                self.is_webcam_on = on;
                if on {
                    if !std::path::Path::new("/dev/video0").exists() {
                        self.is_webcam_on = false;
                        self.video_source = None;
                        self.not_found = true;
                        self.identity_error =
                            Some("No camera device detected at /dev/video0.".to_string());
                    } else {
                        self.not_found = false;
                        self.identity_error = None;
                        let camera_uri = Url::parse("v4l2:///dev/video0").unwrap();
                        self.video_source = Video::new(&camera_uri).ok();
                    }
                } else {
                    self.video_source = None;
                    self.is_identifying = false;
                }
            }

            Message::IdentityDataLoadedWithPhotos(model, photos) => {
                self.is_identifying = false;
                self.matched_portraits = photos
                    .into_iter()
                    .map(|ph| image::Handle::from_bytes(ph.photo))
                    .collect();
                self.wanted_photo_index = 0;
                self.identified_data = Some(model);
                self.not_found = false;
                self.identity_error = None;
                self.is_webcam_on = false;
                self.video_source = None;
                self.attach_state.reset();
                self.picker_reveal.set_open(false);
                self.image_motion.trigger(true);
                self.result_reveal.trigger_in();
            }

            Message::SelectWantedPhoto(idx) => {
                if idx < self.matched_portraits.len() {
                    self.wanted_photo_index = idx;
                }
            }

            Message::IdentityDataLoaded(model) => {
                self.is_identifying = false;
                self.identified_data = Some(model);
                self.not_found = false;
                self.identity_error = None;
                self.is_webcam_on = false;
                self.video_source = None;
                self.attach_state.reset();
                self.picker_reveal.set_open(false);
                self.image_motion.trigger(true);
                self.result_reveal.trigger_in();
            }

            Message::Identity(criminal_id) => {
                let id = match criminal_id.parse::<u32>() {
                    Ok(id) => id,
                    Err(error) => {
                        return Task::done(Message::IdentityError(format!(
                            "Invalid criminal ID from face engine: {error}"
                        )));
                    }
                };
                let Some(database) = db else {
                    return Task::done(Message::IdentityError(
                        "Database is not connected.".to_string(),
                    ));
                };

                return Task::perform(
                    async move { database.get_criminal_with_photos(id).await },
                    |result| match result {
                        Ok(Some((model, photos))) => {
                            Message::IdentityDataLoadedWithPhotos(model, photos)
                        }
                        Ok(None) => Message::IdentityError(
                            "No matching database record was found.".to_string(),
                        ),
                        Err(error) => {
                            Message::IdentityError(format!("Database lookup failed: {error}"))
                        }
                    },
                );
            }

            Message::TickWebcam => {
                if self.is_webcam_on && !self.is_identifying && self.identified_data.is_none() {
                    return Task::done(Message::CaptureWebcamFrame);
                }
            }

            Message::WebcamFrameCaptured(Ok(path)) => {
                self.last_captured_frame = Some(path.clone());
                self.is_identifying = true;
                self.not_found = false;
                self.identity_error = None;
                return Task::done(Message::IdentifyCriminalImage(path));
            }

            Message::WebcamFrameCaptured(Err(error)) => {
                self.is_identifying = false;
                self.is_webcam_on = false;
                self.video_source = None;
                self.not_found = true;
                self.identity_error = Some(error);
                self.result_reveal.trigger_in();
            }

            Message::IdentityError(error) => {
                self.is_identifying = false;
                self.not_found = true;
                self.identity_error = Some(error);
                self.result_reveal.trigger_in();
            }

            Message::ResetWebcamSearch => {
                self.identified_data = None;
                self.matched_portraits.clear();
                self.wanted_photo_index = 0;
                self.not_found = false;
                self.identity_error = None;
                self.attach_state.reset();
                self.picker_reveal.set_open(false);
                self.is_webcam_on = true;
                let camera_uri = Url::parse("v4l2:///dev/video0").unwrap();
                self.video_source = Video::new(&camera_uri).ok();
                self.result_reveal.trigger_in();
            }

            _ => {}
        }
        Task::none()
    }

    pub fn view<'a>(
        &'a self,
        suspects: &'a [criminal::Model],
        phase: f32,
        pulse: f32,
        sweep: f32,
    ) -> Element<'a, Message> {
        let p = theme::palette();
        let is_busy = self.is_identifying || self.attach_state.is_attaching;
        let scan_label = if self.attach_state.is_attaching {
            "Enrolling To Suspect"
        } else {
            "Scanning Captured Frame"
        };

        let left_content: Element<Message> = if self.identified_data.is_some() {
            if let Some(path) = &self.last_captured_frame {
                GlassImageViewer::new(vec![path.clone()], 0)
                    .animated(
                        self.image_motion.offset_px(),
                        self.image_motion.reveal_progress(),
                        phase,
                    )
                    .scanning(is_busy, scan_label, p.accent)
                    .view(Message::None, Message::None)
            } else {
                text("Match frame unavailable")
                    .font(fonts::SANS)
                    .color(p.text_muted)
                    .into()
            }
        } else if let Some(source) = &self.video_source {
            let player = VideoPlayer::new(source)
                .width(Length::Fill)
                .height(Length::Fill);

            let feed_stack = Stack::new().push(player).push(
                ScanHudOverlay {
                    phase,
                    active: self.is_identifying,
                    reveal_progress: 1.0,
                    accent: p.accent,
                }
                .view(),
            );

            container(
                column![
                    row![
                        StatusBadge::new("Live Feed", p.accent)
                            .pulsing(pulse)
                            .view(),
                        space().width(Length::Fill),
                        GlassButton::new("Stop Camera")
                            .danger()
                            .on_press(Message::ToggleWebcam(false)),
                    ]
                    .align_y(Alignment::Center),
                    space().height(spacing::MD),
                    feed_stack,
                ]
                .padding(spacing::MD),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::media_stage_style(p.accent))
            .into()
        } else {
            container(
                column![
                    VectorReticleGraphic {
                        accent: p.accent,
                        phase,
                    }
                    .view(),
                    space().height(spacing::MD),
                    StatusBadge::new("Camera Offline", p.text_secondary).view(),
                    space().height(spacing::SM),
                    text("Live V4L2 Surveillance")
                        .font(fonts::SERIF_SEMIBOLD)
                        .size(type_scale::TITLE_SM)
                        .color(p.text_primary),
                    text("Captures a frame every 2 seconds for real-time face matching.")
                        .font(fonts::SANS)
                        .size(type_scale::CALLOUT)
                        .color(p.text_secondary),
                    space().height(spacing::LG),
                    GlassButton::new("Power On Webcam")
                        .solid()
                        .on_press(Message::ToggleWebcam(true)),
                ]
                .spacing(4)
                .padding(spacing::XL)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_| {
                let pp = theme::palette();
                container::Style {
                    background: Some(Background::Color(pp.bg_surface)),
                    border: Border {
                        color: pp.border_strong,
                        width: 1.5,
                        radius: radius::MD.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
        };

        let left_side = container(left_content)
            .width(Length::FillPortion(50))
            .height(Length::Fill);

        let status_section: Element<'a, Message> = if self.is_identifying {
            column![
                StatusBadge::new("Identifying Frame", p.accent)
                    .pulsing(pulse)
                    .view(),
                space().height(spacing::MD),
                text("Running nearest-neighbor match...")
                    .font(fonts::SERIF_SEMIBOLD)
                    .size(type_scale::TITLE_SM)
                    .color(p.text_primary),
                space().height(spacing::SM),
                AnimatedProgressBar::new(sweep, p.accent)
                    .phase(phase)
                    .width(280.0)
                    .view(),
                space().height(spacing::MD),
                NearestNeighborVisualizer {
                    phase,
                    active: true,
                    accent: p.accent,
                    width: 0.0,
                    height: 52.0,
                }
                .view(),
            ]
            .into()
        } else if self.not_found {
            let mut col = column![
                StatusBadge::new("No Match", p.danger).view(),
                space().height(spacing::MD),
                text(
                    self.identity_error
                        .clone()
                        .unwrap_or_else(|| "No registered criminal matched this frame.".to_string())
                )
                .font(fonts::SANS)
                .size(type_scale::CALLOUT)
                .color(p.text_secondary),
                space().height(spacing::MD),
            ];
            if let Some(frame_path) = &self.last_captured_frame {
                col = col.push(self.attach_state.view(
                    frame_path,
                    None,
                    suspects,
                    phase,
                    self.picker_reveal.offset_px(20.0),
                ));
            }
            col.into()
        } else if let Some(data) = &self.identified_data {
            self.details_view(data, suspects, phase)
        } else if self.is_webcam_on {
            column![
                StatusBadge::new("Monitoring Feed", p.info)
                    .pulsing(pulse)
                    .view(),
                space().height(spacing::LG),
                text("Waiting for next 2-second capture interval...")
                    .font(fonts::SANS)
                    .size(type_scale::CALLOUT)
                    .color(p.text_secondary),
                space().height(spacing::MD),
                NearestNeighborVisualizer {
                    phase,
                    active: true,
                    accent: p.info,
                    width: 0.0,
                    height: 44.0,
                }
                .view(),
            ]
            .into()
        } else {
            column![
                StatusBadge::new("Standby", p.text_secondary).view(),
                space().height(spacing::LG),
                text("Power on the webcam on the left to start live monitoring.")
                    .font(fonts::SANS)
                    .size(type_scale::CALLOUT)
                    .color(p.text_secondary),
                space().height(spacing::MD),
                NearestNeighborVisualizer {
                    phase,
                    active: false,
                    accent: p.accent,
                    width: 0.0,
                    height: 44.0,
                }
                .view(),
            ]
            .into()
        };

        let footer_action: Element<'a, Message> =
            if self.identified_data.is_some() || self.not_found {
                row![
                    GlassButton::new("← Overview")
                        .ghost()
                        .on_press(Message::GoTo(Page::MainMenu)),
                    space().width(Length::Fill),
                    GlassButton::new("Rescan Feed")
                        .solid()
                        .on_press(Message::ResetWebcamSearch),
                ]
                .align_y(Alignment::Center)
                .into()
            } else {
                GlassButton::new("← Overview")
                    .ghost()
                    .on_press(Message::GoTo(Page::MainMenu))
                    .into()
            };

        let reveal_gap = self.result_reveal.offset_px(24.0);
        let animated_status: Element<'a, Message> = if reveal_gap > 0.5 {
            column![space().height(Length::Fixed(reveal_gap)), status_section].into()
        } else {
            status_section
        };

        let right_side = container(
            column![
                section_header(
                    "Live Webcam",
                    "Periodic V4L2 frame capture & real-time identification.",
                    phase,
                ),
                space().height(spacing::MD),
                animated_status,
                space().height(spacing::SM),
                footer_action,
            ]
            .padding(spacing::XL)
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::FillPortion(50))
        .height(Length::Fill)
        .style(theme::card_style);

        row![left_side, right_side]
            .spacing(spacing::XL)
            .padding([spacing::LG, spacing::XXL])
            .into()
    }

    fn details_view<'a>(
        &'a self,
        data: &'a criminal::Model,
        suspects: &'a [criminal::Model],
        phase: f32,
    ) -> Element<'a, Message> {
        let fallback = self.last_captured_frame.as_deref();
        let poster = WantedPoster::new(
            data,
            &self.matched_portraits,
            self.wanted_photo_index,
            fallback,
        )
        .view();

        let mut col = column![poster, space().height(spacing::SM)];
        if let Some(frame_path) = &self.last_captured_frame {
            col = col.push(self.attach_state.view(
                frame_path,
                Some(data.criminal_id),
                suspects,
                phase,
                self.picker_reveal.offset_px(18.0),
            ));
        }
        col.into()
    }
}
