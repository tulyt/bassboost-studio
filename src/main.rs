#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

const AUDIO_EXTS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac", "opus", "wma"];

struct Mode {
    label: &'static str,
    suffix: &'static str,
    filter_flag: &'static str,
    filter_expr: &'static str,
}

const MODES: &[Mode] = &[
    Mode {
        label: "1. Clean Bass — сбалансированный бас без клиппинга",
        suffix: "_clean_bass",
        filter_flag: "-af",
        filter_expr: "bass=g=12:f=70:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label: "2. Fat Split-Band — жирный бас, чистый вокал",
        suffix: "_fat_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=140,bass=g=22:f=75:w=0.7,asoftclip=type=tanh,volume=4dB[b];[high]highpass=f=140[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label: "3. Hard No-Limit — жёсткий бас без лимитера",
        suffix: "_hard_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=140,bass=g=24:f=75:w=0.7,asoftclip=type=tanh,volume=6dB[b];[high]highpass=f=140[h];[b][h]amix=inputs=2:normalize=0",
    },
    Mode {
        label: "4. Sub-Bass Earthquake — глубокий саб 45 Гц",
        suffix: "_sub_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=90,bass=g=26:f=45:w=0.6,asoftclip=type=tanh,volume=7dB[b];[high]highpass=f=90[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label: "5. Phonk / Drift Bass — насыщенный удар + яркие высокие",
        suffix: "_phonk_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=180,bass=g=22:f=95:w=0.8,asoftclip=type=cubic,volume=8dB[b];[high]highpass=f=180,treble=g=4:f=5000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label: "6. Mega V-Shape — жирный бас + звонкие высокие",
        suffix: "_vshape",
        filter_flag: "-af",
        filter_expr: "bass=g=16:f=75:w=0.6,treble=g=6:f=6000,alimiter=limit=0.96",
    },
    Mode {
        label: "7. Extreme Earrape — максимальный перегруз без щелчков",
        suffix: "_earrape",
        filter_flag: "-af",
        filter_expr: "bass=g=26:f=90:w=0.7,volume=10dB,asoftclip=type=hard:threshold=0.9:output=0.95:oversample=4",
    },
    Mode {
        label: "8. Max Loud Brickwall — экстремальная громкость в потолок 0 dBFS",
        suffix: "_brickwall",
        filter_flag: "-af",
        filter_expr: "bass=g=22:f=85:w=0.7,treble=g=10:f=3000,compand=attacks=0:decays=0.05:points=-80/-80|-35/-10|-15/-1|0/0,volume=22dB,asoftclip=type=tanh:threshold=0.8:output=1.0:oversample=4",
    },
    Mode {
        label: "9. Slowed + Reverb — замедление 0.85x + эхо + бас",
        suffix: "_slowed_reverb",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.85,aresample=44100,bass=g=10:f=70:w=0.6,aecho=0.8:0.88:60|90:0.35|0.25,alimiter=limit=0.95",
    },
    Mode {
        label: "10. Nightcore + Bass — ускорение 1.25x + бас",
        suffix: "_nightcore",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*1.25,aresample=44100,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label: "11. 8D Audio + Bass — звук вокруг головы + реверб",
        suffix: "_8d_bass",
        filter_flag: "-af",
        filter_expr: "bass=g=12:f=75:w=0.6,apulsator=hz=0.125,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95",
    },
    Mode {
        label: "12. Deep Demon + Bass — низкий голос, темп прежний",
        suffix: "_demon",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.72,aresample=44100,atempo=1.38,bass=g=16:f=75:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label: "13. Vaporwave Underwater — под водой + замедление 0.9x",
        suffix: "_underwater",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.9,aresample=44100,lowpass=f=900,bass=g=14:f=70:w=0.6,aecho=0.8:0.85:50:0.3,alimiter=limit=0.95",
    },
    Mode {
        label: "14. Concert Stadium — огромный зал + мощный саб",
        suffix: "_stadium",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=70:w=0.6,aecho=0.8:0.9:80|140|220:0.4|0.3|0.2,alimiter=limit=0.95",
    },
    Mode {
        label: "15. Car Trunk — глухой бас из багажника / за стеной",
        suffix: "_car_trunk",
        filter_flag: "-af",
        filter_expr: "lowpass=f=180,bass=g=20:f=70:w=0.6,asoftclip=type=tanh,alimiter=limit=0.95",
    },
    Mode {
        label: "16. Bitcrush Retro — лоу-фай 6-бит перегруз + бас",
        suffix: "_bitcrush",
        filter_flag: "-af",
        filter_expr: "bass=g=15:f=80:w=0.6,acrusher=bits=6:samples=4,alimiter=limit=0.95",
    },
    Mode {
        label: "17. Club Subwoofer — качающий клубный саб 55 Гц + верх",
        suffix: "_club_sub",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=120,bass=g=18:f=55:w=0.6,asoftclip=type=tanh,volume=3dB[b];[high]highpass=f=120,treble=g=2:f=8000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label: "18. Nuclear Bass Overload — ядерный перегруз на низах",
        suffix: "_nuclear_bass",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=160,bass=g=30:f=80:w=0.8,volume=12dB,asoftclip=type=hard:threshold=0.9:output=0.98:oversample=4[b];[high]highpass=f=160[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label: "19. Radio / Walkie-Talkie — рация и телефонный фильтр",
        suffix: "_radio",
        filter_flag: "-af",
        filter_expr: "highpass=f=400,lowpass=f=2800,asoftclip=type=tanh,volume=6dB,alimiter=limit=0.95",
    },
    Mode {
        label: "20. Chipmunk / Helium + Bass — писклявый голос, темп прежний",
        suffix: "_chipmunk",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*1.45,aresample=44100,atempo=0.69,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label: "21. Double Speed (2x) + Bass — турбо-ускорение x2",
        suffix: "_2x_speed",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*2.0,aresample=44100,bass=g=14:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label: "22. Super Slowed (0.65x) — ультра-замедление + глубокое эхо",
        suffix: "_super_slowed",
        filter_flag: "-af",
        filter_expr: "asetrate=44100*0.65,aresample=44100,bass=g=14:f=65:w=0.6,aecho=0.8:0.9:90|150:0.4|0.3,alimiter=limit=0.95",
    },
    Mode {
        label: "23. Tremolo Helicopter — пульсирующий вертолёт + бас",
        suffix: "_tremolo",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=75:w=0.6,tremolo=f=8:d=0.75,alimiter=limit=0.95",
    },
    Mode {
        label: "24. Vinyl Lo-Fi Warmth — тёплый винил + мягкий бас",
        suffix: "_vinyl_lofi",
        filter_flag: "-af",
        filter_expr: "lowpass=f=6500,bass=g=8:f=85:w=0.7,asoftclip=type=tanh,alimiter=limit=0.95",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum OutputFormat {
    Mp3,
    Flac,
    Wav,
}

impl OutputFormat {
    fn ext(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
            Self::Wav => "wav",
        }
    }

    fn codec_args(self) -> &'static [&'static str] {
        match self {
            Self::Mp3 => &["-b:a", "320k"],
            Self::Flac => &["-c:a", "flac"],
            Self::Wav => &["-c:a", "pcm_s16le"],
        }
    }
}

fn find_ffmpeg() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join("ffmpeg.exe");
            if local.exists() {
                return Some(local);
            }
        }
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let winget = PathBuf::from(local_app_data)
            .join("Microsoft")
            .join("WinGet")
            .join("Links")
            .join("ffmpeg.exe");
        if winget.exists() {
            return Some(winget);
        }
    }
    Some(PathBuf::from("ffmpeg"))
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
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
                    .unwrap_or(false)
        })
        .collect();
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    files
}

struct BassBoostApp {
    ffmpeg: Option<PathBuf>,
    input_path: String,
    folder_tracks: Vec<PathBuf>,
    selected_folder_idx: Option<usize>,
    selected_mode: usize,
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
            ffmpeg: find_ffmpeg(),
            input_path: initial_path,
            folder_tracks,
            selected_folder_idx: None,
            selected_mode: 2, // Default: 3. Hard No-Limit
            format: OutputFormat::Mp3,
            status: "Перетащи трек в окно или выбери файл".to_owned(),
            is_processing: false,
            last_output: None,
            rx: None,
        }
    }

    fn refresh_folder(&mut self) {
        self.folder_tracks = scan_exe_folder();
        self.selected_folder_idx = None;
    }

    fn start_processing(&mut self, ctx: &egui::Context) {
        let raw = self.input_path.trim().trim_matches('"');
        if raw.is_empty() {
            self.status = "Сначала выбери или перетащи трек!".to_owned();
            return;
        }
        let input = PathBuf::from(raw);
        if !input.exists() {
            self.status = format!("Файл не найден: {}", input.display());
            return;
        }
        let Some(ffmpeg) = self.ffmpeg.clone() else {
            self.status = "FFmpeg не найден!".to_owned();
            return;
        };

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
        self.status = "Обработка...".to_owned();

        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let mut cmd = Command::new(&ffmpeg);
            #[cfg(target_os = "windows")]
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW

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
                    let tail = err.lines().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
                    Err(if tail.is_empty() { "Ошибка FFmpeg".to_owned() } else { tail })
                }
                Err(e) => Err(format!("Не удалось запустить ffmpeg: {e}")),
            };
            let _ = tx.send(res);
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for BassBoostApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll background worker
        if let Some(rx) = &self.rx {
            if let Ok(result) = rx.try_recv() {
                self.is_processing = false;
                self.rx = None;
                match result {
                    Ok(out) => {
                        self.status = format!(
                            "Готово: {}",
                            out.file_name().and_then(|s| s.to_str()).unwrap_or("")
                        );
                        self.last_output = Some(out);
                        self.refresh_folder();
                    }
                    Err(err) => {
                        self.status = format!("Ошибка: {err}");
                    }
                }
            }
        }

        // Handle native Drag & Drop
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(first) = dropped.first() {
            self.input_path = first.display().to_string();
            self.status = format!(
                "Выбран: {}",
                first.file_name().and_then(|s| s.to_str()).unwrap_or("")
            );
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("BassBoost Studio (Rust)");
            ui.label(
                egui::RichText::new("Перетащи аудиофайл прямо в окно или выбери ниже")
                    .small()
                    .color(egui::Color32::GRAY),
            );
            ui.add_space(10.0);

            // Track selection
            ui.group(|ui| {
                ui.label(egui::RichText::new("1. Трек").strong());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.input_path)
                            .desired_width(f32::INFINITY)
                            .hint_text("Путь к аудиофайлу..."),
                    );
                    if ui.button("Выбрать файл...").clicked() {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("Audio", AUDIO_EXTS)
                            .pick_file()
                        {
                            self.input_path = file.display().to_string();
                            self.status = format!(
                                "Выбран: {}",
                                file.file_name().and_then(|s| s.to_str()).unwrap_or("")
                            );
                        }
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Из папки:");
                    let selected_text = self
                        .selected_folder_idx
                        .and_then(|idx| self.folder_tracks.get(idx))
                        .and_then(|p| p.file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or(if self.folder_tracks.is_empty() {
                            "(нет треков рядом с .exe)"
                        } else {
                            "Выбери трек из папки..."
                        });

                    egui::ComboBox::from_id_salt("folder_tracks")
                        .selected_text(selected_text)
                        .width(360.0)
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

                    if ui.button("Обновить").clicked() {
                        self.refresh_folder();
                    }
                });
            });

            ui.add_space(6.0);

            // Modes
            ui.group(|ui| {
                ui.label(egui::RichText::new("2. Режим басбуста / эффект").strong());
                egui::ScrollArea::vertical()
                    .max_height(250.0)
                    .show(ui, |ui| {
                        for (idx, mode) in MODES.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_mode, idx, mode.label);
                        }
                    });
            });

            ui.add_space(6.0);

            // Format
            ui.group(|ui| {
                ui.label(egui::RichText::new("3. Формат файла").strong());
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.format, OutputFormat::Mp3, "MP3 (320 kbps)");
                    ui.radio_value(&mut self.format, OutputFormat::Flac, "FLAC (без потерь)");
                    ui.radio_value(&mut self.format, OutputFormat::Wav, "WAV (без сжатия)");
                });
            });

            ui.add_space(10.0);

            // Actions
            ui.horizontal(|ui| {
                let btn = ui.add_enabled(
                    !self.is_processing,
                    egui::Button::new(
                        egui::RichText::new(if self.is_processing {
                            "Обработка..."
                        } else {
                            "Сделать басбуст!"
                        })
                        .size(15.0)
                        .strong(),
                    )
                    .min_size(egui::vec2(180.0, 36.0)),
                );
                if btn.clicked() {
                    self.start_processing(ctx);
                }

                if let Some(out) = &self.last_output {
                    if ui
                        .add(egui::Button::new("Показать в папке").min_size(egui::vec2(130.0, 36.0)))
                        .clicked()
                    {
                        let _ = Command::new("explorer")
                            .arg("/select,")
                            .arg(out)
                            .spawn();
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(&self.status);
        });

        // Visual drag-hover overlay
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
                "Отпусти файл сюда!",
                egui::FontId::proportional(24.0),
                egui::Color32::WHITE,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([600.0, 640.0])
        .with_min_inner_size([520.0, 540.0])
        .with_drag_and_drop(true);
    if let Some(icon_data) = icon {
        viewport = viewport.with_icon(icon_data);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "BassBoost Studio (Rust)",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(BassBoostApp::new()))
        }),
    )
}
