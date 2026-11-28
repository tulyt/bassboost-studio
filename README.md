<div align="center">
  <img src="assets/icon.png" alt="BassBoost Studio" width="84" height="84" />
  <h1>BassBoost Studio</h1>
  <p><strong>Native Windows audio &amp; bass-boost engine in Rust — Material Design 3 Expressive UI powered by FFmpeg</strong></p>

  <p>
    <a href="https://github.com/tulyt/bassboost-studio/releases/latest">
      <img src="https://img.shields.io/github/v/release/tulyt/bassboost-studio?style=for-the-badge&color=D0BCFF&labelColor=211F26" alt="Release" />
    </a>
    <a href="https://github.com/tulyt/bassboost-studio/releases">
      <img src="https://img.shields.io/github/downloads/tulyt/bassboost-studio/total?style=for-the-badge&color=A8C7FA&labelColor=211F26" alt="Downloads" />
    </a>
    <a href="https://github.com/tulyt/bassboost-studio/actions/workflows/ci-release.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/tulyt/bassboost-studio/ci-release.yml?style=for-the-badge&color=A6F2D1&labelColor=211F26" alt="Build" />
    </a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-76E8FF?style=for-the-badge&labelColor=211F26" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/License-MIT-F2C94C?style=for-the-badge&labelColor=211F26" alt="MIT License" />
  </p>

  <p>
    <a href="https://tulyt.github.io/bassboost-studio/">Website (MD3)</a> •
    <a href="https://github.com/tulyt/bassboost-studio/releases/latest">Download v0.7.0 (.exe)</a> •
    <a href="CHANGELOG.md">Changelog</a> •
    <a href="#описание-на-русском">Русский</a>
  </p>
</div>

---

## Features

| Feature | Details |
| :--- | :--- |
| **Material Design 3 Expressive** | **10 tonal themes** (`Lilac`, `Ocean`, `Cyan`, `Mint`, `Emerald`, `Gold`, `Orange`, `Peach`, `Crimson`, `Mono`) in an animated dropdown with **live hover preview** & **smooth color crossfade**, animated **9-sided cookie** button, and **maximized startup**. |
| **44 Modes + 3-Effect Stack** | Combine up to **3 effects** simultaneously, pin **★ Favorites** to the top, and save/load **User Presets**. |
| **Batch Folder Processing** | Process an entire folder into `bassboosted/` in one click with a live progress bar (`done/total`) and **Cancel** button. |
| **Fine Audio Controls** | **Volume (1–60)**, **Bass Power (1–60)**, selectable **Sub-Bass** (`35 / 50 / 65 / 80 Hz`), **Treble (`-6..+12 dB`)**, and **True-Peak Anti-Clip** limiter (`-1 dBTP`). |
| **Trim, Fade & Loudness** | Cut any `From / To` segment, apply **Fade In / Fade Out**, keep **ID3 tags & album cover art**, and measure **LUFS / dBTP** after rendering. |
| **8D Pad & Tempo Ramp** | Draw custom `L <-> R` 8D trajectories (`0.05–1.50 Hz`) and tune dynamic `Slow ↔ Fast` tempo switches (`1x–8x`). |
| **18 Input / 7 Export Formats** | Reads `mp3, wav, flac, ogg, m4a, aac, opus, wma, aiff, alac, wv, ape, mka, mp4, mkv, webm, mov`. Exports `MP3 320k, FLAC, WAV 16-bit, WAV 32-bit float, OGG, M4A, OPUS`. |

<details>
<summary><strong>🎨 10 Material Design 3 Themes</strong></summary>

`Lilac` • `Ocean` • `Cyan` • `Mint` • `Emerald` • `Gold` • `Orange` • `Peach` • `Crimson` • `Mono`

</details>

<details>
<summary><strong>🎛️ All 44 Audio Modes</strong></summary>

1. Clean Bass · 2. Fat Split-Band · 3. Hard No-Limit · 4. Sub-Bass Earthquake · 5. Phonk / Drift Bass · 6. Mega V-Shape · 7. Extreme Earrape · 8. Max Loud Brickwall · 9. Slowed + Reverb · 10. Nightcore + Bass · 11. 8D Audio + Bass · 12. Deep Demon + Bass · 13. Vaporwave Underwater · 14. Concert Stadium · 15. Car Trunk · 16. Bitcrush Retro · 17. Club Subwoofer · 18. Nuclear Bass Overload · 19. Radio / Walkie-Talkie · 20. Chipmunk / Helium · 21. Double Speed (2x) · 22. Super Slowed (0.65x) · 23. Tremolo Helicopter · 24. Vinyl Lo-Fi Warmth · 25. Ultra Sub Drop 35Hz · 26. Hardstyle Kick Boost · 27. Meme Distortion Chaos · 28. Trap 808 Boost · 29. Nightcore Extreme (1.45x) · 30. Deep Cave Echo · 31. Chorus Wide Stereo · 32. Flanger Psychedelic · 33. 1-Bit Atari Noise · 34. 2-Bit Crush Madness · 35. 3-Bit Arcade Crunch · 36. 4-Bit GameBoy Bass · 37. Slow -> Fast Ramp · 38. Fast -> Slow Drop · 39. Warm Analog Bass · 40. Car Audio 38Hz · 41. Studio Punchy Kick · 42. Deep House Groove · 43. Tight Sub + Air · 44. Night Drive Bass

</details>

## Quick Start
1. Install **FFmpeg** (`winget install Gyan.FFmpeg` or place `ffmpeg.exe` next to `bassboost_studio.exe`).
2. Download [`bassboost_studio.exe`](https://github.com/tulyt/bassboost-studio/releases/latest) and run it (auto-detects FFmpeg in `PATH`, `C:\ffmpeg`, `WinGet`, `Scoop`, `Chocolatey`, `Downloads`).

## Build from source
```bash
cargo build --release
```
Binary output: `target/release/bassboost_studio.exe`.

---

## Описание на русском

Нативное Windows GUI-приложение на **Rust** (`eframe` / `egui`) для быстрого басбуста и аудио-эффектов через **FFmpeg** в стиле **Material Design 3 Expressive**.

- **Material Design 3 Expressive UI:** **10 цветовых тем** в компактном выпадающем меню с **живым предпросмотром при наведении** и **плавным переливом палитры**, анимированная кнопка **9-sided cookie**, запуск **во весь экран** и переключатель **RU / EN**.
- **44 режима + стек до 3 эффектов + ★ Избранное + Свои пресеты:** объединяй до 3 эффектов, закрепляй любимые режимы звёздочкой ★ сверху и сохраняй свои пресеты.
- **Пакетная обработка всей папки:** кнопка **«Вся папка (N)»** с прогресс-баром и отменой (результат в `bassboosted/`).
- **Тонкая настройка звука:** громкость (`1–60`), сила баса (`1–60`), частота саба (`35 / 50 / 65 / 80 Hz`), высокие (`Treble -6..+12 dB`), лимитер без клиппинга, обрезка **От / До**, **Fade In / Fade Out**, перенос тегов/обложки и замер **LUFS / dBTP**.
- **Интерактивный 8D-путь и смена темпа:** рисование траектории (`L <-> R`) мышкой и регулятор смен темпа (`1x–8x`).
- **18 входных форматов и 7 форматов вывода:** `MP3 (320 kbps)`, `FLAC`, `WAV (16-bit)`, `WAV (32-bit float)`, `OGG`, `M4A`, `OPUS`.
