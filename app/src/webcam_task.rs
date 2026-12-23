use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;
use std::path::{Path, PathBuf};

/// Captures a single webcam frame on a blocking thread without panicking or returning stale files.
pub async fn capture_frame() -> Result<String, String> {
    if !Path::new("/dev/video0").exists() {
        return Err("No camera device found at /dev/video0.".to_string());
    }

    tokio::task::spawn_blocking(|| {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("temp");
        std::fs::create_dir_all(&path)
            .map_err(|e| format!("Could not create temp capture directory: {e}"))?;
        path.push("current_scan.jpg");

        let index = CameraIndex::Index(0);
        let requested =
            RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);

        let mut camera = Camera::new(index, requested)
            .map_err(|e| format!("Could not open camera (it may be in use by live preview): {e}"))?;
        camera
            .open_stream()
            .map_err(|e| format!("Could not start camera stream: {e}"))?;
        let frame = camera
            .frame()
            .map_err(|e| format!("Could not read camera frame: {e}"))?;
        let decoded = frame
            .decode_image::<RgbFormat>()
            .map_err(|e| format!("Could not decode camera frame: {e}"))?;
        decoded
            .save(&path)
            .map_err(|e| format!("Could not save captured frame: {e}"))?;

        let _ = camera.stop_stream();
        Ok(path.to_string_lossy().to_string())
    })
    .await
    .map_err(|e| format!("Webcam capture task failed: {e}"))?
}
