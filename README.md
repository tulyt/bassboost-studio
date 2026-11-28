# BassBoost Studio

A native Windows GUI application written in **Rust** (`eframe` / `egui`) for fast bass boosting and audio effects powered by **FFmpeg**, styled in **Material Design 3 Expressive**.

- **Website:** https://tulyt.github.io/bassboost-studio/
- **Downloads (v0.7.0):** https://github.com/tulyt/bassboost-studio/releases/latest

[English](#features) | [Русский](#описание-на-русском)

## Features
- **Material Design 3 Expressive UI:**
  - **10 switchable Material You color themes** (`Lilac`, `Ocean`, `Cyan`, `Mint`, `Emerald`, `Gold`, `Orange`, `Peach`, `Crimson`, `Mono`) via a compact animated dropdown button with **live hover preview** and **smooth palette crossfade**.
  - Animated **9-sided cookie** primary button, interactive background shapes, **maximized startup**, and **RU / EN** language toggle.
- **44 audio modes + 3-effect stack + ★ Favorites + User Presets:**
  - Combine up to 3 effects at once, pin favorite modes (`★`) to the top of the list, and save/load your own **User Presets** (modes, EQ, format, 8D, tempo switches).
- **Batch Folder Processing:**
  - Process an entire folder into `bassboosted/` with a live progress bar (`done/total`) and **Cancel** button.
- **Fine Audio Controls:**
  - **Volume (1–60)**, **Bass Power (1–60)**, selectable **Sub-Bass frequency** (`35 / 50 / 65 / 80 Hz`), **Treble (`-6..+12 dB`)**, and **True-Peak Anti-Clip** limiter (`-1 dBTP`).
- **Trim, Fade & Loudness Meter:**
  - Cut any segment (`From / To`), apply **Fade In / Fade Out**, preserve **ID3 tags & album cover art**, and measure output **LUFS / dBTP** loudness after rendering.
- **Interactive 8D Trajectory Pad & Dynamic Tempo:**
  - Draw custom L/R sound paths with your mouse and tune rotation speed (`0.05–1.50 Hz`), or customize tempo switches (`1x–8x`) with an animated MD3 wave indicator.
- **18 input formats & 7 export formats:**
  - Reads `mp3`, `wav`, `flac`, `ogg`, `m4a`, `aac`, `opus`, `wma`, `aiff`, `aif`, `alac`, `wv`, `ape`, `mka`, `mp4`, `mkv`, `webm`, `mov`.
  - Exports to `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
- **Smart FFmpeg discovery & Drag & Drop:**
  - Automatically finds `ffmpeg.exe` in `PATH`, `C:\ffmpeg`, `Program Files`, `WinGet`, `Scoop`, `Chocolatey`, and `Downloads`.

## Requirements
- **FFmpeg** installed (`winget install Gyan.FFmpeg`, in `PATH`, or placed next to `bassboost_studio.exe`).

## Build from source
```bash
cargo build --release
```
The stripped binary will be generated at `target/release/bassboost_studio.exe`.

---

## Описание на русском
Нативное Windows GUI-приложение на **Rust** (`eframe` / `egui`) для быстрого басбуста и аудио-эффектов через **FFmpeg** в стиле **Material Design 3 Expressive**.

- **Сайт:** https://tulyt.github.io/bassboost-studio/
- **Скачать `.exe` (v0.7.0):** https://github.com/tulyt/bassboost-studio/releases/latest

### Возможности
- **Material Design 3 Expressive UI:**
  - **10 цветовых тем** (`Lilac`, `Ocean`, `Cyan`, `Mint`, `Emerald`, `Gold`, `Orange`, `Peach`, `Crimson`, `Mono`) в компактном выпадающем меню с **живым предпросмотром при наведении** и **плавным переливом палитры**.
  - Анимированная кнопка **9-sided cookie**, запуск **во весь экран** и переключатель **RU / EN**.
- **44 режима + стек до 3 эффектов + ★ Избранное + Свои пресеты:**
  - Объединяй до 3 эффектов сразу, закрепляй любимые режимы звёздочкой ★ вверху списка и сохраняй свои **пользовательские пресеты**.
- **Пакетная обработка всей папки:**
  - Кнопка **«Вся папка (N)»** обрабатывает все треки в подпапку `bassboosted/`, показывая прогресс-бар и кнопку **«Отмена»**.
- **Тонкая настройка звука:**
  - Слайдеры **Громкость (1–60)** и **Сила баса (1–60)**, выбор **частоты саба** (`35 / 50 / 65 / 80 Hz`), **Высокие (Treble `-6..+12 dB`)** и **лимитер без клиппинга**.
- **Обрезка, Fade, Теги и замер громкости:**
  - Обрезка фрагмента (**От / До**), **Fade In / Fade Out**, перенос **тегов и обложки альбома**, а также замер реальной громкости (**LUFS / dBTP**) после рендера.
- **Интерактивный 8D-путь и смена темпа:**
  - Рисование траектории звука (`L <-> R`) мышкой и настройка скорости (`0.05–1.50 Hz`), а также регулятор числа смен темпа (`1x–8x`).
- **18 входных форматов и 7 форматов вывода:** `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
- **Drag & Drop** прямо в окно + автопоиск `ffmpeg.exe`.
