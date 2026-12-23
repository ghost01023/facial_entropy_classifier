# Docker Setup Guide

This project ships with a `Dockerfile` and `docker-compose.yml` that automatically start MariaDB (with the schema and 30 seeded detectives from `mysql.sql`) and the Rust GUI application (with automatic CPU fallback if CUDA is not present).

## Quick Start

### Linux / macOS
```bash
chmod +x setup.sh
./setup.sh
```

### Windows (Docker Desktop + WSLg)
```bat
setup.bat
```

## What `setup.sh` / `setup.bat` Does
1. Allows local Docker containers to connect to your X11 display (`xhost +local:docker` on Linux).
2. Builds and starts `db` (MariaDB 11) and `app` via `docker compose up --build`.
3. Persists database data (`db_data`) and downloaded InsightFace `buffalo_l` models (`model_cache`, ~326 MB on first launch) in Docker volumes.

## Optional: GPU (CUDA) & Webcam Passthrough
- **NVIDIA GPU**: Install `nvidia-container-toolkit` on the host and add `gpus: all` under the `app` service in `docker-compose.yml`. Without it, the app automatically falls back to CPU inference.
- **Webcam (`/dev/video0`)**: Add `devices: ["/dev/video0:/dev/video0"]` under `app` in `docker-compose.yml`.
- **Host Media Files**: Your home directory is mounted read-only at `/host_home` inside the container so you can pick images and videos from the file dialog.
