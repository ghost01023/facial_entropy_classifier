use app::components::{page_index, NavDock, VectorBackdrop};
use app::database::CriminalDB;
use app::entities::{criminal, detective};
use app::face_engine::FaceEngine;
use app::motion::{MotionClock, PageTransition, Spring, SpringConfig};
use app::pages::ALL_FIELDS;
use app::pages::*;
use app::theme;
use app::webcam_task::capture_frame;
use app::{Message, Page};

use iced::keyboard::{self, key::Named, Key};
use iced::mouse;
use iced::widget::{column, container, image, operation, row, space, Stack};
use iced::{event, Element, Event, Length, Subscription, Task, Theme};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const HERO_ART_LIGHT_BYTES: &[u8] = include_bytes!("../assets/vectorheart_hero.jpg");
const HERO_ART_DARK_BYTES: &[u8] = include_bytes!("../assets/vectorheart_hero_dark.jpg");

pub struct GlassmorphismApp {
    current_page: Page,
    hero_art_dark: image::Handle,
    hero_art_light: image::Handle,
    registry_state: RegistryPage,
    image_find: ImageFindPage,
    video_find: VideoFindPage,
    webcam_find: WebcamFindPage,
    face_engine: Arc<Mutex<Option<FaceEngine>>>,
    face_engine_ready: bool,
    face_engine_error: Option<String>,
    db: Option<Arc<CriminalDB>>,
    suspects: Vec<criminal::Model>,
    detectives: Vec<detective::Model>,
    detective_options: Vec<String>,
    nav_pill: Spring,
    page_transition: PageTransition,
    motion_clock: MotionClock,
    is_dark: bool,
}

impl GlassmorphismApp {
    pub fn new() -> (Self, Task<Message>) {
        let db_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "mysql://crim_user:@localhost:3306/criminal_recognizer".to_string());
        theme::set_dark(true);
        let mut page_transition = PageTransition::new();
        page_transition.trigger(true);

        let app = Self {
            current_page: Page::MainMenu,
            hero_art_dark: image::Handle::from_bytes(HERO_ART_DARK_BYTES),
            hero_art_light: image::Handle::from_bytes(HERO_ART_LIGHT_BYTES),
            registry_state: RegistryPage::default(),
            image_find: ImageFindPage::default(),
            video_find: VideoFindPage::default(),
            webcam_find: WebcamFindPage::new(),
            face_engine: Arc::new(Mutex::new(None)),
            face_engine_ready: false,
            face_engine_error: None,
            db: None,
            suspects: Vec::new(),
            detectives: Vec::new(),
            detective_options: Vec::new(),
            nav_pill: Spring::new(page_index(Page::MainMenu) as f32, SpringConfig::SNAPPY),
            page_transition,
            motion_clock: MotionClock::new(),
            is_dark: true,
        };

        let init_task = Task::batch(vec![
            Task::perform(
                async move {
                    println!("connecting to db");
                    CriminalDB::new(&db_url)
                        .await
                        .map(Arc::new)
                        .map_err(|e| e.to_string())
                },
                Message::DbConnected,
            ),
            Task::done(Message::InitializeFaceEngine),
        ]);

        (app, init_task)
    }

    pub fn title(&self) -> String {
        "Criminal ID — Biometric Recognition Workbench".to_string()
    }

    fn load_suspects(&self) -> Task<Message> {
        let Some(db) = self.db.clone() else {
            return Task::none();
        };
        Task::perform(
            async move { db.list_criminals().await.map_err(|e| e.to_string()) },
            Message::SuspectListLoaded,
        )
    }

    fn load_detectives(&self) -> Task<Message> {
        let Some(db) = self.db.clone() else {
            return Task::none();
        };
        Task::perform(
            async move { db.list_detectives().await.map_err(|e| e.to_string()) },
            Message::DetectivesLoaded,
        )
    }

    fn sync_registry_focus(&self) -> Task<Message> {
        if self.current_page != Page::Registry {
            return Task::none();
        }
        let tasks: Vec<Task<Message>> = ALL_FIELDS
            .into_iter()
            .filter_map(|field| {
                self.registry_state.field_ids.get(&field).cloned().map(|id| {
                    operation::is_focused(id)
                        .map(move |focused| Message::FieldFocusChanged(field, focused))
                })
            })
            .collect();
        Task::batch(tasks)
    }

    fn identify_face(&self, page: Page, path: String, is_video: bool) -> Task<Message> {
        if let Some(error) = &self.face_engine_error {
            return Task::done(Message::FaceMatch(page, Err(error.clone())));
        }

        let engine_slot = self.face_engine.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || -> Result<Option<(u32, f32)>, String> {
                    let mut engine_slot = engine_slot
                        .lock()
                        .map_err(|_| "Face engine lock was poisoned".to_string())?;
                    let engine = engine_slot
                        .as_mut()
                        .ok_or_else(|| "Face engine is still initializing".to_string())?;

                    let path = Path::new(&path);
                    if is_video {
                        engine
                            .identify_video(path)
                            .map_err(|error| error.to_string())
                    } else {
                        engine
                            .identify_image(path)
                            .map_err(|error| error.to_string())
                    }
                })
                .await
                .map_err(|error| format!("Face inference task failed: {error}"))?
            },
            move |result| Message::FaceMatch(page, result),
        )
    }

    fn enroll_faces(&self, criminal_id: u32, paths: Vec<String>) -> Task<Message> {
        if paths.is_empty() {
            return Task::done(Message::FaceEnrollmentComplete(Ok(())));
        }
        if let Some(error) = &self.face_engine_error {
            return Task::done(Message::FaceEnrollmentComplete(Err(error.clone())));
        }

        let engine_slot = self.face_engine.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || -> Result<(), String> {
                    let mut engine_slot = engine_slot
                        .lock()
                        .map_err(|_| "Face engine lock was poisoned".to_string())?;
                    let engine = engine_slot
                        .as_mut()
                        .ok_or_else(|| "Face engine is still initializing".to_string())?;

                    for path in paths {
                        engine
                            .add_person(criminal_id, Path::new(&path))
                            .map_err(|error| error.to_string())?;
                    }
                    Ok(())
                })
                .await
                .map_err(|error| format!("Face enrollment task failed: {error}"))?
            },
            Message::FaceEnrollmentComplete,
        )
    }

    fn enroll_single_attached_face(&self, criminal_id: u32, image_path: String) -> Task<Message> {
        if let Some(error) = &self.face_engine_error {
            return Task::done(Message::AttachPhotoComplete(Err(error.clone())));
        }

        let engine_slot = self.face_engine.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || -> Result<u32, String> {
                    let mut engine_slot = engine_slot
                        .lock()
                        .map_err(|_| "Face engine lock was poisoned".to_string())?;
                    let engine = engine_slot
                        .as_mut()
                        .ok_or_else(|| "Face engine is still initializing".to_string())?;

                    engine
                        .add_person(criminal_id, Path::new(&image_path))
                        .map_err(|error| error.to_string())?;
                    Ok(criminal_id)
                })
                .await
                .map_err(|error| format!("Face enrollment task failed: {error}"))?
            },
            Message::AttachPhotoComplete,
        )
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleThemeMode => {
                self.is_dark = theme::toggle_mode();
                Task::none()
            }

            Message::FocusNext => {
                let focus_task = operation::focus_next();
                Task::batch([focus_task, Task::done(Message::CheckFocusedField)])
            }
            Message::FocusPrev => {
                let focus_task = operation::focus_previous();
                Task::batch([focus_task, Task::done(Message::CheckFocusedField)])
            }
            Message::CheckFocusedField => self.sync_registry_focus(),

            Message::AnimationTick(now) => {
                let dt = self.motion_clock.tick(now);
                self.nav_pill.step(dt);
                self.page_transition.step(dt);

                self.registry_state.step_animations(dt);
                self.image_find.image_motion.step(dt);
                self.image_find.result_reveal.step(dt);
                self.image_find.picker_reveal.step(dt);
                self.video_find.image_motion.step(dt);
                self.video_find.result_reveal.step(dt);
                self.webcam_find.image_motion.step(dt);
                self.webcam_find.result_reveal.step(dt);
                self.webcam_find.picker_reveal.step(dt);
                Task::none()
            }

            Message::InitializeFaceEngine => {
                self.face_engine_error = None;
                self.face_engine_ready = false;
                let engine_slot = self.face_engine.clone();
                Task::perform(
                    async {
                        match tokio::task::spawn_blocking(FaceEngine::new).await {
                            Ok(Ok(engine)) => Ok(engine),
                            Ok(Err(error)) => Err(error.to_string()),
                            Err(error) => Err(error.to_string()),
                        }
                    },
                    move |result| match result {
                        Ok(engine) => match engine_slot.lock() {
                            Ok(mut slot) => {
                                *slot = Some(engine);
                                Message::FaceEngineReady(Ok(()))
                            }
                            Err(_) => Message::FaceEngineReady(Err(
                                "Face engine initialization lock was poisoned".to_string(),
                            )),
                        },
                        Err(error) => Message::FaceEngineReady(Err(error)),
                    },
                )
            }

            Message::FaceEngineReady(Ok(())) => {
                self.face_engine_ready = true;
                self.face_engine_error = None;
                eprintln!("Rust face engine initialized");
                Task::none()
            }
            Message::FaceEngineReady(Err(error)) => {
                eprintln!("Rust face engine initialization failed: {error}");
                self.face_engine_ready = false;
                self.face_engine_error = Some(error);
                Task::none()
            }

            Message::IdentifyCriminalImage(path) => {
                self.identify_face(self.current_page, path, false)
            }

            Message::IdentifyCriminalVideo(path) => self.identify_face(Page::VideoFind, path, true),

            Message::FaceMatch(page, result) => {
                if self.current_page != page {
                    return Task::none();
                }

                let message = match result {
                    Ok(Some((criminal_id, _confidence))) => {
                        Message::Identity(criminal_id.to_string())
                    }
                    Ok(None) => Message::IdentityError("No matching face found.".to_string()),
                    Err(error) => Message::IdentityError(error),
                };
                self.update(message)
            }

            Message::DatabaseSaved(criminal_id, paths) => {
                Task::batch([self.enroll_faces(criminal_id, paths), self.load_suspects()])
            }

            Message::FaceEnrollmentComplete(result) => self
                .registry_state
                .update(Message::SaveResult(result.map(|_| 0)), None),

            Message::LoadSuspectList => self.load_suspects(),

            Message::SuspectListLoaded(Ok(list)) => {
                self.suspects = list;
                Task::none()
            }

            Message::SuspectListLoaded(Err(err)) => {
                eprintln!("Failed to load suspect list: {err}");
                Task::none()
            }

            Message::DetectivesLoaded(Ok(list)) => {
                self.detective_options = list
                    .iter()
                    .map(|d| format!("{} ({} · {})", d.name, d.badge_number, d.division))
                    .collect();
                self.detectives = list;
                Task::none()
            }

            Message::DetectivesLoaded(Err(err)) => {
                eprintln!("Failed to load detectives: {err}");
                Task::none()
            }

            Message::ToggleAttachPicker => {
                match self.current_page {
                    Page::ImageFind => {
                        self.image_find.attach_state.picker_open =
                            !self.image_find.attach_state.picker_open;
                        let open = self.image_find.attach_state.picker_open;
                        self.image_find.picker_reveal.set_open(open);
                        if open {
                            self.image_find.picker_reveal.trigger_in();
                            return self.load_suspects();
                        }
                    }
                    Page::WebcamFind => {
                        self.webcam_find.attach_state.picker_open =
                            !self.webcam_find.attach_state.picker_open;
                        let open = self.webcam_find.attach_state.picker_open;
                        self.webcam_find.picker_reveal.set_open(open);
                        if open {
                            self.webcam_find.picker_reveal.trigger_in();
                            return self.load_suspects();
                        }
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::AttachSearchChanged(query) => {
                match self.current_page {
                    Page::ImageFind => self.image_find.attach_state.search_query = query,
                    Page::WebcamFind => self.webcam_find.attach_state.search_query = query,
                    _ => {}
                }
                Task::none()
            }

            Message::AttachPhotoToSuspect {
                criminal_id,
                image_path,
            } => {
                let Some(db) = self.db.clone() else {
                    return Task::done(Message::AttachPhotoComplete(Err(
                        "Database is not connected.".to_string(),
                    )));
                };

                match self.current_page {
                    Page::ImageFind => {
                        self.image_find.attach_state.is_attaching = true;
                        self.image_find.attach_state.attach_error = None;
                        self.image_find.attach_state.attach_success = None;
                        self.image_find.attach_state.picker_open = false;
                        self.image_find.picker_reveal.set_open(false);
                    }
                    Page::WebcamFind => {
                        self.webcam_find.attach_state.is_attaching = true;
                        self.webcam_find.attach_state.attach_error = None;
                        self.webcam_find.attach_state.attach_success = None;
                        self.webcam_find.attach_state.picker_open = false;
                        self.webcam_find.picker_reveal.set_open(false);
                    }
                    _ => {}
                }

                Task::perform(
                    async move {
                        let bytes = std::fs::read(&image_path)
                            .map_err(|e| format!("Failed to read image file: {e}"))?;
                        db.add_criminal_photo(criminal_id, bytes)
                            .await
                            .map_err(|e| format!("Database photo save failed: {e}"))?;
                        Ok((criminal_id, image_path))
                    },
                    |res| match res {
                        Ok((criminal_id, image_path)) => Message::AttachPhotoDbSaved {
                            criminal_id,
                            image_path,
                        },
                        Err(err) => Message::AttachPhotoComplete(Err(err)),
                    },
                )
            }

            Message::AttachPhotoDbSaved {
                criminal_id,
                image_path,
            } => self.enroll_single_attached_face(criminal_id, image_path),

            Message::AttachPhotoComplete(result) => {
                match self.current_page {
                    Page::ImageFind => {
                        self.image_find.attach_state.is_attaching = false;
                        match result {
                            Ok(id) => {
                                self.image_find.attach_state.attach_success = Some(id);
                                self.image_find.attach_state.attach_error = None;
                            }
                            Err(err) => {
                                self.image_find.attach_state.attach_error = Some(err);
                            }
                        }
                    }
                    Page::WebcamFind => {
                        self.webcam_find.attach_state.is_attaching = false;
                        match result {
                            Ok(id) => {
                                self.webcam_find.attach_state.attach_success = Some(id);
                                self.webcam_find.attach_state.attach_error = None;
                            }
                            Err(err) => {
                                self.webcam_find.attach_state.attach_error = Some(err);
                            }
                        }
                    }
                    _ => {}
                }
                Task::none()
            }

            Message::OpenFilePicker => {
                let current_page = self.current_page;

                Task::perform(
                    async move {
                        match current_page {
                            Page::ImageFind => {
                                let file = rfd::AsyncFileDialog::new()
                                    .add_filter("Images", &["jpg", "png", "jpeg", "webp"])
                                    .pick_file()
                                    .await;

                                file.map(|handle| vec![handle.path().to_path_buf()])
                                    .unwrap_or_default()
                            }

                            Page::VideoFind => {
                                let file = rfd::AsyncFileDialog::new()
                                    .add_filter("Videos", &["mp4", "mkv", "webm", "avi"])
                                    .pick_file()
                                    .await;

                                file.map(|handle| vec![handle.path().to_path_buf()])
                                    .unwrap_or_default()
                            }
                            _ => {
                                let files = rfd::AsyncFileDialog::new()
                                    .add_filter("Images", &["jpg", "png", "jpeg"])
                                    .pick_files()
                                    .await;

                                files
                                    .map(|handles| {
                                        handles
                                            .into_iter()
                                            .map(|h| h.path().to_path_buf())
                                            .collect()
                                    })
                                    .unwrap_or_default()
                            }
                        }
                    },
                    Message::FilesSelected,
                )
            }

            Message::GoTo(page) => {
                if self.current_page == page {
                    self.page_transition.trigger(true);
                    return Task::none();
                }

                let old_idx = page_index(self.current_page);
                let new_idx = page_index(page);
                let was_webcam = self.current_page == Page::WebcamFind;

                self.current_page = page;
                self.nav_pill.set_target(new_idx as f32);
                self.nav_pill
                    .impulse(if new_idx >= old_idx { 1.5 } else { -1.5 });
                self.page_transition.trigger(new_idx >= old_idx);
                self.motion_clock.last_tick = Instant::now();

                if was_webcam {
                    return Task::done(Message::ToggleWebcam(false));
                }
                Task::none()
            }

            Message::DbConnected(Ok(db_arc)) => {
                println!("SETTING UP DATABASE");
                self.db = Some(db_arc);
                println!("Connected to the database");
                Task::batch([self.load_suspects(), self.load_detectives()])
            }

            Message::DbConnected(Err(err)) => {
                eprintln!("Database connection error: {err}");
                Task::none()
            }

            Message::Identity(_)
            | Message::IdentityDataLoaded(_)
            | Message::IdentityDataLoadedWithPhotos(_, _)
            | Message::IdentityError(_)
            | Message::SelectWantedPhoto(_) => match self.current_page {
                Page::ImageFind => self.image_find.update(message, self.db.clone()),
                Page::VideoFind => self.video_find.update(message, self.db.clone()),
                Page::WebcamFind => self.webcam_find.update(message, self.db.clone()),
                _ => Task::none(),
            },

            Message::FilesSelected(_) => match self.current_page {
                Page::Registry => self.registry_state.update(message, self.db.clone()),
                Page::ImageFind => self.image_find.update(message, self.db.clone()),
                Page::VideoFind => self.video_find.update(message, self.db.clone()),
                _ => Task::none(),
            },

            Message::TickWebcam => self.webcam_find.update(message, self.db.clone()),

            Message::CaptureWebcamFrame => {
                Task::perform(capture_frame(), Message::WebcamFrameCaptured)
            }

            Message::WebcamFrameCaptured(res) => self
                .webcam_find
                .update(Message::WebcamFrameCaptured(res), self.db.clone()),

            Message::ToggleWebcam(on) => self
                .webcam_find
                .update(Message::ToggleWebcam(on), self.db.clone()),

            Message::ResetWebcamSearch => self
                .webcam_find
                .update(Message::ResetWebcamSearch, self.db.clone()),

            _ => match self.current_page {
                Page::ImageFind => self.image_find.update(message, self.db.clone()),
                Page::VideoFind => self.video_find.update(message, self.db.clone()),
                Page::Registry => self.registry_state.update(message, self.db.clone()),
                _ => Task::none(),
            },
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let phase = self.motion_clock.phase;
        let pulse = self.motion_clock.pulse();
        let sweep = self.motion_clock.sweep();

        let nav = NavDock {
            active_page: self.current_page,
            pill_pos: self.nav_pill.value,
            pill_velocity: self.nav_pill.velocity,
            db_connected: self.db.is_some(),
            engine_ready: self.face_engine_ready,
            engine_error: self.face_engine_error.is_some(),
            pulse,
            phase,
        }
        .view();

        let page_view: Element<'_, Message> = match self.current_page {
            Page::Dashboard | Page::MainMenu => MainMenu::view(
                &self.hero_art_dark,
                &self.hero_art_light,
                self.db.is_some(),
                self.face_engine_ready,
                self.face_engine_error.as_deref(),
                pulse,
                phase,
                &self.page_transition,
            ),
            Page::Registry => {
                self.registry_state
                    .view(&self.detective_options, &self.detectives, phase)
            }
            Page::ImageFind => self.image_find.view(&self.suspects, phase, pulse, sweep),
            Page::VideoFind => self.video_find.view(phase, pulse, sweep),
            Page::WebcamFind => self.webcam_find.view(&self.suspects, phase, pulse, sweep),
            Page::SignIn => OperatorSignInPage::view(
                self.db.is_some(),
                self.face_engine_ready,
                self.face_engine_error.as_deref(),
                self.suspects.len(),
                pulse,
                phase,
                &self.page_transition,
            ),
        };

        let inset = self.page_transition.inset_px();
        let transitioned_page: Element<'_, Message> = if inset > 0.25 {
            if self.page_transition.direction >= 0.0 {
                row![
                    space().width(Length::Fixed(inset)),
                    container(page_view).width(Length::Fill).height(Length::Fill),
                ]
                .into()
            } else {
                row![
                    container(page_view).width(Length::Fill).height(Length::Fill),
                    space().width(Length::Fixed(inset)),
                ]
                .into()
            }
        } else {
            page_view
        };

        let content_area: Element<'_, Message> = match self.current_page {
            Page::Dashboard | Page::MainMenu => transitioned_page,
            _ => Stack::new()
                .push(VectorBackdrop { phase }.view())
                .push(transitioned_page)
                .into(),
        };

        container(
            column![
                nav,
                container(content_area)
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::canvas_style)
        .into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let webcam_sub = if self.current_page == Page::WebcamFind && self.webcam_find.is_webcam_on {
            iced::time::every(Duration::from_secs(2)).map(|_| Message::TickWebcam)
        } else {
            Subscription::none()
        };

        let anim_sub = iced::time::every(Duration::from_millis(16)).map(Message::AnimationTick);

        let key_sub = event::listen_with(|event, _status, _window| match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Tab),
                modifiers,
                ..
            }) => {
                if modifiers.shift() {
                    Some(Message::FocusPrev)
                } else {
                    Some(Message::FocusNext)
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(Message::CheckFocusedField)
            }
            _ => None,
        });

        Subscription::batch([webcam_sub, anim_sub, key_sub])
    }

    pub fn theme(&self) -> Theme {
        if self.is_dark {
            Theme::Dark
        } else {
            Theme::Light
        }
    }
}

pub fn main() -> iced::Result {
    iced::application(
        GlassmorphismApp::new,
        GlassmorphismApp::update,
        GlassmorphismApp::view,
    )
    .default_font(theme::fonts::SANS)
    .subscription(GlassmorphismApp::subscription)
    .theme(GlassmorphismApp::theme)
    .run()
}
