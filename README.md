<div align="center">
  <a href="https://tulyt.github.io/bassboost-studio/">
    <img src="assets/preview_winter.gif" alt="BassBoost Studio" width="100%" />
  </a>

  <br /><br />

  <p>
    <a href="https://github.com/tulyt/bassboost-studio/releases/latest">
      <img src="https://img.shields.io/github/v/release/tulyt/bassboost-studio?style=for-the-badge&logo=github&logoColor=F5F5F7&color=0071E3&labelColor=1D1D1F" alt="Latest Release" />
    </a>
    <a href="https://github.com/tulyt/bassboost-studio/releases">
      <img src="https://img.shields.io/github/downloads/tulyt/bassboost-studio/total?style=for-the-badge&color=2997FF&labelColor=1D1D1F" alt="Total Downloads" />
    </a>
    <a href="https://github.com/tulyt/bassboost-studio/actions/workflows/ci-release.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/tulyt/bassboost-studio/ci-release.yml?style=for-the-badge&logo=githubactions&logoColor=F5F5F7&color=30D158&labelColor=1D1D1F" alt="CI / Release Build" />
    </a>
    <img src="https://img.shields.io/badge/Rust-eframe%20%2F%20egui-BF5AF2?style=for-the-badge&logo=rust&logoColor=F5F5F7&labelColor=1D1D1F" alt="Rust + egui" />
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-64D2FF?style=for-the-badge&logo=windows11&logoColor=F5F5F7&labelColor=1D1D1F" alt="Windows 10/11" />
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-FF9F0A?style=for-the-badge&labelColor=1D1D1F" alt="MIT License" />
    </a>
  </p>

  <p>
    <a href="https://tulyt.github.io/bassboost-studio/"><strong>🌐 Website</strong></a> &nbsp;·&nbsp;
    <a href="https://github.com/tulyt/bassboost-studio/releases/latest"><strong>⬇️ Download v0.7.2 (.exe)</strong></a> &nbsp;·&nbsp;
    <a href="#-audio-pipeline"><strong>⚙️ Pipeline</strong></a> &nbsp;·&nbsp;
    <a href="#-all-46-audio-modes"><strong>🎛️ 46 Modes</strong></a> &nbsp;·&nbsp;
    <a href="#-quick-start"><strong>🚀 Quick Start</strong></a> &nbsp;·&nbsp;
    <a href="#-описание-на-русском"><strong>🇷🇺 Русский</strong></a>
  </p>
</div>

<br />

> **No browser ads. No upload limits. No cloud queues.**  
> **BassBoost Studio** is a fast, native Windows desktop studio written in **Rust (`eframe` / `egui`)** on top of **FFmpeg**. Drop a single track or an entire folder, stack up to 3 audio modes, shape sub-bass down to `35 Hz`, and export studio-measured `LUFS / dBTP` masters in seconds.

---

## ✨ Why BassBoost Studio?

<table>
  <tr>
    <td width="33%" valign="top">
      <h3>⚡ Native Rust Speed</h3>
      <p>Single portable <code>.exe</code> with instant startup, maximized workspace, Drag &amp; Drop, and zero Electron bloat.</p>
    </td>
    <td width="33%" valign="top">
      <h3>🎛️ 46 Modes + 3-Stack</h3>
      <p>Combine up to <strong>3 effects</strong> simultaneously, pin <strong>★ Favorites</strong> at the top, and save/load your own custom presets (including 2 new Winter modes).</p>
    </td>
    <td width="33%" valign="top">
      <h3>📂 1-Click Batch Folder</h3>
      <p>Process an entire music folder into <code>bassboosted/</code> with live <code>done / total</code> progress and instant Cancel.</p>
    </td>
  </tr>
  <tr>
    <td width="33%" valign="top">
      <h3>🔊 Split-Band Precision</h3>
      <p>Dedicated sub-bass crossover (<code>35 / 50 / 65 / 80 Hz</code>), <code>Treble (-6..+12 dB)</code>, and <strong>True-Peak Anti-Clip</strong> (<code>-1 dBTP</code>).</p>
    </td>
    <td width="33%" valign="top">
      <h3>❄️ 11 Themes + Winter Vibe</h3>
      <p>Material Design 3 palettes (including <code>Frost</code>) with live hover preview, smooth crossfade, interactive snowfall, and twinkling fairy lights.</p>
    </td>
    <td width="33%" valign="top">
      <h3>📊 Studio LUFS &amp; Tags</h3>
      <p>Cut <code>From / To</code> segments, apply <strong>Fade In / Out</strong>, keep <strong>ID3 tags &amp; album cover art</strong>, and measure <strong>EBU R128 LUFS / dBTP</strong>.</p>
    </td>
  </tr>
</table>

---

## ⚙️ Audio Pipeline

Every render builds an exact, phase-clean FFmpeg filtergraph tailored to your selected modes, sub-frequency focus, and limiter settings:

```mermaid
flowchart LR
    A["Input: 18 Formats"] --> B["Trim & Fade"]
    B --> C["Split-Band 35-80 Hz"]
    C --> D["3-Effect Stack (46 Modes)"]
    D --> E["True-Peak Limiter -1 dBTP"]
    E --> F["EBU R128 LUFS Meter"]
    F --> G["Export: 7 Formats + Tags"]
```

---

## 📦 Supported Formats

| Direction | Formats |
| :--- | :--- |
| **Input (18)** | `mp3` · `wav` · `flac` · `ogg` · `m4a` · `aac` · `opus` · `wma` · `aiff` · `alac` · `wv` · `ape` · `mka` · `mp4` · `mkv` · `webm` · `mov` |
| **Export (7)** | **MP3** (`320 kbps`) · **FLAC** (lossless) · **WAV 16-bit** · **WAV 32-bit float** · **OGG Vorbis** · **M4A (AAC)** · **OPUS** |

---

## 🎨 11 Live Color Themes + ❄️ Winter Vibe

Switch palettes from the compact header dropdown with **instant hover preview** and **smooth color crossfade**, and toggle interactive **snowfall + twinkling fairy lights** with the snowflake button:

<p>
  <img src="https://img.shields.io/badge/Frost-%23BAE6FF-BAE6FF?style=flat-square&labelColor=1D1D1F" alt="Frost" />
  <img src="https://img.shields.io/badge/Lilac-%23D0BCFF-D0BCFF?style=flat-square&labelColor=1D1D1F" alt="Lilac" />
  <img src="https://img.shields.io/badge/Ocean-%23A8C7FA-A8C7FA?style=flat-square&labelColor=1D1D1F" alt="Ocean" />
  <img src="https://img.shields.io/badge/Cyan-%2376E8FF-76E8FF?style=flat-square&labelColor=1D1D1F" alt="Cyan" />
  <img src="https://img.shields.io/badge/Mint-%23A6F2D1-A6F2D1?style=flat-square&labelColor=1D1D1F" alt="Mint" />
  <img src="https://img.shields.io/badge/Emerald-%238AE586-8AE586?style=flat-square&labelColor=1D1D1F" alt="Emerald" />
  <img src="https://img.shields.io/badge/Gold-%23F2C94C-F2C94C?style=flat-square&labelColor=1D1D1F" alt="Gold" />
  <img src="https://img.shields.io/badge/Orange-%23FFB77C-FFB77C?style=flat-square&labelColor=1D1D1F" alt="Orange" />
  <img src="https://img.shields.io/badge/Peach-%23FFB4AB-FFB4AB?style=flat-square&labelColor=1D1D1F" alt="Peach" />
  <img src="https://img.shields.io/badge/Crimson-%23FF8CB2-FF8CB2?style=flat-square&labelColor=1D1D1F" alt="Crimson" />
  <img src="https://img.shields.io/badge/Mono-%23E0E0E6-E0E0E6?style=flat-square&labelColor=1D1D1F" alt="Mono" />
</p>

---

## 🎛️ All 46 Audio Modes

Browse interactively with instant RU/EN search on the [live website](https://tulyt.github.io/bassboost-studio/#presets), or expand any category below:

<details open>
<summary><strong>🔊 Bass, Sub &amp; Car Audio (12 modes)</strong></summary>

| # | Mode | Effect | Suffix |
| :-: | :--- | :--- | :--- |
| 1 | **Clean Bass** | Balanced bass without clipping | `_clean_bass` |
| 2 | **Fat Split-Band** | Punchy low-end, clean vocals | `_fat_bass` |
| 3 | **Hard No-Limit** | Aggressive bass, no limiter | `_hard_bass` |
| 4 | **Sub-Bass Earthquake** | Deep 45 Hz sub rumble | `_sub_bass` |
| 6 | **Mega V-Shape** | Heavy bass + sparkly highs | `_vshape` |
| 17 | **Club Subwoofer** | 55 Hz club sub + crisp highs | `_club_sub` |
| 25 | **Ultra Sub Drop 35Hz** | Extreme 35 Hz infra-sub | `_sub_35hz` |
| 28 | **Trap 808 Boost** | Fat 55 Hz 808 sub bass | `_808_boost` |
| 39 | **Warm Analog Bass** | Warm analog 60 Hz sub | `_warm_analog` |
| 40 | **Car Audio 38Hz** | Deep 38 Hz car subwoofer | `_car_38hz` |
| 41 | **Studio Punchy Kick** | Tight 90 Hz kick punch | `_punchy_kick` |
| 42 | **Deep House Groove** | Smooth 65 Hz house bass | `_deep_house` |

</details>

<details>
<summary><strong>🔥 Phonk, Hardstyle &amp; Extreme Overload (9 modes)</strong></summary>

| # | Mode | Effect | Suffix |
| :-: | :--- | :--- | :--- |
| 5 | **Phonk / Drift Bass** | Saturated punch + crisp highs | `_phonk_bass` |
| 7 | **Extreme Earrape** | Maximum overload, no clicks | `_earrape` |
| 8 | **Max Loud Brickwall** | Extreme loudness to 0 dBFS | `_brickwall` |
| 18 | **Nuclear Bass Overload** | Extreme low-end clipping | `_nuclear_bass` |
| 26 | **Hardstyle Kick Boost** | Hard 110 Hz punchy kick | `_hardstyle` |
| 27 | **Meme Distortion Chaos** | 5-bit digital chaos + bass | `_meme_chaos` |
| 43 | **Tight Sub + Air** | Focused 50 Hz sub + airy highs | `_tight_sub` |
| 44 | **Night Drive Bass** | Smooth late-night headphone bass | `_night_drive` |
| 46 | **Frost Phonk / Ice Sub** | Icy 40 Hz sub + crisp frosted highs | `_frost_phonk` |

</details>

<details>
<summary><strong>🌌 Aesthetic, Spatial 8D &amp; Tempo Ramps (14 modes)</strong></summary>

| # | Mode | Effect | Suffix |
| :-: | :--- | :--- | :--- |
| 9 | **Slowed + Reverb** | 0.85x speed + echo + warm bass | `_slowed_reverb` |
| 10 | **Nightcore + Bass** | 1.25x speed + punchy bass | `_nightcore` |
| 11 | **8D Audio + Bass** | Custom drawable `L <-> R` 8D path + reverb | `_8d_bass` |
| 12 | **Deep Demon + Bass** | Deep pitch, same tempo | `_demon` |
| 13 | **Vaporwave Underwater** | Muffled underwater + 0.9x | `_underwater` |
| 14 | **Concert Stadium** | Huge hall reverb + sub bass | `_stadium` |
| 15 | **Car Trunk** | Muffled bass from outside | `_car_trunk` |
| 20 | **Chipmunk / Helium** | High pitch, same tempo | `_chipmunk` |
| 21 | **Double Speed (2x)** | Turbo 2x speed + bass | `_2x_speed` |
| 22 | **Super Slowed (0.65x)** | Ultra slowed + deep reverb | `_super_slowed` |
| 29 | **Nightcore Extreme (1.45x)** | Hyper speed + bass | `_nightcore_x` |
| 30 | **Deep Cave Echo** | Deep cave reverb + sub bass | `_cave_echo` |
| 37 | **Slow → Fast Ramp** | Starts slow, accelerates fast (`1x–8x`) | `_slow_to_fast` |
| 38 | **Fast → Slow Drop** | Starts fast, drops into slowed (`1x–8x`) | `_fast_to_slow` |

</details>

<details>
<summary><strong>🕹️ Lo-Fi, Modulation &amp; Bitcrush Retro (11 modes)</strong></summary>

| # | Mode | Effect | Suffix |
| :-: | :--- | :--- | :--- |
| 16 | **Bitcrush Retro** | Lo-fi 6-bit distortion + bass | `_bitcrush` |
| 19 | **Radio / Walkie-Talkie** | Narrow radio/phone filter | `_radio` |
| 23 | **Tremolo Helicopter** | Pulsing chopper + bass | `_tremolo` |
| 24 | **Vinyl Lo-Fi Warmth** | Warm vinyl + soft bass | `_vinyl_lofi` |
| 31 | **Chorus Wide Stereo** | Wide stereo chorus + bass | `_chorus_wide` |
| 32 | **Flanger Psychedelic** | Psychedelic flanger + bass | `_flanger` |
| 33 | **1-Bit Atari Noise** | Extreme 1-bit crunch + bass | `_1bit` |
| 34 | **2-Bit Crush Madness** | 2-bit heavy crush + bass | `_2bit` |
| 35 | **3-Bit Arcade Crunch** | 3-bit arcade crunch + bass | `_3bit` |
| 36 | **4-Bit GameBoy Bass** | 4-bit retro chiptune + bass | `_4bit` |
| 45 | **Winter Lo-Fi Chill** | Cozy winter sub + warm echo | `_winter_lofi` |

</details>

---

## 🚀 Quick Start

### 1. Install FFmpeg (or click "Download FFmpeg" in the app)
```powershell
winget install Gyan.FFmpeg
```
*(If FFmpeg is missing, **BassBoost Studio v0.7.2+** shows a one-click **Download FFmpeg** button that installs `Gyan.FFmpeg` via WinGet automatically, or you can place `ffmpeg.exe` next to `bassboost_studio.exe`.)*

### 2. Download & Run
Download the latest portable binary (and `SHA256SUMS.txt`) from [**GitHub Releases**](https://github.com/tulyt/bassboost-studio/releases/latest) and launch `bassboost_studio.exe`.

> [!NOTE]
> **Windows SmartScreen:** Because this is a free, unsigned open-source `.exe`, Windows may show a one-time *"Windows protected your PC"* dialog. Every release binary is compiled transparently from this repository's source code via [GitHub Actions](https://github.com/tulyt/bassboost-studio/actions/workflows/ci-release.yml), or you can compile it yourself in one command below.

---

## 🛠️ Build from Source

Requires the [Rust toolchain](https://rustup.rs/) (`cargo`) on Windows:

```powershell
git clone https://github.com/tulyt/bassboost-studio.git
cd bassboost-studio
cargo build --release
```

Output binary: `target\release\bassboost_studio.exe`.

---

## 🇷🇺 Описание на русском

**BassBoost Studio** — нативное Windows-приложение на **Rust** (`eframe` / `egui`) поверх **FFmpeg** для быстрого басбуста, ремиксов и пакетной обработки аудио — без рекламы, лимитов и загрузки файлов в облако.

- **46 режимов + стек до 3 эффектов:** комбинируй до 3 режимов сразу (включая зимние `Winter Lo-Fi Chill` и `Frost Phonk`), закрепляй любимые звёздочкой **★** сверху и сохраняй свои пресеты.
- **Пакетная обработка всей папки:** кнопка **«Вся папка (N)»** прогоняет все треки в `bassboosted/` с прогресс-баром и отменой.
- **Точная настройка звука:** громкость (`1–60`), сила баса (`1–60`), выбор частоты саб-баса (`35 / 50 / 65 / 80 Hz`), высокие (`Treble -6..+12 dB`), лимитер без клиппинга (`-1 dBTP`), обрезка **От / До**, **Fade In / Out**, сохранение **ID3-тегов и обложки**, замер громкости **EBU R128 LUFS / dBTP**.
- **Интерактивный 8D-пад и смена темпа:** рисуй траекторию `L <-> R` мышкой и настраивай плавные переходы `Slow ↔ Fast` (`1x–8x`).
- **11 живых тем Material Design 3 + ❄️ Зимний вайб:** выпадающее меню с мгновенным предпросмотром и плавным переливом (включая тему `Frost`), интерактивный снегопад, мерцающая гирлянда, кнопка-снежинка в шапке, запуск во весь экран и переключатель **RU / EN**.
- **18 входных и 7 выходных форматов:** `MP3 320 kbps`, `FLAC`, `WAV 16-bit`, `WAV 32-bit float`, `OGG`, `M4A`, `OPUS`, мгновенная отмена рендера, защита от перезаписи файлов и кнопка **«Скачать FFmpeg»** в 1 клик.

---

<div align="center">
  <p>
    <a href="https://tulyt.github.io/bassboost-studio/">Website</a> &nbsp;·&nbsp;
    <a href="https://github.com/tulyt/bassboost-studio/releases/latest">Latest Release</a> &nbsp;·&nbsp;
    <a href="CHANGELOG.md">Changelog</a> &nbsp;·&nbsp;
    <a href="LICENSE">MIT License</a>
  </p>
  <p><sub>If <strong>BassBoost Studio</strong> makes your tracks hit harder, consider leaving a ⭐ on GitHub!</sub></p>
</div>
