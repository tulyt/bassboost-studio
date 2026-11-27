# BassBoost Studio

A native Windows GUI application written in **Rust** (`eframe` / `egui`) for fast bass boosting and audio effects powered by **FFmpeg**, with a clean two-column dark studio interface.

- **Website:** https://tulyt.github.io/bassboost-studio/
- **Downloads:** https://github.com/tulyt/bassboost-studio/releases/latest

[English](#features) | [Русский](#описание-на-русском)

## Features
- **Two-column Studio UI:** calm dark graphite layout with a 4px grid, left-aligned presets, and zero visual clutter.
- **RU / EN switcher:** instant language toggle in the top-right corner.
- **38 audio presets + smart search:** real-time multi-word filtering across clean bass, split-band sub/punch, phonk, max loud brickwall, extreme earrape, `35Hz` infra-sub, hardstyle kick, trap 808, 1/2/3/4-bit crush, `Slow -> Fast` ramp, `Fast -> Slow` drop, slowed + reverb, nightcore, 8D audio, deep demon, chipmunk, underwater, stadium, chorus, flanger, and more.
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
- **Переключатель языка RU / EN** прямо в шапке окна.
- **38 режимов + умный поиск:** фильтрация в реальном времени (чистый бас, split-band пресеты, фонк, максимальный перегруз, `35Hz` саб, хардстайл, 808-й бас, 1/2/3/4-битный кранч, разгон `Slow -> Fast`, дроп `Fast -> Slow`, `Slowed + Reverb`, `Nightcore`, `8D Audio`, `Deep Demon`, `Chipmunk`, `Chorus`, `Flanger` и др.).
- **Рисование пути и скорость в 8D Audio:** рисуй мышкой траекторию движения звука (`L <-> R`) и настраивай скорость (`0.05–1.50 Hz`).
- **18 входных форматов:** аудио (`mp3`, `flac`, `wav`, `ogg`, `m4a`, `aac`, `opus`, `aiff`, `alac`, `wv`, `ape`, `mka`) и видео (`mp4`, `mkv`, `webm`, `mov`).
- **7 форматов сохранения (выпадающий список):** `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
- **Автопоиск FFmpeg:** ищет `ffmpeg.exe` в `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey` и `Downloads`, а если не находит — показывает кнопку **«Указать ffmpeg.exe»**.
- **Drag & Drop** прямо в окно + автосканирование папки + кнопка **«Показать в папке»**.
