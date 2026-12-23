use crate::components::{
    section_header, AnimatedProgressBar, AttachSuspectState, GlassButton, GlassImageViewer,
    NearestNeighborVisualizer, StatusBadge, VectorReticleGraphic, WantedPoster,
};
use crate::database::CriminalDB;
use crate::entities::criminal;
use crate::motion::{ImageArrivalMotion, RevealMotion, SpringConfig};
use crate::theme::{self, fonts, radius, spacing, type_scale};
use crate::{Message, Page};
use iced::widget::{column, container, image, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, Task};
use std::sync::Arc;

pub struct ImageFindPage {
    pub selected_image: Vec<String>,
    pub is_identifying: bool,
    pub show_details: bool,
    pub identified_data: Option<criminal::Model>,
    pub matched_portraits: Vec<image::Handle>,
    pub wanted_photo_index: usize,
    pub not_found: bool,
    pub identity_error: Option<String>,
    pub image_motion: ImageArrivalMotion,
    pub result_reveal: RevealMotion,
    pub picker_reveal: RevealMotion,
    pub attach_state: AttachSuspectState,
}

impl Default for ImageFindPage {
    fn default() -> Self {
        Self {
            selected_image: Vec::new(),
            is_identifying: false,
            show_details: false,
            identified_data: None,
            matched_portraits: Vec::new(),
            wanted_photo_index: 0,
            not_found: false,
            identity_error: None,
            image_motion: ImageArrivalMotion::new(),
            result_reveal: RevealMotion::new(true, SpringConfig::BOUNCY),
            picker_reveal: RevealMotion::new(false, SpringConfig::HEAVY),
            attach_state: AttachSuspectState::default(),
        }
    }
}

impl ImageFindPage {
    pub fn update(&mut self, message: Message, db: Option<Arc<CriminalDB>>) -> Task<Message> {
        match message {
            Message::FilesSelected(paths) => {
                let Some(first_path) = paths.first().map(|p| p.to_string_lossy().to_string()) else {
                    return Task::none();
                };

                self.selected_image = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect();

                self.show_details = false;
                self.identified_data = None;
                self.matched_portraits.clear();
                self.wanted_photo_index = 0;
                self.not_found = false;
                self.identity_error = None;
                self.is_identifying = true;
                self.attach_state.reset();
                self.picker_reveal.set_open(false);
                self.image_motion.trigger(true);
                self.result_reveal.trigger_in();

                return Task::done(Message::IdentifyCriminalImage(first_path));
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
                self.is_identifying = false;
                self.show_details = true;
                self.not_found = false;
                self.matched_portraits = photos
                    .into_iter()
                    .map(|ph| image::Handle::from_bytes(ph.photo))
                    .collect();
                self.wanted_photo_index = 0;
                self.identified_data = Some(model);
                self.identity_error = None;
                self.result_reveal.trigger_in();
            }

            Message::SelectWantedPhoto(idx) => {
                if idx < self.matched_portraits.len() {
                    self.wanted_photo_index = idx;
                }
            }

            Message::IdentityDataLoaded(model) => {
                self.is_identifying = false;
                self.show_details = true;
                self.not_found = false;
                self.identified_data = Some(model);
                self.identity_error = None;
                self.result_reveal.trigger_in();
            }

            Message::IdentityError(error) => {
                self.is_identifying = false;
                self.show_details = false;
                self.not_found = true;
                self.identity_error = Some(error);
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
            "Nearest-Neighbor Scan"
        };

        let left_content: Element<Message> = if self.selected_image.is_empty() {
            container(
                column![
                    VectorReticleGraphic {
                        accent: p.accent,
                        phase,
                    }
                    .view(),
                    space().height(spacing::MD),
                    StatusBadge::new("No Target Loaded", p.text_secondary).view(),
                    space().height(spacing::SM),
                    text("Upload Suspect Photograph")
                        .font(fonts::SERIF_SEMIBOLD)
                        .size(type_scale::TITLE_SM)
                        .color(p.text_primary),
                    text("JPG, PNG, or WEBP. Matches the largest detected face.")
                        .font(fonts::SANS)
                        .size(type_scale::CALLOUT)
                        .color(p.text_secondary),
                    space().height(spacing::LG),
                    GlassButton::new("Select Image")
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
        } else {
            column![
                GlassImageViewer::new(self.selected_image.clone(), 0)
                    .animated(
                        self.image_motion.offset_px(),
                        self.image_motion.reveal_progress(),
                        phase,
                    )
                    .scanning(is_busy, scan_label, p.accent)
                    .view(Message::NextImage, Message::PrevImage),
                space().height(spacing::MD),
                row![
                    text("Target Preview")
                        .font(fonts::SANS_MEDIUM)
                        .size(type_scale::CAPTION)
                        .color(p.text_secondary),
                    space().width(Length::Fill),
                    GlassButton::new("Change Image")
                        .outline()
                        .on_press(Message::OpenFilePicker),
                ]
                .align_y(Alignment::Center),
            ]
            .into()
        };

        let left_side = container(left_content)
            .width(Length::FillPortion(50))
            .height(Length::Fill);

        let right_inner: Element<'a, Message> = if self.is_identifying {
            self.loading_view(phase, pulse, sweep)
        } else if self.not_found {
            self.not_found_view(suspects, phase)
        } else if self.show_details {
            if let Some(data) = &self.identified_data {
                self.details_view(data, suspects, phase)
            } else {
                text("Data synchronization error").color(p.danger).into()
            }
        } else {
            self.awaiting_input_view(phase)
        };

        let reveal_gap = self.result_reveal.offset_px(24.0);
        let animated_inner: Element<'a, Message> = if reveal_gap > 0.5 {
            column![space().height(Length::Fixed(reveal_gap)), right_inner].into()
        } else {
            right_inner
        };

        let right_side = container(
            column![
                section_header(
                    "Image Search",
                    "Single-frame SCRFD detection & ArcFace 512-d match.",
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

    fn not_found_view<'a>(
        &'a self,
        suspects: &'a [criminal::Model],
        phase: f32,
    ) -> Element<'a, Message> {
        let p = theme::palette();
        let mut col = column![
            StatusBadge::new("No Match Found", p.danger).view(),
            space().height(spacing::MD),
            text("Unidentified Subject")
                .font(fonts::SERIF_SEMIBOLD)
                .size(type_scale::TITLE_MD)
                .color(p.text_primary),
            text(self.identity_error.clone().unwrap_or_else(|| {
                "The scanned face does not match any registered records.".to_string()
            }))
            .font(fonts::SANS)
            .size(type_scale::CALLOUT)
            .color(p.text_secondary),
            space().height(spacing::MD),
        ];

        if let Some(img_path) = self.selected_image.first() {
            col = col.push(self.attach_state.view(
                img_path,
                None,
                suspects,
                phase,
                self.picker_reveal.offset_px(20.0),
            ));
        }

        col.push(space().height(Length::Fill))
            .push(
                row![
                    GlassButton::new("New Suspect")
                        .outline()
                        .on_press(Message::GoTo(Page::Registry)),
                    space().width(Length::Fill),
                    GlassButton::new("Try Another")
                        .solid()
                        .on_press(Message::OpenFilePicker),
                ]
                .align_y(Alignment::Center),
            )
            .into()
    }

    fn details_view<'a>(
        &'a self,
        data: &'a criminal::Model,
        suspects: &'a [criminal::Model],
        phase: f32,
    ) -> Element<'a, Message> {
        let fallback = self.selected_image.first().map(|s| s.as_str());
        let poster = WantedPoster::new(
            data,
            &self.matched_portraits,
            self.wanted_photo_index,
            fallback,
        )
        .view();

        let mut col = column![poster, space().height(spacing::SM)];

        if let Some(img_path) = self.selected_image.first() {
            col = col.push(self.attach_state.view(
                img_path,
                Some(data.criminal_id),
                suspects,
                phase,
                self.picker_reveal.offset_px(18.0),
            ));
        }

        col.push(space().height(spacing::SM))
            .push(
                row![
                    GlassButton::new("← Overview")
                        .ghost()
                        .on_press(Message::GoTo(Page::MainMenu)),
                    space().width(Length::Fill),
                    GlassButton::new("New Search")
                        .solid()
                        .on_press(Message::OpenFilePicker),
                ]
                .align_y(Alignment::Center),
            )
            .into()
    }

    fn loading_view<'a>(&self, phase: f32, pulse: f32, sweep: f32) -> Element<'a, Message> {
        let p = theme::palette();
        column![
            StatusBadge::new("Scanning Face", p.accent)
                .pulsing(pulse)
                .view(),
            space().height(spacing::LG),
            text("Nearest-Neighbor Classification")
                .font(fonts::SERIF_SEMIBOLD)
                .size(type_scale::TITLE_SM)
                .color(p.text_primary),
            text("Extracting 512-d ArcFace embedding and comparing cosine distance...")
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
        ]
        .spacing(4)
        .into()
    }

    fn awaiting_input_view<'a>(&self, phase: f32) -> Element<'a, Message> {
        let p = theme::palette();
        column![
            StatusBadge::new("Standby", p.text_secondary).view(),
            space().height(spacing::LG),
            text("Select a photograph on the left to begin identification.")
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
