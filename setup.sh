#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

if command -v xhost >/dev/null 2>&1; then
    echo "Granting local Docker X11 display access..."
    xhost +local:docker >/dev/null 2>&1 || true
fi

echo "Building and starting Criminal ID + MariaDB..."
docker compose up --build
