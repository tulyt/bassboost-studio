#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const AUDIO_EXTS: &[&str] = &[
    "mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma", "aiff", "aif", "alac", "wv", "ape",
    "mka", "mp4", "mkv", "webm", "mov",
];

fn is_supported_audio(path: &std::path::Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Ru,
    En,
}

struct Mode {
    label_ru: &'static str,
    label_en: &'static str,
    suffix: &'static str,
    filter_flag: &'static str,
    filter_expr: &'static str,
}

impl Mode {
    fn label(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Ru => self.label_ru,
            Lang::En => self.label_en,
        }
    }
}

const MODES: &[Mode] = &[
    Mode {
        label_ru: "1. Clean Bass — сбалансированный бас без клиппинга",
        label_en: "1. Clean Bass — balanced bass without clipping",
        suffix: "_clean_bass",
        filter_flag: "-af",
        filter_expr: "bass=g=12:f=70:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "2. Fat Split-Band — жирный бас, чистый вокал",
        label_en: "2. Fat Split-Band — punchy bass, clean vocals",
        suffix: "_fat_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=140,bass=g=22:f=75:w=0.7,asoftclip=type=tanh,volume=4dB[b];[high]highpass=f=140[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "3. Hard No-Limit — жёсткий бас без лимитера",
        label_en: "3. Hard No-Limit — aggressive bass, no limiter",
        suffix: "_hard_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=140,bass=g=24:f=75:w=0.7,asoftclip=type=tanh,volume=6dB[b];[high]highpass=f=140[h];[b][h]amix=inputs=2:normalize=0",
    },
    Mode {
        label_ru: "4. Sub-Bass Earthquake — глубокий саб 45 Гц",
        label_en: "4. Sub-Bass Earthquake — deep 45Hz sub rumble",
        suffix: "_sub_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=90,bass=g=26:f=45:w=0.6,asoftclip=type=tanh,volume=7dB[b];[high]highpass=f=90[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "5. Phonk / Drift Bass — насыщенный удар + яркие высокие",
        label_en: "5. Phonk / Drift Bass — saturated punch + crisp highs",
        suffix: "_phonk_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=180,bass=g=22:f=95:w=0.8,asoftclip=type=cubic,volume=8dB[b];[high]highpass=f=180,treble=g=4:f=5000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "6. Mega V-Shape — жирный бас + звонкие высокие",
        label_en: "6. Mega V-Shape — heavy bass + sparkly highs",
        suffix: "_vshape",
        filter_flag: "-af",
        filter_expr: "bass=g=16:f=75:w=0.6,treble=g=6:f=6000,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "7. Extreme Earrape — максимальный перегруз без щелчков",
        label_en: "7. Extreme Earrape — maximum overload, no clicks",
        suffix: "_earrape",
        filter_flag: "-af",
        filter_expr: "bass=g=26:f=90:w=0.7,volume=10dB,asoftclip=type=hard:threshold=0.9:output=0.95:oversample=4",
    },
    Mode {
        label_ru: "8. Max Loud Brickwall — экстремальная громкость в потолок 0 dBFS",
        label_en: "8. Max Loud Brickwall — extreme loudness to 0 dBFS",
        suffix: "_brickwall",
        filter_flag: "-af",
        filter_expr: "bass=g=22:f=85:w=0.7,treble=g=10:f=3000,compand=attacks=0:decays=0.05:points=-80/-80|-35/-10|-15/-1|0/0,volume=22dB,asoftclip=type=tanh:threshold=0.8:output=1.0:oversample=4",
    },
    Mode {
        label_ru: "9. Slowed + Reverb — замедление 0.85x + эхо + бас",
        label_en: "9. Slowed + Reverb — 0.85x speed + echo + bass",
        suffix: "_slowed_reverb",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.85,aresample=44100,bass=g=10:f=70:w=0.6,aecho=0.8:0.88:60|90:0.35|0.25,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "10. Nightcore + Bass — ускорение 1.25x + бас",
        label_en: "10. Nightcore + Bass — 1.25x speed + punchy bass",
        suffix: "_nightcore",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*1.25,aresample=44100,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "11. 8D Audio + Bass — звук вокруг головы + реверб",
        label_en: "11. 8D Audio + Bass — rotating around head + reverb",
        suffix: "_8d_bass",
        filter_flag: "-af",
        filter_expr: "bass=g=12:f=75:w=0.6,apulsator=hz=0.125,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "12. Deep Demon + Bass — низкий голос, темп прежний",
        label_en: "12. Deep Demon + Bass — deep pitch, same tempo",
        suffix: "_demon",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.72,aresample=44100,atempo=1.38,bass=g=16:f=75:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "13. Vaporwave Underwater — под водой + замедление 0.9x",
        label_en: "13. Vaporwave Underwater — muffled underwater + 0.9x",
        suffix: "_underwater",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.9,aresample=44100,lowpass=f=900,bass=g=14:f=70:w=0.6,aecho=0.8:0.85:50:0.3,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "14. Concert Stadium — огромный зал + мощный саб",
        label_en: "14. Concert Stadium — huge hall reverb + sub bass",
        suffix: "_stadium",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=70:w=0.6,aecho=0.8:0.9:80|140|220:0.4|0.3|0.2,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "15. Car Trunk — глухой бас из багажника / за стеной",
        label_en: "15. Car Trunk — muffled bass from outside",
        suffix: "_car_trunk",
        filter_flag: "-af",
        filter_expr: "lowpass=f=180,bass=g=20:f=70:w=0.6,asoftclip=type=tanh,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "16. Bitcrush Retro — лоу-фай 6-бит перегруз + бас",
        label_en: "16. Bitcrush Retro — lo-fi 6-bit distortion + bass",
        suffix: "_bitcrush",
        filter_flag: "-af",
        filter_expr: "bass=g=15:f=80:w=0.6,acrusher=bits=6:samples=4,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "17. Club Subwoofer — качающий клубный саб 55 Гц + верх",
        label_en: "17. Club Subwoofer — 55Hz club sub + crisp highs",
        suffix: "_club_sub",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=120,bass=g=18:f=55:w=0.6,asoftclip=type=tanh,volume=3dB[b];[high]highpass=f=120,treble=g=2:f=8000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "18. Nuclear Bass Overload — ядерный перегруз на низах",
        label_en: "18. Nuclear Bass Overload — extreme low-end clipping",
        suffix: "_nuclear_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=160,bass=g=30:f=80:w=0.8,volume=12dB,asoftclip=type=hard:threshold=0.9:output=0.98:oversample=4[b];[high]highpass=f=160[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "19. Radio / Walkie-Talkie — рация и телефонный фильтр",
        label_en: "19. Radio / Walkie-Talkie — narrow radio/phone filter",
        suffix: "_radio",
        filter_flag: "-af",
        filter_expr: "highpass=f=400,lowpass=f=2800,asoftclip=type=tanh,volume=6dB,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "20. Chipmunk / Helium + Bass — писклявый голос, темп прежний",
        label_en: "20. Chipmunk / Helium + Bass — high pitch, same tempo",
        suffix: "_chipmunk",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*1.45,aresample=44100,atempo=0.69,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "21. Double Speed (2x) + Bass — турбо-ускорение x2",
        label_en: "21. Double Speed (2x) + Bass — turbo 2x speed",
        suffix: "_2x_speed",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*2.0,aresample=44100,bass=g=14:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "22. Super Slowed (0.65x) — ультра-замедление + глубокое эхо",
        label_en: "22. Super Slowed (0.65x) — ultra slowed + deep reverb",
        suffix: "_super_slowed",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.65,aresample=44100,bass=g=14:f=65:w=0.6,aecho=0.8:0.9:90|150:0.4|0.3,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "23. Tremolo Helicopter — пульсирующий вертолёт + бас",
        label_en: "23. Tremolo Helicopter — pulsing chopper + bass",
        suffix: "_tremolo",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=75:w=0.6,tremolo=f=8:d=0.75,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "24. Vinyl Lo-Fi Warmth — тёплый винил + мягкий бас",
        label_en: "24. Vinyl Lo-Fi Warmth — warm vinyl + soft bass",
        suffix: "_vinyl_lofi",
        filter_flag: "-af",
        filter_expr: "lowpass=f=6500,bass=g=8:f=85:w=0.7,asoftclip=type=tanh,alimiter=limit=0.95",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Mp3,
    Flac,
    Wav16,
    Wav32f,
    Ogg,
    M4a,
    Opus,
}

impl OutputFormat {
    const ALL: &[Self] = &[
        Self::Mp3,
        Self::Flac,
        Self::Wav16,
        Self::Wav32f,
        Self::Ogg,
        Self::M4a,
        Self::Opus,
    ];

    fn ext(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
            Self::Wav16 | Self::Wav32f => "wav",
            Self::Ogg => "ogg",
            Self::M4a => "m4a",
            Self::Opus => "opus",
        }
    }

    fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Mp3, _) => "MP3 (320 kbps)",
            (Self::Flac, Lang::Ru) => "FLAC (без потерь)",
            (Self::Flac, Lang::En) => "FLAC (lossless)",
            (Self::Wav16, Lang::Ru) => "WAV (16-bit, без сжатия)",
            (Self::Wav16, Lang::En) => "WAV (16-bit PCM)",
            (Self::Wav32f, Lang::Ru) => "WAV (32-bit float, без потолка)",
            (Self::Wav32f, Lang::En) => "WAV (32-bit float)",
            (Self::Ogg, _) => "OGG (Vorbis)",
            (Self::M4a, _) => "M4A (AAC 256 kbps)",
            (Self::Opus, _) => "OPUS (192 kbps)",
        }
    }

    fn codec_args(self) -> &'static [&'static str] {
        match self {
            Self::Mp3 => &["-b:a", "320k"],
            Self::Flac => &["-c:a", "flac"],
            Self::Wav16 => &["-c:a", "pcm_s16le"],
            Self::Wav32f => &["-c:a", "pcm_f32le"],
            Self::Ogg => &["-c:a", "libvorbis", "-q:a", "6"],
            Self::M4a => &["-c:a", "aac", "-b:a", "256k"],
            Self::Opus => &["-c:a", "libopus", "-b:a", "192k"],
        }
    }
}

fn find_ffmpeg_in_dir(dir: &std::path::Path, depth: u8) -> Option<PathBuf> {
    let direct = dir.join("ffmpeg.exe");
    if direct.is_file() {
        return Some(direct);
    }
    if depth == 0 {
        return None;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return None;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_ffmpeg_in_dir(&path, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join("ffmpeg.exe");
            if local.is_file() {
                return Some(local);
            }
        }
    }
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("ffmpeg.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    let mut candidates: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"),
        PathBuf::from(r"C:\ffmpeg\ffmpeg.exe"),
        PathBuf::from(r"C:\Program Files\ffmpeg\bin\ffmpeg.exe"),
        PathBuf::from(r"C:\Program Files (x86)\ffmpeg\bin\ffmpeg.exe"),
        PathBuf::from(r"C:\ProgramData\chocolatey\bin\ffmpeg.exe"),
    ];
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(&local_app_data).join("Microsoft").join("WinGet");
        candidates.push(base.join("Links").join("ffmpeg.exe"));
        let pkgs = base.join("Packages");
        if pkgs.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&pkgs) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .map(|n| n.to_ascii_lowercase().contains("ffmpeg"))
                            .unwrap_or(false)
                    {
                        if let Some(found) = find_ffmpeg_in_dir(&p, 3) {
                            return Some(found);
                        }
                    }
                }
            }
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(&profile);
        candidates.push(home.join("scoop").join("shims").join("ffmpeg.exe"));
        let downloads = home.join("Downloads");
        if downloads.is_dir() {
            if let Ok(entries) = std::fs::read_dir(&downloads) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .map(|n| n.to_ascii_lowercase().contains("ffmpeg"))
                            .unwrap_or(false)
                    {
                        if let Some(found) = find_ffmpeg_in_dir(&p, 2) {
                            return Some(found);
                        }
                    }
                }
            }
        }
    }

    candidates.into_iter().find(|p| p.is_file())
}

fn scan_exe_folder() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe() else {
        return Vec::new();
    };
    let Some(dir) = exe.parent() else {
        return Vec::new();
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| is_supported_audio(p))
        .collect();
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    files
}

struct BassBoostApp {
    lang: Lang,
    ffmpeg: Option<PathBuf>,
    input_path: String,
    folder_tracks: Vec<PathBuf>,
    selected_folder_idx: Option<usize>,
    selected_mode: usize,
    mode_search: String,
    format: OutputFormat,
    status: String,
    is_processing: bool,
    last_output: Option<PathBuf>,
    rx: Option<Receiver<Result<PathBuf, String>>>,
}

impl BassBoostApp {
    fn new() -> Self {
        let folder_tracks = scan_exe_folder();
        let initial_path = std::env::args()
            .nth(1)
            .filter(|s| !s.trim().is_empty())
            .or_else(|| folder_tracks.first().map(|p| p.display().to_string()))
            .unwrap_or_default();

        Self {
            lang: Lang::Ru,
            ffmpeg: find_ffmpeg(),
            input_path: initial_path,
            folder_tracks,
            selected_folder_idx: None,
            selected_mode: 2,
            mode_search: String::new(),
            format: OutputFormat::Mp3,
            status: "Перетащи трек в окно или выбери файл".to_owned(),
            is_processing: false,
            last_output: None,
            rx: None,
        }
    }

    fn t(&self, ru: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }

    fn refresh_folder(&mut self) {
        self.folder_tracks = scan_exe_folder();
        self.selected_folder_idx = None;
    }

    fn start_processing(&mut self, ctx: &egui::Context) {
        let raw = self.input_path.trim().trim_matches('"');
        if raw.is_empty() {
            self.status = self
                .t(
                    "Сначала выбери или перетащи трек!",
                    "Select or drop an audio file first!",
                )
                .to_owned();
            return;
        }
        let input = PathBuf::from(raw);
        if !input.exists() {
            self.status = format!(
                "{}: {}",
                self.t("Файл не найден", "File not found"),
                input.display()
            );
            return;
        }
        if !is_supported_audio(&input) {
            self.status = self
                .t(
                    "Ошибка: это не поддерживаемый аудио/видео файл!",
                    "Error: unsupported file format!",
                )
                .to_owned();
            return;
        }
        let Some(ffmpeg) = self.ffmpeg.clone().or_else(find_ffmpeg) else {
            self.status = self
                .t(
                    "FFmpeg не найден! Нажми «Указать ffmpeg.exe» или положи его рядом с программой.",
                    "FFmpeg not found! Click 'Locate ffmpeg.exe' or place it next to the app.",
                )
                .to_owned();
            return;
        };
        self.ffmpeg = Some(ffmpeg.clone());

        let mode = &MODES[self.selected_mode];
        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let output = input.with_file_name(format!("{}{}.{}", stem, mode.suffix, self.format.ext()));

        let filter_flag = mode.filter_flag.to_owned();
        let filter_expr = mode.filter_expr.to_owned();
        let codec_args: Vec<String> = self
            .format
            .codec_args()
            .iter()
            .map(|s| (*s).to_owned())
            .collect();

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.is_processing = true;
        self.last_output = None;
        self.status = self.t("Обработка...", "Processing...").to_owned();

        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let mut cmd = Command::new(&ffmpeg);
            #[cfg(target_os = "windows")]
            cmd.creation_flags(0x08000000);

            cmd.arg("-y")
                .arg("-i")
                .arg(&input)
                .arg(&filter_flag)
                .arg(&filter_expr);
            for arg in codec_args {
                cmd.arg(arg);
            }
            cmd.arg(&output);

            let res = match cmd.output() {
                Ok(out) if out.status.success() => Ok(output),
                Ok(out) => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let tail = err
                        .lines()
                        .rev()
                        .take(4)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n");
                    Err(if tail.is_empty() {
                        "FFmpeg error".to_owned()
                    } else {
                        tail
                    })
                }
                Err(e) => Err(format!("Failed to launch ffmpeg: {e}")),
            };
            let _ = tx.send(res);
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for BassBoostApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            if let Ok(result) = rx.try_recv() {
                self.is_processing = false;
                self.rx = None;
                match result {
                    Ok(out) => {
                        self.status = format!(
                            "{}: {}",
                            self.t("Готово", "Done"),
                            out.file_name().and_then(|s| s.to_str()).unwrap_or("")
                        );
                        self.last_output = Some(out);
                        self.refresh_folder();
                    }
                    Err(err) => {
                        self.status = format!("{}: {err}", self.t("Ошибка", "Error"));
                    }
                }
            }
        }

        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(first) = dropped.first() {
            if is_supported_audio(first) {
                self.input_path = first.display().to_string();
                self.status = format!(
                    "{}: {}",
                    self.t("Выбран", "Selected"),
                    first.file_name().and_then(|s| s.to_str()).unwrap_or("")
                );
            } else {
                self.status = self
                    .t(
                        "Отклонено: можно кидать только аудио/видео файлы!",
                        "Rejected: only audio/video files are supported!",
                    )
                    .to_owned();
            }
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .fill(egui::Color32::from_rgb(20, 23, 32))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Cobalt interactive ASCII wave banner
                let (banner_rect, banner_resp) =
                    ui.allocate_exact_size(egui::vec2(ui.available_width(), 52.0), egui::Sense::hover());
                {
                    let painter = ui.painter_at(banner_rect);
                    painter.rect_filled(
                        banner_rect,
                        egui::CornerRadius::same(6),
                        egui::Color32::from_rgb(14, 17, 24),
                    );
                    painter.rect_stroke(
                        banner_rect,
                        egui::CornerRadius::same(6),
                        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(44, 51, 70)),
                        egui::StrokeKind::Inside,
                    );

                    let glyphs = [' ', '.', ':', '-', '=', '+', '*', '#'];
                    let colors = [
                        egui::Color32::from_rgb(35, 50, 82),
                        egui::Color32::from_rgb(52, 82, 140),
                        egui::Color32::from_rgb(74, 134, 247),
                        egui::Color32::from_rgb(138, 184, 255),
                    ];
                    let t = ctx.input(|i| i.time) as f32 * if self.is_processing { 4.5 } else { 1.4 };
                    let hover_pos = banner_resp.hover_pos();
                    let cw = 8.0_f32;
                    let ch = 14.0_f32;
                    let cols = ((banner_rect.width() - 12.0) / cw) as i32;
                    let rows = 3_i32;

                    for r in 0..rows {
                        for c in 0..cols {
                            let x = banner_rect.left() + 6.0 + c as f32 * cw;
                            let y = banner_rect.top() + 5.0 + r as f32 * ch;
                            let nx = c as f32 / cols.max(1) as f32;
                            let ny = r as f32 / 2.0;
                            let wave = (nx * 10.0 - t).sin() * (ny * 3.0 + t * 0.4).cos();
                            let mut density = (0.45 + wave * 0.45) * if nx > 0.45 { 1.0 } else { 0.6 };
                            if let Some(hp) = hover_pos {
                                let d = ((x - hp.x).powi(2) + (y - hp.y).powi(2)).sqrt();
                                if d < 90.0 {
                                    density += (1.0 - d / 90.0) * 0.6;
                                }
                            }
                            density = density.clamp(0.0, 1.0);
                            if density < 0.22 {
                                continue;
                            }
                            let gi = ((density * glyphs.len() as f32) as usize).min(glyphs.len() - 1);
                            let ci = ((density * colors.len() as f32) as usize).min(colors.len() - 1);
                            let mut buf = [0u8; 4];
                            let s = glyphs[gi].encode_utf8(&mut buf);
                            painter.text(
                                egui::pos2(x, y),
                                egui::Align2::LEFT_TOP,
                                s,
                                egui::FontId::monospace(11.0),
                                colors[ci],
                            );
                        }
                    }
                }
                if banner_resp.hovered() || self.is_processing {
                    ctx.request_repaint();
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("BassBoost Studio")
                            .color(egui::Color32::from_rgb(238, 242, 251))
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(self.lang == Lang::En, "EN").clicked() {
                            self.lang = Lang::En;
                            if !self.is_processing && self.last_output.is_none() {
                                self.status = "Drag & drop an audio file or browse below".to_owned();
                            }
                        }
                        if ui.selectable_label(self.lang == Lang::Ru, "RU").clicked() {
                            self.lang = Lang::Ru;
                            if !self.is_processing && self.last_output.is_none() {
                                self.status = "Перетащи трек в окно или выбери файл".to_owned();
                            }
                        }
                    });
                });

            ui.label(
                egui::RichText::new(self.t(
                    "Перетащи аудиофайл прямо в окно или выбери ниже",
                    "Drag and drop an audio file here or choose below",
                ))
                .small()
                .color(egui::Color32::GRAY),
            );
            ui.add_space(10.0);

            // Track selection
            ui.group(|ui| {
                ui.label(egui::RichText::new(self.t("1. Трек", "1. Track")).strong());
                let hint = self.t("Путь к аудиофайлу...", "Path to audio file...");
                let browse_lbl = self.t("Выбрать файл...", "Browse...");
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(browse_lbl).clicked() {
                            if let Some(file) = rfd::FileDialog::new()
                                .add_filter("Audio / Video", AUDIO_EXTS)
                                .pick_file()
                            {
                                self.input_path = file.display().to_string();
                                self.status = format!(
                                    "{}: {}",
                                    self.t("Выбран", "Selected"),
                                    file.file_name().and_then(|s| s.to_str()).unwrap_or("")
                                );
                            }
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.input_path)
                                .desired_width(f32::INFINITY)
                                .hint_text(hint),
                        );
                    });
                });

                let refresh_lbl = self.t("Обновить", "Refresh");
                ui.horizontal(|ui| {
                    ui.label(self.t("Из папки:", "From folder:"));
                    let empty_msg = self.t("(нет треков рядом с .exe)", "(no tracks next to .exe)");
                    let pick_msg = self.t("Выбери трек из папки...", "Pick a track from folder...");
                    let selected_text = self
                        .selected_folder_idx
                        .and_then(|idx| self.folder_tracks.get(idx))
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or(if self.folder_tracks.is_empty() {
                            empty_msg
                        } else {
                            pick_msg
                        })
                        .to_owned();

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(refresh_lbl).clicked() {
                            self.refresh_folder();
                        }
                        egui::ComboBox::from_id_salt("folder_tracks")
                            .selected_text(selected_text)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for (idx, path) in self.folder_tracks.iter().enumerate() {
                                    let name = path
                                        .file_name()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or("unknown");
                                    if ui
                                        .selectable_label(self.selected_folder_idx == Some(idx), name)
                                        .clicked()
                                    {
                                        self.selected_folder_idx = Some(idx);
                                        self.input_path = path.display().to_string();
                                    }
                                }
                            });
                    });
                });
            });

            ui.add_space(6.0);

            // Modes
            ui.group(|ui| {
                let search_hint = self.t(
                    "Умный поиск режима (напр. phonk, саб, 8d)...",
                    "Smart search (e.g. phonk, sub, 8d)...",
                );
                let clear_lbl = self.t("Очистить", "Clear");
                ui.label(
                    egui::RichText::new(self.t(
                        "2. Режим басбуста / эффект (24 режима)",
                        "2. Bass boost / Effect mode (24 presets)",
                    ))
                    .strong(),
                );
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.mode_search.is_empty() && ui.button(clear_lbl).clicked() {
                            self.mode_search.clear();
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.mode_search)
                                .desired_width(f32::INFINITY)
                                .hint_text(search_hint),
                        );
                    });
                });
                let query = self.mode_search.trim().to_lowercase();
                let words: Vec<&str> = query.split_whitespace().collect();
                egui::ScrollArea::vertical()
                    .max_height(225.0)
                    .show(ui, |ui| {
                        let mut any_shown = false;
                        for (idx, mode) in MODES.iter().enumerate() {
                            let label = mode.label(self.lang);
                            if !words.is_empty() {
                                let lower_ru = mode.label_ru.to_lowercase();
                                let lower_en = mode.label_en.to_lowercase();
                                let matches = words
                                    .iter()
                                    .all(|w| lower_ru.contains(w) || lower_en.contains(w));
                                if !matches {
                                    continue;
                                }
                            }
                            any_shown = true;
                            ui.selectable_value(&mut self.selected_mode, idx, label);
                        }
                        if !any_shown {
                            ui.label(
                                egui::RichText::new(self.t("Ничего не найдено", "No matching modes"))
                                    .color(egui::Color32::GRAY),
                            );
                        }
                    });
            });

            ui.add_space(6.0);

            // Format
            ui.group(|ui| {
                ui.label(egui::RichText::new(self.t("3. Формат файла", "3. Output format")).strong());
                let current_fmt_label = self.format.label(self.lang);
                egui::ComboBox::from_id_salt("output_format")
                    .selected_text(current_fmt_label)
                    .width(280.0)
                    .show_ui(ui, |ui| {
                        for &fmt in OutputFormat::ALL {
                            ui.selectable_value(&mut self.format, fmt, fmt.label(self.lang));
                        }
                    });
            });

            ui.add_space(10.0);

            // Actions
            ui.horizontal(|ui| {
                let btn_text = if self.is_processing {
                    self.t("Обработка...", "Processing...")
                } else {
                    self.t("Сделать басбуст!", "Bass Boost!")
                };
                let btn = ui.add_enabled(
                    !self.is_processing,
                    egui::Button::new(
                        egui::RichText::new(btn_text)
                            .size(15.0)
                            .strong()
                            .color(egui::Color32::from_rgb(245, 248, 255)),
                    )
                    .fill(egui::Color32::from_rgb(59, 118, 246))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(40, 82, 185)))
                    .min_size(egui::vec2(180.0, 36.0)),
                );
                if btn.clicked() {
                    self.start_processing(ctx);
                }

                if self.ffmpeg.is_none() {
                    if ui
                        .add(
                            egui::Button::new(self.t("Указать ffmpeg.exe...", "Locate ffmpeg.exe..."))
                                .min_size(egui::vec2(140.0, 36.0)),
                        )
                        .clicked()
                    {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("ffmpeg.exe", &["exe"])
                            .pick_file()
                        {
                            self.ffmpeg = Some(file);
                            self.status = self
                                .t("FFmpeg подключён! Можно жать кнопку.", "FFmpeg connected! Ready.")
                                .to_owned();
                        }
                    }
                }

                if let Some(out) = &self.last_output {
                    if ui
                        .add(
                            egui::Button::new(self.t("Показать в папке", "Show in folder"))
                                .min_size(egui::vec2(130.0, 36.0)),
                        )
                        .clicked()
                    {
                        let _ = Command::new("explorer").arg("/select,").arg(out).spawn();
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(&self.status);
        });

        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            let rect = ctx.screen_rect();
            painter.rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(124, 58, 237, 60),
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                self.t("Отпусти файл сюда!", "Drop file here!"),
                egui::FontId::proportional(24.0),
                egui::Color32::WHITE,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([620.0, 690.0])
        .with_min_inner_size([520.0, 580.0])
        .with_drag_and_drop(true);
    if let Some(icon_data) = icon {
        viewport = viewport.with_icon(icon_data);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "BassBoost Studio",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            let bg = egui::Color32::from_rgb(20, 23, 32);
            let card = egui::Color32::from_rgb(28, 32, 44);
            let well = egui::Color32::from_rgb(14, 17, 24);
            let rule = egui::Color32::from_rgb(46, 54, 74);
            let cobalt = egui::Color32::from_rgb(59, 118, 246);
            let ink = egui::Color32::from_rgb(236, 241, 250);

            visuals.panel_fill = bg;
            visuals.window_fill = card;
            visuals.extreme_bg_color = well;
            visuals.faint_bg_color = card;
            visuals.selection.bg_fill = cobalt;
            visuals.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(138, 184, 255));
            visuals.widgets.noninteractive.bg_fill = card;
            visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, rule);
            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, ink);
            visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(6);
            visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(33, 38, 52);
            visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, rule);
            visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
            visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(42, 49, 68);
            visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, cobalt);
            visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
            visuals.widgets.active.bg_fill = egui::Color32::from_rgb(26, 30, 42);
            visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, cobalt);
            visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);

            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(BassBoostApp::new()))
        }),
    )
}
