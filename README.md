# BassBoost Studio

A native Windows GUI application written in **Rust** (`eframe` / `egui`) for fast bass boosting and audio effects powered by **FFmpeg**, with a clean two-column dark studio interface.

- **Website:** https://tulyt.github.io/bassboost-studio/
- **Downloads:** https://github.com/tulyt/bassboost-studio/releases/latest

[English](#features) | [Русский](#описание-на-русском)

## Features
- **Material Design 3 Expressive UI:** 5 switchable Material You color themes (Lilac, Ocean, Mint, Peach, Gold), animated **9-sided cookie** primary button, and square-style controls.
- **44 audio presets + multi-effect stack (up to 3):** combine up to 3 effects at once, plus **Volume (1–60)** and **Bass Power (1–60)** sliders and real-time search.
- **Interactive 8D Trajectory Pad & Speed:** draw custom L/R sound paths with your mouse and tune rotation speed (`0.05–1.50 Hz`), or pick a preset direction.
- **18 input formats:** `mp3`, `wav`, `flac`, `ogg`, `m4a`, `aac`, `opus`, `wma`, `aiff`, `aif`, `alac`, `wv`, `ape`, `mka`, plus `mp4`, `mkv`, `webm`, `mov` video files.
- **7 export formats dropdown:** `MP3 (320 kbps)`, `FLAC (lossless)`, `WAV (16-bit PCM)`, `WAV (32-bit float)`, `OGG (Vorbis)`, `M4A (AAC 256 kbps)`, `OPUS (192 kbps)`.
- **Smart FFmpeg discovery:** automatically locates `ffmpeg.exe` in `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey`, and `Downloads`, or shows a **Locate ffmpeg.exe** button if missing.
- **Native Drag & Drop:** drop any supported file onto the window, or pick tracks from the folder next to the `.exe`.

## Requirements
- **FFmpeg** installed (`winget install Gyan.FFmpeg`, in `PATH`, or placed next to `bassboost_studio.exe`).

## Build from source
```bash
cargo build --release
```
The stripped binary (~5.1 MB) will be generated at `target/release/bassboost_studio.exe`.

---

## Описание на русском
Нативное Windows GUI-приложение на **Rust** (`eframe` / `egui`) для быстрого басбуста и аудио-эффектов через **FFmpeg** с аккуратным двухколоночным студийным интерфейсом.

- **Сайт:** https://tulyt.github.io/bassboost-studio/
- **Скачать `.exe`:** https://github.com/tulyt/bassboost-studio/releases/latest

### Возможности
- **Material Design 3 Expressive UI:** 5 цветовых тем (Lilac, Ocean, Mint, Peach, Gold), анимированная кнопка **9-sided cookie**, квадратные скруглённые кнопки (`square`) и переключатель **RU / EN**.
- **44 режима + стек до 3 эффектов + слайдеры громкости и силы баса (1–60):** объединяй до 3 эффектов сразу и точно регулируй громкость и бас.
- **Рисование пути и скорость в 8D Audio:** рисуй мышкой траекторию движения звука (`L <-> R`) и настраивай скорость (`0.05–1.50 Hz`).
- **18 входных форматов:** аудио (`mp3`, `flac`, `wav`, `ogg`, `m4a`, `aac`, `opus`, `aiff`, `alac`, `wv`, `ape`, `mka`) и видео (`mp4`, `mkv`, `webm`, `mov`).
- **7 форматов сохранения (выпадающий список):** `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
- **Автопоиск FFmpeg:** ищет `ffmpeg.exe` в `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey` и `Downloads`, а если не находит — показывает кнопку **«Указать ffmpeg.exe»**.
- **Drag & Drop** прямо в окно + автосканирование папки + кнопка **«Показать в папке»**.
