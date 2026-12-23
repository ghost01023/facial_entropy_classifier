@echo off
setlocal
cd /d "%~dp0"

echo Building and starting Criminal ID + MariaDB via Docker Compose...
echo Note: On Windows, ensure Docker Desktop with WSLg (or an X server like VcXsrv) is running.
docker compose up --build
