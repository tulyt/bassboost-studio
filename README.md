# BassBoost Studio

A native Windows GUI application written in **Rust** (`eframe` / `egui`) for fast bass boosting and audio effects powered by **FFmpeg**, styled in a Dark Cobalt theme with an interactive ASCII acoustic wave header.

- **Website:** https://tulyt.github.io/bassboost-studio/
- **Downloads:** https://github.com/tulyt/bassboost-studio/releases/latest

[English](#features) | [Русский](#описание-на-русском)

## Features
- **Dark Cobalt UI:** graphite panels, 1px hairline borders, cobalt accents, and an interactive ASCII wave banner.
- **RU / EN switcher:** instant language toggle in the top-right corner.
- **24 audio presets + smart search:** real-time multi-word filtering across clean bass, split-band sub/punch, phonk, max loud brickwall, extreme earrape, slowed + reverb, nightcore, 8D audio, deep demon, chipmunk, underwater, stadium, radio, tremolo, vinyl lo-fi, and more.
- **18 input formats:** `mp3`, `wav`, `flac`, `ogg`, `m4a`, `aac`, `opus`, `wma`, `aiff`, `aif`, `alac`, `wv`, `ape`, `mka`, plus `mp4`, `mkv`, `webm`, `mov` video files.
- **7 export formats dropdown:** `MP3 (320 kbps)`, `FLAC (lossless)`, `WAV (16-bit PCM)`, `WAV (32-bit float)`, `OGG (Vorbis)`, `M4A (AAC 256 kbps)`, `OPUS (192 kbps)`.
- **Smart FFmpeg discovery:** automatically locates `ffmpeg.exe` in `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey`, and `Downloads`, or shows a **Locate ffmpeg.exe...** button if not found.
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
Нативное Windows GUI-приложение на **Rust** (`eframe` / `egui`) для быстрого басбуста и аудио-эффектов через **FFmpeg** в тёмном стиле Cobalt с интерактивной ASCII-волной.

- **Сайт:** https://tulyt.github.io/bassboost-studio/
- **Скачать `.exe`:** https://github.com/tulyt/bassboost-studio/releases/latest

### Возможности
- **Переключатель языка RU / EN** прямо в шапке окна.
- **24 режима + умный поиск:** фильтрация в реальном времени (чистый бас, split-band пресеты, фонк, максимальный перегруз, `Slowed + Reverb`, `Nightcore`, `8D Audio`, `Deep Demon`, `Chipmunk`, `Vinyl Lo-Fi` и др.).
- **18 входных форматов:** аудио (`mp3`, `flac`, `wav`, `ogg`, `m4a`, `aac`, `opus`, `aiff`, `alac`, `wv`, `ape`, `mka`) и видео (`mp4`, `mkv`, `webm`, `mov`).
- **7 форматов сохранения (выпадающий список):** `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
- **Автопоиск FFmpeg:** ищет `ffmpeg.exe` в `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey` и `Downloads`, а если не находит — показывает кнопку **«Указать ffmpeg.exe...»**.
- **Drag & Drop** прямо в окно + автосканирование папки + кнопка **«Показать в папке»**.
