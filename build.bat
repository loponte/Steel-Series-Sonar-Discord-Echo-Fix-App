@echo off
title Sonar Discord Fix - Build
cd /d "%~dp0"

echo [1/3] Installing dependencies...
py -m pip install psutil pillow pystray pyinstaller --quiet
if %errorlevel% neq 0 (
    echo ERROR: pip failed. Make sure Python is installed.
    if "%1"=="" pause
    exit /b 1
)

echo [2/3] Building EXE...
py -m PyInstaller --noconfirm --clean --onefile --windowed --name SonarDiscordFix ^
  --icon assets\icon.ico ^
  --add-data "ui;ui" --add-data "assets;assets" ^
  --hidden-import pystray._win32 ^
  sonar_fix.py
if %errorlevel% neq 0 (
    echo ERROR: Build failed!
    if "%1"=="" pause
    exit /b 1
)

echo [3/3] Done: dist\SonarDiscordFix.exe
if "%1"=="" pause
