use crate::components::{
    section_header, GlassButton, GlassImageViewer, GlassTextInput, NearestNeighborVisualizer,
    SearchableSelect, StatusBadge, VectorReticleGraphic,
};
use crate::database::{CriminalDB, NewCriminalData};
use crate::entities::detective;
use crate::motion::{ImageArrivalMotion, Spring, SpringConfig};
use crate::theme::{self, fonts, spacing, type_scale};
use crate::{DropdownField, Message, RegistryField};
use iced::widget::{column, container, row, scrollable, space, text, Id};
use iced::{Alignment, Background, Border, Element, Length, Task};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub const ALL_FIELDS: [RegistryField; 11] = [
    RegistryField::Name,
    RegistryField::Charge,
    RegistryField::FathersName,
    RegistryField::CrimesCount,
    RegistryField::Age,
    RegistryField::Race,
    RegistryField::HeightCm,
    RegistryField::WeightKg,
    RegistryField::Location,
    RegistryField::CaseNumber,
    RegistryField::Description,
];

fn sex_options() -> Vec<String> {
    vec!["Male", "Female", "Non-Binary", "Other", "Unknown"]
        .into_iter()
        .map(String::from)
        .collect()
}

fn eye_options() -> Vec<String> {
    vec![
        "Black",
        "Dark Brown",
        "Brown",
        "Hazel",
        "Amber",
        "Green",
        "Blue",
        "Grey",
        "Heterochromia",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn hair_options() -> Vec<String> {
    vec![
        "Black, short",
        "Black, long",
        "Black, curly",
        "Brown, short",
        "Brown, long",
        "Blonde, short",
        "Blonde, long",
        "Red / Auburn",
        "Grey / White",
        "Buzz Cut",
        "Bald / Shaved",
        "Braids / Locs",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn complexion_options() -> Vec<String> {
    vec![
        "Very Fair",
        "Fair",
        "Light",
        "Medium",
        "Olive",
        "Tan",
        "Brown",
        "Dark Brown",
        "Deep",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

pub struct RegistryPage {
    pub name: String,
    pub fathers_name: String,
    pub no_of_crimes: String,
    pub arrested_location: String,
    pub charge: String,
    pub sex: String,
    pub age: String,
    pub race: String,
    pub height_cm: String,
    pub weight_kg: String,
    pub eyes: String,
    pub hair: String,
    pub complexion: String,
    pub description: String,
    pub case_number: String,
    pub officer_assigned: String,

    pub sex_opts: Vec<String>,
    pub eye_opts: Vec<String>,
    pub hair_opts: Vec<String>,
    pub complexion_opts: Vec<String>,

    pub open_dropdown: Option<DropdownField>,
    pub dropdown_search: String,
    pub focused_field: Option<RegistryField>,
    pub label_springs: HashMap<RegistryField, Spring>,
    pub field_ids: HashMap<RegistryField, Id>,

    pub validation_error: Option<String>,
    pub invalid_fields: HashSet<RegistryField>,
    pub invalid_dropdowns: HashSet<DropdownField>,
    pub selected_images: Vec<String>,
    pub current_img_idx: usize,
    pub is_saving: bool,
    pub save_success: bool,
    pub save_error: Option<String>,
    pub image_motion: ImageArrivalMotion,
}

impl Default for RegistryPage {
    fn default() -> Self {
        let mut label_springs = HashMap::new();
        let mut field_ids = HashMap::new();
        for f in ALL_FIELDS {
            label_springs.insert(f, Spring::new(0.0, SpringConfig::SNAPPY));
            field_ids.insert(f, Id::unique());
        }
        Self {
            name: String::new(),
            fathers_name: String::new(),
            no_of_crimes: String::new(),
            arrested_location: String::new(),
            charge: String::new(),
            sex: String::new(),
            age: String::new(),
            race: String::new(),
            height_cm: String::new(),
            weight_kg: String::new(),
            eyes: String::new(),
            hair: String::new(),
            complexion: String::new(),
            description: String::new(),
            case_number: String::new(),
            officer_assigned: String::new(),
            sex_opts: sex_options(),
            eye_opts: eye_options(),
            hair_opts: hair_options(),
            complexion_opts: complexion_options(),
            open_dropdown: None,
            dropdown_search: String::new(),
            focused_field: None,
            label_springs,
            field_ids,
            validation_error: None,
            invalid_fields: HashSet::new(),
            invalid_dropdowns: HashSet::new(),
            selected_images: Vec::new(),
            current_img_idx: 0,
            is_saving: false,
            save_success: false,
            save_error: None,
            image_motion: ImageArrivalMotion::new(),
        }
    }
}

fn digits_only(input: String, max_len: usize) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(max_len)
        .collect()
}

fn opt_text(s: &str) -> Option<String> {
    let trimmed = s.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

impl RegistryPage {
    pub fn step_animations(&mut self, dt: f32) {
        self.image_motion.step(dt);
        for f in ALL_FIELDS {
            let filled = !self.field_value(f).is_empty();
            let focused = self.focused_field == Some(f);
            let target = if filled || focused { 1.0 } else { 0.0 };
            if let Some(spring) = self.label_springs.get_mut(&f) {
                spring.set_target(target);
                spring.step(dt);
            }
        }
    }

    pub fn field_value(&self, field: RegistryField) -> &str {
        match field {
            RegistryField::Name => &self.name,
            RegistryField::Charge => &self.charge,
            RegistryField::FathersName => &self.fathers_name,
            RegistryField::CrimesCount => &self.no_of_crimes,
            RegistryField::Age => &self.age,
            RegistryField::Race => &self.race,
            RegistryField::HeightCm => &self.height_cm,
            RegistryField::WeightKg => &self.weight_kg,
            RegistryField::Location => &self.arrested_location,
            RegistryField::CaseNumber => &self.case_number,
            RegistryField::Description => &self.description,
        }
    }

    fn float_for(&self, field: RegistryField) -> f32 {
        self.label_springs
            .get(&field)
            .map(|s| s.value)
            .unwrap_or(0.0)
    }

    fn validate_and_build(&mut self) -> Result<NewCriminalData, String> {
        self.invalid_fields.clear();
        self.invalid_dropdowns.clear();

        let name = self.name.trim();
        if name.is_empty() {
            self.invalid_fields.insert(RegistryField::Name);
        }
        let charge = self.charge.trim();
        if charge.is_empty() {
            self.invalid_fields.insert(RegistryField::Charge);
        }
        let crimes_res = if self.no_of_crimes.trim().is_empty() {
            self.invalid_fields.insert(RegistryField::CrimesCount);
            Err("Felonies * is required (enter a whole number).".to_string())
        } else {
            match self.no_of_crimes.trim().parse::<u32>() {
                Ok(v) if v <= 9999 => Ok(v),
                _ => {
                    self.invalid_fields.insert(RegistryField::CrimesCount);
                    Err("Felonies * must be between 0 and 9999.".to_string())
                }
            }
        };
        if self.sex.trim().is_empty() {
            self.invalid_dropdowns.insert(DropdownField::Sex);
        }
        if self.officer_assigned.trim().is_empty() {
            self.invalid_dropdowns.insert(DropdownField::Detective);
        }

        let age = if self.age.trim().is_empty() {
            None
        } else {
            match self.age.trim().parse::<u8>() {
                Ok(v) if v <= 130 => Some(v),
                _ => {
                    self.invalid_fields.insert(RegistryField::Age);
                    return Err("Age must be between 0 and 130.".to_string());
                }
            }
        };

        let height_cm = if self.height_cm.trim().is_empty() {
            None
        } else {
            match self.height_cm.trim().parse::<u16>() {
                Ok(v) if (50..=275).contains(&v) => Some(v),
                _ => {
                    self.invalid_fields.insert(RegistryField::HeightCm);
                    return Err("Height must be between 50 cm and 275 cm.".to_string());
                }
            }
        };

        let weight_kg = if self.weight_kg.trim().is_empty() {
            None
        } else {
            match self.weight_kg.trim().parse::<u16>() {
                Ok(v) if (20..=350).contains(&v) => Some(v),
                _ => {
                    self.invalid_fields.insert(RegistryField::WeightKg);
                    return Err("Weight must be between 20 kg and 350 kg.".to_string());
                }
            }
        };

        if !self.invalid_fields.is_empty() || !self.invalid_dropdowns.is_empty() {
            return Err("Please complete all mandatory (*) fields.".to_string());
        }

        let no_of_crimes = crimes_res?;

        Ok(NewCriminalData {
            name: name.to_string(),
            fathers_name: opt_text(&self.fathers_name),
            arrested_location: opt_text(&self.arrested_location),
            no_of_crimes,
            charge: Some(charge.to_string()),
            sex: Some(self.sex.trim().to_string()),
            age,
            race: opt_text(&self.race),
            height_cm,
            weight_kg,
            eyes: opt_text(&self.eyes),
            hair: opt_text(&self.hair),
            complexion: opt_text(&self.complexion),
            description: opt_text(&self.description),
            case_number: opt_text(&self.case_number),
            officer_assigned: Some(self.officer_assigned.trim().to_string()),
        })
    }

    pub fn update(&mut self, message: Message, db: Option<Arc<CriminalDB>>) -> Task<Message> {
        match message {
            Message::FieldFocusChanged(field, focused) => {
                // Do NOT close open_dropdown here: clicking a dropdown button fires
                // mouse-release before the previous text_input loses focus.
                if focused {
                    self.focused_field = Some(field);
                } else if self.focused_field == Some(field) {
                    self.focused_field = None;
                }
            }

            Message::DropdownToggled(field) => {
                if self.open_dropdown == Some(field) {
                    self.open_dropdown = None;
                } else {
                    self.open_dropdown = Some(field);
                    self.dropdown_search.clear();
                    self.focused_field = None;
                }
            }

            Message::DropdownSearchChanged(field, query) => {
                if self.open_dropdown == Some(field) {
                    self.dropdown_search = query;
                }
            }

            Message::DropdownSelected(field, value) => {
                match field {
                    DropdownField::Sex => self.sex = value,
                    DropdownField::Eyes => self.eyes = value,
                    DropdownField::Hair => self.hair = value,
                    DropdownField::Complexion => self.complexion = value,
                    DropdownField::Detective => self.officer_assigned = value,
                }
                self.invalid_dropdowns.remove(&field);
                self.open_dropdown = None;
                self.dropdown_search.clear();
                self.focused_field = None;
                self.validation_error = None;
            }

            Message::NameChanged(value) => {
                self.name = value;
                self.focused_field = Some(RegistryField::Name);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Name);
                self.validation_error = None;
            }
            Message::FathersNameChanged(value) => {
                self.fathers_name = value;
                self.focused_field = Some(RegistryField::FathersName);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::FathersName);
            }
            Message::CrimesCountChanged(value) => {
                self.no_of_crimes = digits_only(value, 4);
                self.focused_field = Some(RegistryField::CrimesCount);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::CrimesCount);
                self.validation_error = None;
            }
            Message::LocationChanged(value) => {
                self.arrested_location = value;
                self.focused_field = Some(RegistryField::Location);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Location);
            }
            Message::ChargeChanged(value) => {
                self.charge = value;
                self.focused_field = Some(RegistryField::Charge);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Charge);
                self.validation_error = None;
            }
            Message::AgeChanged(value) => {
                self.age = digits_only(value, 3);
                self.focused_field = Some(RegistryField::Age);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Age);
                self.validation_error = None;
            }
            Message::RaceChanged(value) => {
                self.race = value;
                self.focused_field = Some(RegistryField::Race);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Race);
            }
            Message::HeightChanged(value) => {
                self.height_cm = digits_only(value, 3);
                self.focused_field = Some(RegistryField::HeightCm);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::HeightCm);
                self.validation_error = None;
            }
            Message::WeightChanged(value) => {
                self.weight_kg = digits_only(value, 3);
                self.focused_field = Some(RegistryField::WeightKg);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::WeightKg);
                self.validation_error = None;
            }
            Message::DescriptionChanged(value) => {
                self.description = value;
                self.focused_field = Some(RegistryField::Description);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::Description);
            }
            Message::CaseNumberChanged(value) => {
                self.case_number = value;
                self.focused_field = Some(RegistryField::CaseNumber);
                self.open_dropdown = None;
                self.invalid_fields.remove(&RegistryField::CaseNumber);
            }

            Message::SubmitForm => {
                let data = match self.validate_and_build() {
                    Ok(d) => d,
                    Err(err) => {
                        self.validation_error = Some(err);
                        return Task::none();
                    }
                };

                let Some(db) = db else {
                    self.save_error = Some("Database is not connected yet.".to_string());
                    return Task::none();
                };

                self.is_saving = true;
                self.save_error = None;
                self.validation_error = None;
                self.save_success = false;
                let photo_paths = self.selected_images.clone();

                return Task::perform(
                    async move {
                        let criminal_id = db.add_criminal(data).await.map_err(|e| e.to_string())?;

                        for path in &photo_paths {
                            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
                            db.add_criminal_photo(criminal_id, bytes)
                                .await
                                .map_err(|e| e.to_string())?;
                        }

                        Ok((criminal_id, photo_paths))
                    },
                    |result| match result {
                        Ok((id, paths)) => Message::DatabaseSaved(id, paths),
                        Err(e) => Message::SaveResult(Err(e)),
                    },
                );
            }

            Message::SaveResult(Ok(_)) => {
                self.is_saving = false;
                self.save_success = true;
                self.save_error = None;
            }

            Message::SaveResult(Err(error)) => {
                self.is_saving = false;
                self.save_success = false;
                self.save_error = Some(error);
            }

            Message::ResetForm => {
                *self = RegistryPage::default();
            }

            Message::FilesSelected(paths) => {
                if !paths.is_empty() {
                    self.selected_images = paths
                        .into_iter()
                        .map(|p| p.to_string_lossy().to_string())
                        .collect();
                    self.current_img_idx = 0;
                    self.image_motion.trigger(true);
                }
            }

            Message::SelectPreviewImage(idx) => {
                if idx < self.selected_images.len() && idx != self.current_img_idx {
                    let forward = idx > self.current_img_idx;
                    self.current_img_idx = idx;
                    self.image_motion.trigger(forward);
                }
            }

            Message::NextImage => {
                if !self.selected_images.is_empty() {
                    self.current_img_idx = (self.current_img_idx + 1) % self.selected_images.len();
                    self.image_motion.trigger(true);
                }
            }

            Message::PrevImage => {
                if !self.selected_images.is_empty() {
                    self.current_img_idx = if self.current_img_idx == 0 {
                        self.selected_images.len() - 1
                    } else {
                        self.current_img_idx - 1
                    };
                    self.image_motion.trigger(false);
                }
            }

            _ => {}
        }
        Task::none()
    }

    pub fn view<'a>(
        &'a self,
        detective_options: &'a [String],
        _detectives: &'a [detective::Model],
        phase: f32,
    ) -> Element<'a, Message> {
        let p = theme::palette();

        let photo_stage: Element<Message> = if self.selected_images.is_empty() {
            container(
                column![
                    VectorReticleGraphic {
                        accent: p.accent,
                        phase,
                    }
                    .view(),
                    space().height(spacing::MD),
                    StatusBadge::new("No Photos Attached", p.text_secondary).view(),
                    space().height(spacing::SM),
                    text("Reference Mugshots")
                        .font(fonts::SERIF_SEMIBOLD)
                        .size(type_scale::TITLE_SM)
                        .color(p.text_primary),
                    text("Attach clear front-facing images for ArcFace enrollment.")
                        .font(fonts::SANS)
                        .size(type_scale::CALLOUT)
                        .color(p.text_secondary),
                    space().height(spacing::LG),
                    GlassButton::new("Attach Photos")
                        .soft()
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
                        radius: 12.0.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
        } else {
            column![
                GlassImageViewer::new(self.selected_images.clone(), self.current_img_idx)
                    .animated(
                        self.image_motion.offset_px(),
                        self.image_motion.reveal_progress(),
                        phase,
                    )
                    .scanning(self.is_saving, "Enrolling Embedding", p.accent)
                    .view(Message::NextImage, Message::PrevImage),
                space().height(spacing::MD),
                row![
                    text(format!("{} photo(s) queued", self.selected_images.len()))
                        .font(fonts::MONO_BOLD)
                        .size(type_scale::CAPTION)
                        .color(p.text_secondary),
                    space().width(Length::Fill),
                    GlassButton::new("Replace Photos")
                        .outline()
                        .on_press(Message::OpenFilePicker),
                ]
                .align_y(Alignment::Center),
            ]
            .height(Length::Fill)
            .into()
        };

        let left_col = container(photo_stage)
            .width(Length::FillPortion(42))
            .height(Length::Fill);

        let status_banner: Element<Message> = if let Some(err) = &self.save_error {
            container(
                text(err.clone())
                    .font(fonts::MONO_BOLD)
                    .size(22)
                    .color(p.danger),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(theme::banner_style(p.danger))
            .into()
        } else if let Some(err) = &self.validation_error {
            container(
                text(err.clone())
                    .font(fonts::MONO_BOLD)
                    .size(22)
                    .color(p.warning),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(theme::banner_style(p.warning))
            .into()
        } else if self.save_success {
            container(
                text("Record saved and embeddings enrolled.")
                    .font(fonts::MONO_BOLD)
                    .size(22)
                    .color(p.success),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(theme::banner_style(p.success))
            .into()
        } else if self.is_saving {
            container(
                column![
                    text("Storing record and extracting 512-d vector...")
                        .font(fonts::MONO_BOLD)
                        .size(20)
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
            .style(theme::elevated_card_style)
            .into()
        } else {
            space().height(0).into()
        };

        let primary_action = if self.is_saving {
            GlassButton::new("Saving & Enrolling...").soft()
        } else if self.save_success {
            GlassButton::new("Register Another")
                .solid()
                .on_press(Message::ResetForm)
        } else {
            GlassButton::new("Save to Database")
                .solid()
                .on_press(Message::SubmitForm)
        };

        let form_fields = scrollable(
            column![
                row![
                    self.floating_input(
                        RegistryField::Name,
                        "Full Name *",
                        &self.name,
                        Message::NameChanged,
                    ),
                    self.floating_input(
                        RegistryField::Charge,
                        "Primary Charge *",
                        &self.charge,
                        Message::ChargeChanged,
                    ),
                ]
                .spacing(spacing::MD),
                row![
                    self.floating_input(
                        RegistryField::FathersName,
                        "Father's Name",
                        &self.fathers_name,
                        Message::FathersNameChanged,
                    ),
                    self.floating_input(
                        RegistryField::CrimesCount,
                        "Felonies (0–9999) *",
                        &self.no_of_crimes,
                        Message::CrimesCountChanged,
                    ),
                ]
                .spacing(spacing::MD),
                row![
                    SearchableSelect {
                        field: DropdownField::Sex,
                        label: "Sex *",
                        selected: &self.sex,
                        options: &self.sex_opts,
                        is_open: self.open_dropdown == Some(DropdownField::Sex),
                        is_error: self.invalid_dropdowns.contains(&DropdownField::Sex),
                        search_query: &self.dropdown_search,
                    }
                    .trigger_view(),
                    self.floating_input(
                        RegistryField::Age,
                        "Age (0–130)",
                        &self.age,
                        Message::AgeChanged,
                    ),
                    self.floating_input(
                        RegistryField::Race,
                        "Race",
                        &self.race,
                        Message::RaceChanged,
                    ),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Start),
                row![
                    self.floating_input(
                        RegistryField::HeightCm,
                        "Height cm (50–275)",
                        &self.height_cm,
                        Message::HeightChanged,
                    ),
                    self.floating_input(
                        RegistryField::WeightKg,
                        "Weight kg (20–350)",
                        &self.weight_kg,
                        Message::WeightChanged,
                    ),
                    SearchableSelect {
                        field: DropdownField::Eyes,
                        label: "Eyes",
                        selected: &self.eyes,
                        options: &self.eye_opts,
                        is_open: self.open_dropdown == Some(DropdownField::Eyes),
                        is_error: self.invalid_dropdowns.contains(&DropdownField::Eyes),
                        search_query: &self.dropdown_search,
                    }
                    .trigger_view(),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Start),
                row![
                    SearchableSelect {
                        field: DropdownField::Hair,
                        label: "Hair",
                        selected: &self.hair,
                        options: &self.hair_opts,
                        is_open: self.open_dropdown == Some(DropdownField::Hair),
                        is_error: self.invalid_dropdowns.contains(&DropdownField::Hair),
                        search_query: &self.dropdown_search,
                    }
                    .trigger_view(),
                    SearchableSelect {
                        field: DropdownField::Complexion,
                        label: "Complexion",
                        selected: &self.complexion,
                        options: &self.complexion_opts,
                        is_open: self.open_dropdown == Some(DropdownField::Complexion),
                        is_error: self.invalid_dropdowns.contains(&DropdownField::Complexion),
                        search_query: &self.dropdown_search,
                    }
                    .trigger_view(),
                ]
                .spacing(spacing::MD)
                .align_y(Alignment::Start),
                row![
                    self.floating_input(
                        RegistryField::Location,
                        "Last Known Location",
                        &self.arrested_location,
                        Message::LocationChanged,
                    ),
                    self.floating_input(
                        RegistryField::CaseNumber,
                        "Case Number",
                        &self.case_number,
                        Message::CaseNumberChanged,
                    ),
                ]
                .spacing(spacing::MD),
                SearchableSelect {
                    field: DropdownField::Detective,
                    label: "Assigned Detective *",
                    selected: &self.officer_assigned,
                    options: detective_options,
                    is_open: self.open_dropdown == Some(DropdownField::Detective),
                    is_error: self.invalid_dropdowns.contains(&DropdownField::Detective),
                    search_query: &self.dropdown_search,
                }
                .trigger_view(),
                self.floating_input(
                    RegistryField::Description,
                    "Poster Description / Case Notes",
                    &self.description,
                    Message::DescriptionChanged,
                ),
            ]
            .spacing(spacing::MD)
            .padding([4, 6]),
        )
        .height(Length::Fill);

        let right_card_base = container(
            column![
                section_header(
                    "Criminal Registry",
                    "Fields marked with * are required. Tab / Shift+Tab moves focus.",
                    phase,
                ),
                space().height(spacing::MD),
                form_fields,
                space().height(spacing::SM),
                status_banner,
                space().height(spacing::SM),
                row![
                    GlassButton::new("Reset")
                        .ghost()
                        .on_press(Message::ResetForm),
                    space().width(Length::Fill),
                    primary_action,
                ]
                .align_y(Alignment::Center),
            ]
            .padding(spacing::XL),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::card_style);

        let right_stack: Element<'a, Message> = if let Some(open_field) = self.open_dropdown {
            let (label, selected, options): (&str, &str, &[String]) = match open_field {
                DropdownField::Sex => ("Sex *", &self.sex, &self.sex_opts),
                DropdownField::Eyes => ("Eyes", &self.eyes, &self.eye_opts),
                DropdownField::Hair => ("Hair", &self.hair, &self.hair_opts),
                DropdownField::Complexion => ("Complexion", &self.complexion, &self.complexion_opts),
                DropdownField::Detective => (
                    "Assigned Detective *",
                    &self.officer_assigned,
                    detective_options,
                ),
            };
            let overlay = SearchableSelect {
                field: open_field,
                label,
                selected,
                options,
                is_open: true,
                is_error: self.invalid_dropdowns.contains(&open_field),
                search_query: &self.dropdown_search,
            }
            .overlay_view();
            iced::widget::Stack::new()
                .push(right_card_base)
                .push(overlay)
                .into()
        } else {
            right_card_base.into()
        };

        let right_card = container(right_stack)
            .width(Length::FillPortion(58))
            .height(Length::Fill);

        row![left_col, right_card]
            .spacing(spacing::XL)
            .padding([spacing::LG, spacing::XXL])
            .into()
    }

    fn floating_input<'a>(
        &self,
        field: RegistryField,
        label: &'a str,
        value: &'a str,
        on_change: fn(String) -> Message,
    ) -> Element<'a, Message> {
        let mut input = GlassTextInput::new(label, value)
            .float_progress(self.float_for(field))
            .is_error(self.invalid_fields.contains(&field))
            .on_input(on_change);
        if let Some(id) = self.field_ids.get(&field) {
            input = input.id(id.clone());
        }
        container(input).width(Length::Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_constraints_reject_out_of_range_values() {
        let mut page = RegistryPage::default();
        page.name = "Test Suspect".to_string();
        page.charge = "Robbery".to_string();
        page.sex = "Male".to_string();
        page.officer_assigned = "Det. Marcus Vance (BD-1041)".to_string();
        page.no_of_crimes = "4".to_string();

        page.age = "199".to_string();
        assert!(page.validate_and_build().is_err());

        page.age = "32".to_string();
        page.height_cm = "30".to_string();
        assert!(page.validate_and_build().is_err());

        page.height_cm = "182".to_string();
        page.weight_kg = "500".to_string();
        assert!(page.validate_and_build().is_err());

        page.weight_kg = "84".to_string();
        let data = page.validate_and_build().expect("valid data should pass");
        assert_eq!(data.age, Some(32));
        assert_eq!(data.height_cm, Some(182));
        assert_eq!(data.weight_kg, Some(84));
        assert_eq!(data.no_of_crimes, 4);
    }

    #[test]
    fn digits_only_filters_non_numeric_characters() {
        assert_eq!(digits_only("12ab34".to_string(), 4), "1234");
        assert_eq!(digits_only("123456".to_string(), 3), "123");
    }
}
