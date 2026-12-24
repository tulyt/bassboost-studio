# Changelog

All notable changes to **BassBoost Studio** are documented in this file.

## [0.7.2] — 2026-12-24
### Added & Fixed / Добавлено и исправлено
- **One-Click Download FFmpeg Button:** installs `Gyan.FFmpeg` via WinGet and auto-connects when FFmpeg is missing.
- **Cover Art Fix (`OGG` / `Opus` / `MKA → M4A`):** prevents 0-byte failed exports by copying cover art only for compatible containers.
- **Instant Cancellation:** `spawn()` + `try_wait()` + `child.kill()` immediately stops FFmpeg and removes `.part` files.
- **Zero File Overwrites:** temporary `.part` writes and automatic filename deduplication (` (1)`, ` (2)`).
- **48 kHz Tempo Accuracy & Exact Fade-Out:** `aresample=44100` before `asetrate`, per-stage duration tracking, and short-clip `probe_duration`.
- **Security & CI Hardening:** `%SystemRoot%\explorer.exe`, no `Downloads` FFmpeg scan, strict `NaN`/trim validation, full settings persistence, cleaned `Cargo.lock`, and `SHA256SUMS.txt` in releases.

## [0.7.1] — 2026-12-11 — Winter Update
### Added / Добавлено
- **Interactive Snowfall & Twinkling Fairy-Lights Garland** with a quick snowflake toggle button in the top bar.
- **New `Frost` MD3 Theme** (11 themes total) with icy `#BAE6FF` accent.
- **2 New Winter Modes (46 total):** `45. Winter Lo-Fi Chill` (`_winter_lofi`) and `46. Frost Phonk / Ice Sub` (`_frost_phonk`).

## [0.7.0] — 2026-11-28
### Added / Добавлено
- **10 Material Design 3 Color Themes** (`Lilac`, `Ocean`, `Cyan`, `Mint`, `Emerald`, `Gold`, `Orange`, `Peach`, `Crimson`, `Mono`) in a compact dropdown with **live hover preview** and **smooth palette crossfade**.
- **Batch Folder Processing** (`Batch folder (N)`) outputting to `bassboosted/` with a live progress bar and **Cancel** button.
- **User Presets & ★ Favorite Modes** — save/load custom configurations and pin favorite modes to the top of the list.
- **Fine Audio Controls:** selectable sub-bass frequency (`35 / 50 / 65 / 80 Hz`), Treble slider (`-6..+12 dB`), True-Peak Anti-Clip limiter (`-1 dBTP`), and ID3 tags / album cover art preservation.
- **Trim (`From / To`) + Fade In / Fade Out** and post-render EBU R128 loudness measurement (`LUFS / dBTP`).
- **Maximized Startup** — window opens maximized by default.
- **MD3 Website Redesign** (`docs/`) matching the desktop app.

## [0.6.x]
### Added / Добавлено
- Interactive **8D Trajectory Pad** (`L <-> R` mouse drawing) and 8D speed slider (`0.05–1.50 Hz`).
- Dynamic **Slow -> Fast Ramp** and **Fast -> Slow Drop** tempo modes with configurable switches (`1x–8x`) and animated MD3 wave indicator.
- Folder picker & track scanner with smart empty-folder handling.
- **44 audio modes** with multi-effect stacking (up to 3) and **7 export formats**.
