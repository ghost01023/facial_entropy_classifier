use crate::components::{
    section_header, AnimatedProgressBar, GlassButton, GlassImageViewer,
    NearestNeighborVisualizer, StatusBadge, VectorReticleGraphic, VideoViewer, WantedPoster,
};
use crate::database::CriminalDB;
use crate::entities::criminal;
use crate::motion::{ImageArrivalMotion, RevealMotion, SpringConfig};
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{column, container, image, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, Task};
use iced_video_player::Video;
use std::path::PathBuf;
use std::sync::Arc;
use url::Url;

pub struct VideoFindPage {
    pub selected_video: Option<String>,
    pub video: Option<Video>,
    pub is_scanning: bool,
    pub show_details: bool,
    pub identified_data: Option<criminal::Model>,
    pub matched_portraits: Vec<image::Handle>,
    pub wanted_photo_index: usize,
    pub not_found: bool,
    pub identity_error: Option<String>,
    pub suspect_photos: Vec<String>,
    pub current_photo_index: usize,
    pub image_motion: ImageArrivalMotion,
    pub result_reveal: RevealMotion,
}

impl Default for VideoFindPage {
    fn default() -> Self {
        Self {
            selected_video: None,
            video: None,
            is_scanning: false,
            show_details: false,
            suspect_photos: Vec::new(),
            current_photo_index: 0,
            identified_data: None,
            matched_portraits: Vec::new(),
            wanted_photo_index: 0,
            not_found: false,
            identity_error: None,
            image_motion: ImageArrivalMotion::new(),
            result_reveal: RevealMotion::new(true, SpringConfig::BOUNCY),
        }
    }
}

impl VideoFindPage {
    pub fn update(&mut self, message: Message, db: Option<Arc<CriminalDB>>) -> Task<Message> {
        match message {
            Message::FilesSelected(paths) => {
                if let Some(path) = paths.first() {
                    let path_str = path.to_string_lossy().to_string();
                    let path_buf = PathBuf::from(&path_str);
                    if let Ok(url) = Url::from_file_path(&path_buf) {
                        if let Ok(video) = Video::new(&url) {
                            self.selected_video = Some(path_str.clone());
                            self.video = Some(video);
                            self.is_scanning = true;
                            self.show_details = false;
                            self.identified_data = None;
                            self.matched_portraits.clear();
                            self.wanted_photo_index = 0;
                            self.not_found = false;
                            self.identity_error = None;
                            self.suspect_photos = Vec::new();
                            self.result_reveal.trigger_in();
                            return Task::done(Message::IdentifyCriminalVideo(path_str));
                        }
                    }
                }
            }

            Message::Identity(criminal_id_str) => {
                let id = match criminal_id_str.parse::<u32>() {
                    Ok(id) => id,
                    Err(error) => {
                        return Task::done(Message::IdentityError(format!(
                            "Invalid criminal ID from face engine: {error}"
                        )));
                    }
                };
                if let Some(database) = db {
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
                } else {
                    return Task::done(Message::IdentityError(
                        "Database is not connected.".to_string(),
                    ));
                }
            }

            Message::IdentityDataLoadedWithPhotos(model, photos) => {
                self.is_scanning = false;
                self.show_details = true;
                self.matched_portraits = photos
                    .iter()
                    .map(|ph| image::Handle::from_bytes(ph.photo.clone()))
                    .collect();
                self.wanted_photo_index = 0;
                self.identified_data = Some(model);
                self.not_found = false;
                self.identity_error = None;
                self.current_photo_index = 0;

                let temp_dir = std::path::Path::new("temp_identify");
                let _ = std::fs::create_dir_all(temp_dir);

                self.suspect_photos = photos
                    .into_iter()
                    .enumerate()
                    .filter_map(|(i, photo_model)| {
                        let file_name = format!("suspect_{}_{}.jpg", photo_model.criminal_id, i);
                        let file_path = temp_dir.join(file_name);

                        if std::fs::write(&file_path, photo_model.photo).is_ok() {
                            Some(file_path.to_string_lossy().to_string())
                        } else {
                            None
                        }
                    })
                    .collect();
                self.image_motion.trigger(true);
                self.result_reveal.trigger_in();
            }

            Message::IdentityError(error) => {
                self.is_scanning = false;
                self.show_details = false;
                self.not_found = true;
                self.identity_error = Some(error);
                self.result_reveal.trigger_in();
            }

            Message::SelectWantedPhoto(idx) => {
                if idx < self.matched_portraits.len() {
                    self.wanted_photo_index = idx;
                }
            }

            Message::SelectPreviewImage(idx) => {
                if idx < self.suspect_photos.len() && idx != self.current_photo_index {
                    let forward = idx > self.current_photo_index;
                    self.current_photo_index = idx;
                    self.image_motion.trigger(forward);
                }
            }

            Message::NextImage => {
                if !self.suspect_photos.is_empty() {
                    self.current_photo_index =
                        (self.current_photo_index + 1) % self.suspect_photos.len();
                    self.image_motion.trigger(true);
                }
            }

            Message::PrevImage => {
                if !self.suspect_photos.is_empty() {
                    self.current_photo_index = if self.current_photo_index == 0 {
                        self.suspect_photos.len() - 1
                    } else {
                        self.current_photo_index - 1
                    };
                    self.image_motion.trigger(false);
                }
            }

            _ => {}
        }
        Task::none()
    }

    pub fn view(&self, phase: f32, pulse: f32, sweep: f32) -> Element<'_, Message> {
        let p = theme::palette();
        let left_content: Element<Message> = if self.show_details && !self.suspect_photos.is_empty()
        {
            column![
                row![
                    StatusBadge::new("Archive Reference Photos", p.info).view(),
                    space().width(Length::Fill),
                ],
                space().height(spacing::SM),
                GlassImageViewer::new(self.suspect_photos.clone(), self.current_photo_index)
                    .animated(
                        self.image_motion.offset_px(),
                        self.image_motion.reveal_progress(),
                        phase,
                    )
                    .view(Message::NextImage, Message::PrevImage),
            ]
            .into()
        } else if let (Some(ref video), Some(ref path)) = (&self.video, &self.selected_video) {
            VideoViewer::new(video, path.clone())
                .scanning(self.is_scanning, phase)
                .view()
        } else {
            container(
                column![
                    VectorReticleGraphic {
                        accent: p.info,
                        phase,
                    }
                    .view(),
                    space().height(spacing::MD),
                    StatusBadge::new("No Video Source", p.text_secondary).view(),
                    space().height(spacing::SM),
                    text("Select Surveillance Footage")
                        .font(fonts::SERIF_SEMIBOLD)
                        .size(type_scale::TITLE_SM)
                        .color(p.text_primary),
                    text("MP4, MKV, WEBM, or AVI. Decoded via FFmpeg for consensus matching.")
                        .font(fonts::SANS)
                        .size(type_scale::CALLOUT)
                        .color(p.text_secondary),
                    space().height(spacing::LG),
                    GlassButton::new("Select Video File")
                        .solid()
                        .on_press(Message::OpenFilePicker),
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

        let right_inner: Element<Message> = if self.is_scanning {
            self.scanning_view(phase, pulse, sweep)
        } else if self.not_found {
            self.not_found_view()
        } else if self.show_details {
            if let Some(data) = &self.identified_data {
                self.details_view(data)
            } else {
                text("Data synchronization error").color(p.danger).into()
            }
        } else {
            self.awaiting_input_view(phase)
        };

        let reveal_gap = self.result_reveal.offset_px(24.0);
        let animated_inner: Element<'_, Message> = if reveal_gap > 0.5 {
            column![space().height(Length::Fixed(reveal_gap)), right_inner].into()
        } else {
            right_inner
        };

        let right_side = container(
            column![
                section_header(
                    "Video Analytics",
                    "Multi-frame FFmpeg decoding & consensus identification.",
                    phase,
                ),
                space().height(spacing::MD),
                animated_inner,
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

    fn details_view<'a>(&'a self, data: &'a criminal::Model) -> Element<'a, Message> {
        let poster = WantedPoster::new(
            data,
            &self.matched_portraits,
            self.wanted_photo_index,
            None,
        )
        .view();
        column![
            poster,
            space().height(spacing::SM),
            row![
                GlassButton::new("← Overview")
                    .ghost()
                    .on_press(Message::GoTo(Page::MainMenu)),
                space().width(Length::Fill),
                GlassButton::new("Scan New Video")
                    .solid()
                    .on_press(Message::OpenFilePicker),
            ]
            .align_y(Alignment::Center),
        ]
        .into()
    }

    fn scanning_view(&self, phase: f32, pulse: f32, sweep: f32) -> Element<'_, Message> {
        let p = theme::palette();
        column![
            StatusBadge::new("Scanning Video", p.accent)
                .pulsing(pulse)
                .view(),
            space().height(spacing::LG),
            text("Temporal Consensus Search")
                .font(fonts::SERIF_SEMIBOLD)
                .size(type_scale::TITLE_SM)
                .color(p.text_primary),
            text("Cross-referencing sampled frames against enrolled embeddings...")
                .font(fonts::SANS)
                .size(type_scale::CALLOUT)
                .color(p.text_secondary),
            space().height(spacing::MD),
            AnimatedProgressBar::new(sweep, p.accent)
                .phase(phase)
                .width(300.0)
                .view(),
            space().height(spacing::MD),
            NearestNeighborVisualizer {
                phase,
                active: true,
                accent: p.accent,
                width: 0.0,
                height: 60.0,
            }
            .view(),
            space().height(Length::Fill),
            GlassButton::new("Cancel Scan")
                .danger()
                .on_press(Message::GoTo(Page::MainMenu)),
        ]
        .spacing(4)
        .into()
    }

    fn not_found_view(&self) -> Element<'_, Message> {
        let p = theme::palette();
        column![
            StatusBadge::new("No Match Found", p.danger).view(),
            space().height(spacing::LG),
            text("No Registered Match")
                .font(fonts::SERIF_SEMIBOLD)
                .size(type_scale::TITLE_MD)
                .color(p.text_primary),
            space().height(spacing::SM),
            text(self.identity_error.clone().unwrap_or_else(|| {
                "The scanned video did not match a registered record.".to_string()
            }))
            .font(fonts::SANS)
            .size(type_scale::CALLOUT)
            .color(p.text_secondary),
            space().height(Length::Fill),
            GlassButton::new("Scan Another Video")
                .solid()
                .on_press(Message::OpenFilePicker),
        ]
        .into()
    }

    fn awaiting_input_view(&self, phase: f32) -> Element<'_, Message> {
        let p = theme::palette();
        column![
            StatusBadge::new("Standby", p.text_secondary).view(),
            space().height(spacing::LG),
            text("Select a video file on the left to start multi-frame analysis.")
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
            space().height(Length::Fill),
            GlassButton::new("← Overview")
                .ghost()
                .on_press(Message::GoTo(Page::MainMenu)),
        ]
        .into()
    }
}
