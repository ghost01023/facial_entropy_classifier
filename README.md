# Criminal Face ID and Entropy Classifier and Retreiver v/ Neural Embeddings

## Preview

https://github.com/user-attachments/assets/283d479e-c49b-48ae-bcff-ffaa5e3511e5

## Overview

Criminal ID is a Rust desktop application for biometric suspect enrollment and facial recognition across still images, video footage, and live webcam feeds. Built with `iced` and `ort` (ONNX Runtime), it runs InsightFace `buffalo_l` (`det_10g` SCRFD detection + `w600k_r50` 512-d ArcFace embeddings) with automatic CUDA-to-CPU fallback, stores suspect profiles and mugshots in MariaDB/MySQL via `sea-orm`, and renders matched records as structured `WANTED` posters.

## Required System Libraries

The Rust crates depend on the following system packages/libraries at build and runtime:

- **Rust toolchain** (`1.92` or newer) & `pkg-config`
- **MariaDB or MySQL** server
- **FFmpeg & FFprobe** (`ffmpeg`, `ffprobe` on `PATH` for video frame decoding)
- **GStreamer** (`libgstreamer1.0`, `gstreamer1.0-plugins-base`, `gstreamer1.0-plugins-good`, `gstreamer1.0-libav` for `iced_video_player`)
- **Video4Linux2** (`libv4l-dev` / `libv4l-0` for `nokhwa` webcam capture)
- **GUI & TLS** (`libssl-dev`, `libgtk-3-dev` for `rfd` file dialogs, `libxkbcommon-dev`, `libwayland-dev`, `libfontconfig1-dev`)
- **Fonts**: `IBM Plex Serif`, `IBM Plex Sans`, and `IBM Plex Mono` (`fonts-ibm-plex`)

## Local Setup (From Source)

1. **Clone the repository**

   ```bash
   git clone <your-repo-url>
   cd criminal_face_recog
   ```

2. **Start MariaDB / MySQL**
   Ensure a local MariaDB/MySQL server is running. On first launch, the app automatically creates the `criminal_recognizer` database, tables, and 30 seeded detectives if they do not exist yet.

   _(Optional)_ Set `DATABASE_URL` if using a different host, port, or credentials (defaults to `mysql://crim_user:@localhost:3306/criminal_recognizer`):

   ```bash
   export DATABASE_URL="mysql://crim_user:@localhost:3306/criminal_recognizer"
   ```

3. **Build and run**
   ```bash
   ./run.sh
   ```
   On first launch, the app downloads the InsightFace `buffalo_l` ONNX models (~326 MB) into `~/.cache/criminal-face-recog/models/buffalo_l/`.

## Docker Setup

If you prefer not to install Rust, MariaDB, FFmpeg, or GStreamer locally, use Docker Compose:

- **Linux / macOS**:
  ```bash
  ./setup.sh
  ```
- **Windows (Docker Desktop + WSLg)**:
  ```bat
  setup.bat
  ```

This starts a `mariadb:11` container initialized from `mysql.sql` alongside the containerized `app`. See [SETUP.md](SETUP.md) for optional GPU (`nvidia-container-toolkit`) and webcam (`/dev/video0`) passthrough details.
