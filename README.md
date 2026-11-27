# BassBoost Studio

A native Windows GUI application written in **Rust** (`eframe` / `egui`) for fast bass boosting and audio effects powered by `FFmpeg`.

[Русский](#описание-на-русском) | [English](#features)

## Features
- **RU / EN interface** switcher right in the app header.
- **24 audio presets:** clean bass, split-band sub/punch, phonk, extreme brickwall, slowed + reverb, nightcore, 8D audio, deep demon, chipmunk, underwater, stadium, radio, tremolo, vinyl lo-fi, and more.
- **3 output formats:** `MP3 (320 kbps)`, `FLAC (lossless)`, `WAV (pcm_s16le)`.
- **Native Drag & Drop:** drop any audio file directly onto the window.
- **Folder auto-scan:** dropdown list of audio files next to the `.exe` + native file picker (`rfd`).
- **Non-blocking render:** runs `ffmpeg` in a background thread with a **Show in folder** button when done.

## Requirements
- **FFmpeg** installed (in `PATH`, via `winget install Gyan.FFmpeg`, or placed next to `bassboost_studio.exe`).

## Build from source
```bash
cargo build --release
```
The compiled binary will be at `target/release/bassboost_studio.exe`.

---

## Описание на русском
Нативное Windows GUI-приложение на **Rust** (`eframe` / `egui`) для быстрого басбуста и аудио-эффектов через `FFmpeg`.

- **Переключатель языка RU / EN** прямо в шапке окна.
- **24 режима обработки:** чистый бас, split-band пресеты, фонк, экстремальный перегруз, `Slowed + Reverb`, `Nightcore`, `8D Audio`, `Deep Demon`, `Chipmunk`, `Vinyl Lo-Fi` и другие эффекты.
- **3 формата вывода:** `MP3 (320 kbps)`, `FLAC`, `WAV`.
- **Drag & Drop** + автосканирование папки + кнопка **«Показать в папке»**.
