# Multi-stage build for Criminal ID (Rust + Iced + ONNX Runtime + FFmpeg + GStreamer)
FROM rust:1.92-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    libv4l-dev \
    libgstreamer1.0-dev \
    libgstreamer-plugins-base1.0-dev \
    libgtk-3-dev \
    libxkbcommon-dev \
    libwayland-dev \
    libfontconfig1-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build
COPY app/Cargo.toml app/Cargo.lock ./app/
COPY app/src ./app/src
COPY app/assets ./app/assets

WORKDIR /build/app
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    ffmpeg \
    libssl3 \
    libv4l-0 \
    libgstreamer1.0-0 \
    gstreamer1.0-plugins-base \
    gstreamer1.0-plugins-good \
    gstreamer1.0-libav \
    libgtk-3-0 \
    libxkbcommon0 \
    libwayland-client0 \
    libfontconfig1 \
    libgl1 \
    libvulkan1 \
    fonts-ibm-plex \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /build/app/target/release/app /app/criminal-id

ENV RUST_LOG=app=info
ENV XDG_CACHE_HOME=/root/.cache

ENTRYPOINT ["/app/criminal-id"]
