pub mod components;
pub mod database;
pub mod entities;
pub mod face_engine;
pub mod motion;
pub mod pages;
pub mod theme;
pub mod webcam_task;

use crate::database::CriminalDB;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    MainMenu,
    Registry,
    ImageFind,
    VideoFind,
    WebcamFind,
    SignIn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegistryField {
    Name,
    Charge,
    FathersName,
    CrimesCount,
    Age,
    Race,
    HeightCm,
    WeightKg,
    Location,
    CaseNumber,
    Description,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DropdownField {
    Sex,
    Eyes,
    Hair,
    Complexion,
    Detective,
}

#[derive(Debug, Clone)]
pub enum Message {
    None,
    AnimationTick(std::time::Instant),
    ToggleThemeMode,
    FocusNext,
    FocusPrev,
    CheckFocusedField,
    FieldFocusChanged(RegistryField, bool),
    // --- Page Navigation ---
    GoTo(Page),
    IdentityDataLoadedWithPhotos(
        entities::criminal::Model,
        Vec<entities::criminal_photo::Model>,
    ),
    TickWebcam,
    CaptureWebcamFrame,
    WebcamFrameCaptured(Result<String, String>), // Ok(temp path) or Err(reason)
    ToggleWebcam(bool),
    ResetWebcamSearch,
    ResetForm,
    DatabaseSaved(u32, Vec<String>),
    FaceEngineReady(Result<(), String>),
    FaceEnrollmentComplete(Result<(), String>),
    FaceMatch(Page, Result<Option<(u32, f32)>, String>),
    // --- Registry Form Inputs ---
    NameChanged(String),
    FathersNameChanged(String),
    CrimesCountChanged(String),
    LocationChanged(String),
    ChargeChanged(String),
    SexChanged(String),
    AgeChanged(String),
    RaceChanged(String),
    HeightChanged(String),
    WeightChanged(String),
    EyesChanged(String),
    HairChanged(String),
    ComplexionChanged(String),
    DescriptionChanged(String),
    CaseNumberChanged(String),
    OfficerAssignedChanged(String),
    // --- Searchable Dropdown Controls ---
    DetectivesLoaded(Result<Vec<entities::detective::Model>, String>),
    DropdownToggled(DropdownField),
    DropdownSearchChanged(DropdownField, String),
    DropdownSelected(DropdownField, String),

    // --- Image Gallery Logic ---
    OpenFilePicker,
    FilesSelected(Vec<PathBuf>),
    SelectPreviewImage(usize),
    SelectWantedPhoto(usize),
    NextImage,
    PrevImage,

    // --- Database Operations ---
    SubmitForm,
    DbConnected(Result<Arc<CriminalDB>, String>),
    SaveResult(Result<u32, String>),

    // --- Face engine events ---
    InitializeFaceEngine,
    IdentifyCriminalImage(String),
    IdentifyCriminalVideo(String),
    Identity(String),
    IdentityDataLoaded(entities::criminal::Model), // Success from DB
    IdentityError(String),

    // --- Attach image to existing suspect ---
    LoadSuspectList,
    SuspectListLoaded(Result<Vec<entities::criminal::Model>, String>),
    ToggleAttachPicker,
    AttachSearchChanged(String),
    AttachPhotoToSuspect {
        criminal_id: u32,
        image_path: String,
    },
    AttachPhotoDbSaved {
        criminal_id: u32,
        image_path: String,
    },
    AttachPhotoComplete(Result<u32, String>),
}
