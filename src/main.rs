#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Md3Theme {
    Lilac,
    Ocean,
    Cyan,
    Mint,
    Emerald,
    Gold,
    Orange,
    Peach,
    Crimson,
    Mono,
    Frost,
}

impl Md3Theme {
    const ALL: &[Self] = &[
        Self::Lilac,
        Self::Ocean,
        Self::Cyan,
        Self::Mint,
        Self::Emerald,
        Self::Gold,
        Self::Orange,
        Self::Peach,
        Self::Crimson,
        Self::Mono,
        Self::Frost,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Lilac => "lilac",
            Self::Ocean => "ocean",
            Self::Cyan => "cyan",
            Self::Mint => "mint",
            Self::Emerald => "emerald",
            Self::Gold => "gold",
            Self::Orange => "orange",
            Self::Peach => "peach",
            Self::Crimson => "crimson",
            Self::Mono => "mono",
            Self::Frost => "frost",
        }
    }

    fn from_str(s: &str) -> Self {
        match s.trim() {
            "ocean" => Self::Ocean,
            "cyan" => Self::Cyan,
            "mint" => Self::Mint,
            "emerald" => Self::Emerald,
            "gold" => Self::Gold,
            "orange" => Self::Orange,
            "peach" => Self::Peach,
            "crimson" => Self::Crimson,
            "mono" => Self::Mono,
            "frost" => Self::Frost,
            _ => Self::Lilac,
        }
    }

    fn colors(self) -> (egui::Color32, egui::Color32, egui::Color32, egui::Color32, egui::Color32, egui::Color32, egui::Color32, egui::Color32) {
        // (bg, surface, well, bar_bg, accent, on_primary, secondary_container, on_secondary_container)
        match self {
            Self::Lilac => (
                egui::Color32::from_rgb(20, 18, 24),
                egui::Color32::from_rgb(33, 31, 38),
                egui::Color32::from_rgb(43, 41, 48),
                egui::Color32::from_rgb(29, 27, 32),
                egui::Color32::from_rgb(208, 188, 255),
                egui::Color32::from_rgb(56, 30, 114),
                egui::Color32::from_rgb(74, 68, 88),
                egui::Color32::from_rgb(232, 222, 248),
            ),
            Self::Ocean => (
                egui::Color32::from_rgb(17, 19, 24),
                egui::Color32::from_rgb(29, 32, 38),
                egui::Color32::from_rgb(40, 42, 49),
                egui::Color32::from_rgb(25, 28, 34),
                egui::Color32::from_rgb(168, 199, 250),
                egui::Color32::from_rgb(6, 46, 111),
                egui::Color32::from_rgb(0, 74, 119),
                egui::Color32::from_rgb(211, 227, 253),
            ),
            Self::Cyan => (
                egui::Color32::from_rgb(14, 20, 22),
                egui::Color32::from_rgb(25, 34, 37),
                egui::Color32::from_rgb(35, 45, 49),
                egui::Color32::from_rgb(21, 29, 32),
                egui::Color32::from_rgb(118, 232, 255),
                egui::Color32::from_rgb(0, 54, 66),
                egui::Color32::from_rgb(24, 79, 92),
                egui::Color32::from_rgb(186, 245, 255),
            ),
            Self::Mint => (
                egui::Color32::from_rgb(16, 20, 18),
                egui::Color32::from_rgb(28, 33, 30),
                egui::Color32::from_rgb(38, 43, 40),
                egui::Color32::from_rgb(24, 29, 26),
                egui::Color32::from_rgb(166, 242, 209),
                egui::Color32::from_rgb(0, 56, 38),
                egui::Color32::from_rgb(33, 81, 63),
                egui::Color32::from_rgb(194, 247, 222),
            ),
            Self::Emerald => (
                egui::Color32::from_rgb(15, 21, 15),
                egui::Color32::from_rgb(26, 35, 26),
                egui::Color32::from_rgb(36, 46, 36),
                egui::Color32::from_rgb(22, 30, 22),
                egui::Color32::from_rgb(138, 229, 134),
                egui::Color32::from_rgb(10, 57, 12),
                egui::Color32::from_rgb(38, 82, 39),
                egui::Color32::from_rgb(190, 247, 186),
            ),
            Self::Gold => (
                egui::Color32::from_rgb(21, 19, 14),
                egui::Color32::from_rgb(34, 31, 24),
                egui::Color32::from_rgb(45, 41, 32),
                egui::Color32::from_rgb(29, 26, 20),
                egui::Color32::from_rgb(242, 201, 76),
                egui::Color32::from_rgb(63, 46, 0),
                egui::Color32::from_rgb(82, 68, 32),
                egui::Color32::from_rgb(255, 234, 179),
            ),
            Self::Orange => (
                egui::Color32::from_rgb(23, 18, 14),
                egui::Color32::from_rgb(37, 29, 23),
                egui::Color32::from_rgb(49, 39, 31),
                egui::Color32::from_rgb(32, 25, 20),
                egui::Color32::from_rgb(255, 183, 124),
                egui::Color32::from_rgb(77, 38, 0),
                egui::Color32::from_rgb(99, 61, 29),
                egui::Color32::from_rgb(255, 220, 192),
            ),
            Self::Peach => (
                egui::Color32::from_rgb(24, 18, 17),
                egui::Color32::from_rgb(37, 29, 28),
                egui::Color32::from_rgb(48, 39, 37),
                egui::Color32::from_rgb(32, 25, 24),
                egui::Color32::from_rgb(255, 180, 171),
                egui::Color32::from_rgb(105, 0, 5),
                egui::Color32::from_rgb(92, 63, 59),
                egui::Color32::from_rgb(255, 218, 214),
            ),
            Self::Crimson => (
                egui::Color32::from_rgb(24, 16, 20),
                egui::Color32::from_rgb(38, 26, 32),
                egui::Color32::from_rgb(50, 35, 42),
                egui::Color32::from_rgb(33, 22, 27),
                egui::Color32::from_rgb(255, 140, 178),
                egui::Color32::from_rgb(94, 12, 46),
                egui::Color32::from_rgb(98, 46, 67),
                egui::Color32::from_rgb(255, 216, 228),
            ),
            Self::Mono => (
                egui::Color32::from_rgb(18, 18, 20),
                egui::Color32::from_rgb(30, 30, 34),
                egui::Color32::from_rgb(42, 42, 47),
                egui::Color32::from_rgb(25, 25, 28),
                egui::Color32::from_rgb(224, 224, 230),
                egui::Color32::from_rgb(28, 28, 32),
                egui::Color32::from_rgb(66, 66, 74),
                egui::Color32::from_rgb(240, 240, 245),
            ),
            Self::Frost => (
                egui::Color32::from_rgb(13, 18, 28),
                egui::Color32::from_rgb(23, 31, 46),
                egui::Color32::from_rgb(32, 43, 62),
                egui::Color32::from_rgb(18, 25, 38),
                egui::Color32::from_rgb(186, 230, 255),
                egui::Color32::from_rgb(10, 38, 66),
                egui::Color32::from_rgb(34, 62, 94),
                egui::Color32::from_rgb(224, 244, 255),
            ),
        }
    }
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
        filter_expr: "aresample=44100,asetrate=44100*0.85,aresample=44100,bass=g=10:f=70:w=0.6,aecho=0.8:0.88:60|90:0.35|0.25,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "10. Nightcore + Bass — ускорение 1.25x + бас",
        label_en: "10. Nightcore + Bass — 1.25x speed + punchy bass",
        suffix: "_nightcore",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*1.25,aresample=44100,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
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
        filter_expr: "aresample=44100,asetrate=44100*0.72,aresample=44100,atempo=1.38,bass=g=16:f=75:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "13. Vaporwave Underwater — под водой + замедление 0.9x",
        label_en: "13. Vaporwave Underwater — muffled underwater + 0.9x",
        suffix: "_underwater",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*0.9,aresample=44100,lowpass=f=900,bass=g=14:f=70:w=0.6,aecho=0.8:0.85:50:0.3,alimiter=limit=0.95",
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
        filter_expr: "aresample=44100,asetrate=44100*1.45,aresample=44100,atempo=0.69,bass=g=12:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "21. Double Speed (2x) + Bass — турбо-ускорение x2",
        label_en: "21. Double Speed (2x) + Bass — turbo 2x speed",
        suffix: "_2x_speed",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*2.0,aresample=44100,bass=g=14:f=80:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "22. Super Slowed (0.65x) — ультра-замедление + глубокое эхо",
        label_en: "22. Super Slowed (0.65x) — ultra slowed + deep reverb",
        suffix: "_super_slowed",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*0.65,aresample=44100,bass=g=14:f=65:w=0.6,aecho=0.8:0.9:90|150:0.4|0.3,alimiter=limit=0.95",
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
    Mode {
        label_ru: "25. Ultra Sub Drop 35Hz — инфра-сабвуфер на 35 Гц",
        label_en: "25. Ultra Sub Drop 35Hz — extreme 35Hz infra-sub",
        suffix: "_sub_35hz",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=75,bass=g=28:f=35:w=0.6,asoftclip=type=tanh,volume=8dB[b];[high]highpass=f=75[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "26. Hardstyle Kick Boost — жёсткий ударный панч 110 Гц",
        label_en: "26. Hardstyle Kick Boost — hard 110Hz punchy kick",
        suffix: "_hardstyle",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=220,bass=g=24:f=110:w=0.7,asoftclip=type=hard:threshold=0.85:output=0.95:oversample=4,volume=6dB[b];[high]highpass=f=220,treble=g=4:f=6000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.98",
    },
    Mode {
        label_ru: "27. Meme Distortion Chaos — цифровой 5-бит хаос + бас",
        label_en: "27. Meme Distortion Chaos — 5-bit digital chaos + bass",
        suffix: "_meme_chaos",
        filter_flag: "-af",
        filter_expr: "bass=g=28:f=95:w=0.8,acrusher=bits=5:samples=6,volume=14dB,asoftclip=type=hard:threshold=0.9:output=0.98:oversample=4",
    },
    Mode {
        label_ru: "28. Trap 808 Boost — жирный 808-й бас 55 Гц",
        label_en: "28. Trap 808 Boost — fat 55Hz 808 sub bass",
        suffix: "_808_boost",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=110,bass=g=20:f=55:w=0.5,asoftclip=type=cubic,volume=5dB[b];[high]highpass=f=110[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.97",
    },
    Mode {
        label_ru: "29. Nightcore Extreme (1.45x) — гипер-ускорение + бас",
        label_en: "29. Nightcore Extreme (1.45x) — hyper speed + bass",
        suffix: "_nightcore_x",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*1.45,aresample=44100,bass=g=14:f=85:w=0.6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "30. Deep Cave Echo — глубокая пещера + длинное эхо",
        label_en: "30. Deep Cave Echo — deep cave reverb + sub bass",
        suffix: "_cave_echo",
        filter_flag: "-af",
        filter_expr: "bass=g=16:f=65:w=0.6,aecho=0.8:0.9:120|240|360:0.45|0.35|0.25,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "31. Chorus Wide Stereo — широкое стерео + плотный бас",
        label_en: "31. Chorus Wide Stereo — wide stereo chorus + bass",
        suffix: "_chorus_wide",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=75:w=0.6,chorus=0.5:0.9:50|60|40:0.4|0.32|0.3:0.25|0.4|0.3:2|2.3|1.3,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "32. Flanger Psychedelic — психоделический флэнжер + бас",
        label_en: "32. Flanger Psychedelic — psychedelic flanger + bass",
        suffix: "_flanger",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=75:w=0.6,flanger=delay=4:depth=5:regen=40:speed=0.5,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "33. 1-Bit Atari Noise — 1-битный дикий шум + бас",
        label_en: "33. 1-Bit Atari Noise — extreme 1-bit crunch + bass",
        suffix: "_1bit",
        filter_flag: "-af",
        filter_expr: "bass=g=18:f=85:w=0.6,acrusher=bits=1:samples=12,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "34. 2-Bit Crush Madness — 2-битный жёсткий кранч + бас",
        label_en: "34. 2-Bit Crush Madness — 2-bit heavy crush + bass",
        suffix: "_2bit",
        filter_flag: "-af",
        filter_expr: "bass=g=16:f=80:w=0.6,acrusher=bits=2:samples=10,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "35. 3-Bit Arcade Crunch — 3-битный аркадный звук + бас",
        label_en: "35. 3-Bit Arcade Crunch — 3-bit arcade crunch + bass",
        suffix: "_3bit",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=80:w=0.6,acrusher=bits=3:samples=8,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "36. 4-Bit GameBoy Bass — 4-битный ретро-чиптюн + бас",
        label_en: "36. 4-Bit GameBoy Bass — 4-bit retro chiptune + bass",
        suffix: "_4bit",
        filter_flag: "-af",
        filter_expr: "bass=g=14:f=80:w=0.6,acrusher=bits=4:samples=6,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "37. Slow -> Fast Ramp — сначала медленно, потом разгон",
        label_en: "37. Slow -> Fast Ramp — starts slow, accelerates fast",
        suffix: "_slow_to_fast",
        filter_flag: "-filter_complex",
        filter_expr: "DYNAMIC_SLOW_TO_FAST",
    },
    Mode {
        label_ru: "38. Fast -> Slow Drop — сначала быстро, потом жёсткий слоуд",
        label_en: "38. Fast -> Slow Drop — starts fast, drops into slowed",
        suffix: "_fast_to_slow",
        filter_flag: "-filter_complex",
        filter_expr: "DYNAMIC_FAST_TO_SLOW",
    },
    Mode {
        label_ru: "39. Warm Analog Bass — тёплый аналоговый саб 60 Гц",
        label_en: "39. Warm Analog Bass — warm analog 60Hz sub",
        suffix: "_warm_analog",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=120,bass=g=14:f=60:w=0.5,asoftclip=type=atan,volume=2dB[b];[high]highpass=f=120[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "40. Car Audio 38Hz — автозвук с глубоким пиком 38 Гц",
        label_en: "40. Car Audio 38Hz — deep 38Hz car subwoofer",
        suffix: "_car_38hz",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=95,bass=g=20:f=38:w=0.5,asoftclip=type=tanh,volume=4dB[b];[high]highpass=f=95[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.97",
    },
    Mode {
        label_ru: "41. Studio Punchy Kick — чёткий плотный удар 90 Гц",
        label_en: "41. Studio Punchy Kick — tight 90Hz kick punch",
        suffix: "_punchy_kick",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=160,bass=g=15:f=90:w=0.6,acompressor=threshold=-14dB:ratio=3:attack=5:release=60[b];[high]highpass=f=160[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "42. Deep House Groove — мягкий качающий хаус-бас 65 Гц",
        label_en: "42. Deep House Groove — smooth 65Hz house bass",
        suffix: "_deep_house",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=130,bass=g=16:f=65:w=0.5,asoftclip=type=cubic,volume=3dB[b];[high]highpass=f=130,treble=g=2:f=7000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "43. Tight Sub + Air — сфокусированный саб 50 Гц + воздух",
        label_en: "43. Tight Sub + Air — focused 50Hz sub + airy highs",
        suffix: "_tight_sub",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=100,bass=g=17:f=50:w=0.5,alimiter=limit=0.92[b];[high]highpass=f=100,treble=g=3:f=10000[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
    Mode {
        label_ru: "44. Night Drive Bass — мягкий ночной бас для наушников",
        label_en: "44. Night Drive Bass — smooth late-night headphone bass",
        suffix: "_night_drive",
        filter_flag: "-af",
        filter_expr: "bass=g=11:f=68:w=0.6,treble=g=-2:f=8000,alimiter=limit=0.95",
    },
    Mode {
        label_ru: "45. Winter Lo-Fi Chill — зимний уютный бас + тёплое эхо",
        label_en: "45. Winter Lo-Fi Chill — cozy winter sub + warm echo",
        suffix: "_winter_lofi",
        filter_flag: "-af",
        filter_expr: "aresample=44100,asetrate=44100*0.92,aresample=44100,lowpass=f=6800,bass=g=12:f=62:w=0.6,aecho=0.8:0.86:55|95:0.28|0.20,alimiter=limit=0.94",
    },
    Mode {
        label_ru: "46. Frost Phonk / Ice Sub — ледяной саб 40 Гц + хрустящий верх",
        label_en: "46. Frost Phonk / Ice Sub — icy 40Hz sub + crisp frosted highs",
        suffix: "_frost_phonk",
        filter_flag: "-filter_complex",
        filter_expr: "[0:a]asplit=2[low][high];[low]lowpass=f=130,bass=g=21:f=40:w=0.5,asoftclip=type=tanh,volume=5dB[b];[high]highpass=f=130,treble=g=5:f=7500[h];[b][h]amix=inputs=2:normalize=0,alimiter=limit=0.96",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pan8D {
    Loop,
    LeftToRight,
    RightToLeft,
    LeftOnly,
    RightOnly,
}

impl Pan8D {
    const ALL: &[Self] = &[
        Self::Loop,
        Self::LeftToRight,
        Self::RightToLeft,
        Self::LeftOnly,
        Self::RightOnly,
    ];

    fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Loop, Lang::Ru) => "По кругу (L <-> R)",
            (Self::Loop, Lang::En) => "360 Loop (L <-> R)",
            (Self::LeftToRight, Lang::Ru) => "Старт слева (L -> R)",
            (Self::LeftToRight, Lang::En) => "Start Left (L -> R)",
            (Self::RightToLeft, Lang::Ru) => "Старт справа (R -> L)",
            (Self::RightToLeft, Lang::En) => "Start Right (R -> L)",
            (Self::LeftOnly, Lang::Ru) => "Только левое ухо (Left)",
            (Self::LeftOnly, Lang::En) => "Left Ear Only",
            (Self::RightOnly, Lang::Ru) => "Только правое ухо (Right)",
            (Self::RightOnly, Lang::En) => "Right Ear Only",
        }
    }

    fn build_filter(&self, speed_hz: f32) -> String {
        let hz = speed_hz.clamp(0.05, 2.0);
        match self {
            Self::Loop => format!("bass=g=12:f=75:w=0.6,apulsator=hz={hz:.3}:offset_l=0:offset_r=0.5,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95"),
            Self::LeftToRight => format!("bass=g=12:f=75:w=0.6,apulsator=hz={hz:.3}:offset_l=0.25:offset_r=0.75,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95"),
            Self::RightToLeft => format!("bass=g=12:f=75:w=0.6,apulsator=hz={hz:.3}:offset_l=0.75:offset_r=0.25,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95"),
            Self::LeftOnly => "bass=g=12:f=75:w=0.6,pan=stereo|c0=0.9*c0+0.4*c1|c1=0.2*c1,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95".to_owned(),
            Self::RightOnly => "bass=g=12:f=75:w=0.6,pan=stereo|c0=0.2*c0|c1=0.9*c1+0.4*c0,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95".to_owned(),
        }
    }
}

fn build_drawn_8d_filter(points: &[egui::Pos2], speed_hz: f32) -> String {
    let steps = 16_usize;
    let hz = speed_hz.clamp(0.05, 2.0);
    let mut gains_l = Vec::with_capacity(steps);
    let mut gains_r = Vec::with_capacity(steps);

    for i in 0..steps {
        let idx = (i * points.len()) / steps;
        let pt = points[idx.min(points.len() - 1)];
        let x = pt.x.clamp(-1.0, 1.0); // -1 = left, +1 = right
        let y = pt.y.clamp(-1.0, 1.0); // -1 = front, +1 = back
        let depth = 1.0 - (y.max(0.0) * 0.28);
        let l = ((1.0 - x) * 0.5).powf(1.35).clamp(0.02, 1.0) * depth;
        let r = ((1.0 + x) * 0.5).powf(1.35).clamp(0.02, 1.0) * depth;
        gains_l.push(l);
        gains_r.push(r);
    }

    fn build_piecewise(gains: &[f32], hz: f32) -> String {
        let n = gains.len();
        let mut expr = format!("{:.3}", gains[n - 1]);
        for i in (0..n - 1).rev() {
            let threshold = (i + 1) as f32 / n as f32;
            expr = format!("if(lt(mod(t*{hz:.3},1),{threshold:.4}),{:.3},{expr})", gains[i]);
        }
        expr
    }

    let expr_l = build_piecewise(&gains_l, hz);
    let expr_r = build_piecewise(&gains_r, hz);
    format!(
        "[0:a]aformat=channel_layouts=stereo,asplit=2[l][r];[l]pan=mono|c0=c0,volume='{expr_l}':eval=frame[lo];[r]pan=mono|c0=c1,volume='{expr_r}':eval=frame[ro];[lo][ro]amerge=inputs=2,bass=g=12:f=75:w=0.6,aecho=0.8:0.88:40:0.25,alimiter=limit=0.95"
    )
}

fn probe_duration(ffmpeg: &std::path::Path, input: &std::path::Path) -> Option<f64> {
    let mut cmd = Command::new(ffmpeg);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    let out = cmd
        .args(["-nostdin", "-hide_banner", "-nostats", "-i"])
        .arg(input)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stderr);
    for line in text.lines() {
        if let Some(pos) = line.find("Duration:") {
            let rest = line[pos + 9..].trim();
            if let Some(end) = rest.find(',') {
                let parts: Vec<&str> = rest[..end].trim().split(':').collect();
                if parts.len() == 3 {
                    let h: f64 = parts[0].parse().ok()?;
                    let m: f64 = parts[1].parse().ok()?;
                    let s: f64 = parts[2].parse().ok()?;
                    let total = h * 3600.0 + m * 60.0 + s;
                    if total.is_finite() && total > 0.05 {
                        return Some(total);
                    }
                }
            }
        }
    }
    None
}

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
    // 1. Trusted system / package-manager install paths first (no Downloads scanning)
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
    }
    if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
        return Some(found);
    }

    // 2. PATH entries
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("ffmpeg.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // 3. Portable ffmpeg.exe placed next to bassboost_studio.exe
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let local = dir.join("ffmpeg.exe");
            if local.is_file() {
                return Some(local);
            }
        }
    }

    None
}

fn explorer_exe() -> PathBuf {
    if let Ok(root) = std::env::var("SystemRoot") {
        let p = PathBuf::from(root).join("explorer.exe");
        if p.is_file() {
            return p;
        }
    }
    PathBuf::from(r"C:\Windows\explorer.exe")
}

fn sanitize_modes(modes: &mut Vec<usize>, multi_mode: bool) {
    let mut clean: Vec<usize> = Vec::new();
    for &i in modes.iter() {
        if i < MODES.len() && !clean.contains(&i) {
            clean.push(i);
        }
    }
    if clean.is_empty() {
        clean.push(2);
    }
    clean.truncate(if multi_mode { 3 } else { 1 });
    *modes = clean;
}

fn mode_duration_factor(mode: &Mode) -> f64 {
    match mode.suffix {
        "_slowed_reverb" => 1.0 / 0.85,
        "_nightcore" => 1.0 / 1.25,
        "_underwater" => 1.0 / 0.9,
        "_2x_speed" => 0.5,
        "_super_slowed" => 1.0 / 0.65,
        "_nightcore_x" => 1.0 / 1.45,
        "_winter_lofi" => 1.0 / 0.92,
        _ => 1.0,
    }
}

fn safe_ffmpeg_path(p: &std::path::Path) -> PathBuf {
    if p.is_relative() {
        if let Some(s) = p.to_str() {
            if s.starts_with('-') {
                return PathBuf::from(".").join(p);
            }
        }
    }
    p.to_path_buf()
}

fn unique_output_path(desired: PathBuf, used: &mut Vec<PathBuf>) -> PathBuf {
    let is_taken = |cand: &PathBuf, used: &[PathBuf]| -> bool {
        cand.exists() || used.iter().any(|u| u == cand)
    };
    if !is_taken(&desired, used) {
        used.push(desired.clone());
        return desired;
    }
    let parent = desired.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let stem = desired
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_owned();
    let ext = desired
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("mp3")
        .to_owned();
    for n in 1..=9999_u32 {
        let cand = parent.join(format!("{stem} ({n}).{ext}"));
        if !is_taken(&cand, used) {
            used.push(cand.clone());
            return cand;
        }
    }
    used.push(desired.clone());
    desired
}

fn scan_folder(dir: &std::path::Path) -> Vec<PathBuf> {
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

fn scan_exe_folder() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe() else {
        return Vec::new();
    };
    let Some(dir) = exe.parent() else {
        return Vec::new();
    };
    scan_folder(dir)
}

fn settings_file_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| {
        PathBuf::from(dir)
            .join("BassBoostStudio")
            .join("settings.ini")
    })
}

fn draw_md3_lobe_shape(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    lobes: f32,
    depth: f32,
    rot: f32,
    fill: egui::Color32,
) {
    let segments = 48_usize;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, fill);
    for i in 0..=segments {
        let theta = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let r = radius * (1.0 + depth * (lobes * theta).cos());
        let a = theta + rot;
        mesh.colored_vertex(egui::pos2(center.x + r * a.cos(), center.y + r * a.sin()), fill);
    }
    for i in 1..=segments {
        mesh.add_triangle(0, i as u32, (i + 1) as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

#[derive(Clone)]
struct UserPreset {
    name: String,
    modes: Vec<usize>,
    multi_mode: bool,
    volume_level: u8,
    bass_level: u8,
    sub_hz: u16,
    treble_db: f32,
    format_idx: usize,
    pan_idx: usize,
    speed_8d: f32,
    tempo_switches: u8,
}

impl UserPreset {
    fn to_line(&self) -> String {
        let modes_str = self
            .modes
            .iter()
            .map(|m| m.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let safe_name = self.name.replace(['|', '\n', '\r'], " ");
        format!(
            "{}|{}|{}|{}|{}|{}|{:.1}|{}|{}|{:.2}|{}",
            safe_name,
            modes_str,
            self.multi_mode,
            self.volume_level,
            self.bass_level,
            self.sub_hz,
            self.treble_db,
            self.format_idx,
            self.pan_idx,
            self.speed_8d,
            self.tempo_switches
        )
    }

    fn from_line(s: &str) -> Option<Self> {
        let p: Vec<&str> = s.split('|').collect();
        if p.len() < 11 {
            return None;
        }
        let name = p[0].trim().to_owned();
        if name.is_empty() {
            return None;
        }
        let multi_mode = p[2] == "true";
        let mut modes: Vec<usize> = p[1]
            .split(',')
            .filter_map(|x| x.trim().parse::<usize>().ok())
            .filter(|&i| i < MODES.len())
            .collect();
        if modes.is_empty() {
            return None;
        }
        sanitize_modes(&mut modes, multi_mode);
        let treble_raw = p[6].parse::<f32>().ok()?;
        let treble_db = if treble_raw.is_finite() {
            treble_raw.clamp(-6.0, 12.0)
        } else {
            0.0
        };
        let speed_raw = p[9].parse::<f32>().unwrap_or(0.25);
        let speed_8d = if speed_raw.is_finite() {
            speed_raw.clamp(0.05, 1.50)
        } else {
            0.25
        };
        Some(Self {
            name,
            modes,
            multi_mode,
            volume_level: p[3].parse::<u8>().ok()?.clamp(1, 60),
            bass_level: p[4].parse::<u8>().ok()?.clamp(1, 60),
            sub_hz: p[5].parse::<u16>().ok()?.clamp(30, 100),
            treble_db,
            format_idx: p[7].parse::<usize>().unwrap_or(0),
            pan_idx: p[8].parse::<usize>().unwrap_or(0),
            speed_8d,
            tempo_switches: p[10].parse::<u8>().unwrap_or(1).clamp(1, 8),
        })
    }
}

fn parse_time_sec(s: &str) -> Result<Option<f64>, ()> {
    let t = s.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = t.split(':').collect();
    let val = match parts.len() {
        1 => {
            let v: f64 = parts[0].replace(',', ".").parse().map_err(|_| ())?;
            if !v.is_finite() || v < 0.0 {
                return Err(());
            }
            v
        }
        2 => {
            let m: u64 = parts[0].parse().map_err(|_| ())?;
            let sec: f64 = parts[1].replace(',', ".").parse().map_err(|_| ())?;
            if !sec.is_finite() || sec < 0.0 || sec >= 60.0 {
                return Err(());
            }
            (m as f64) * 60.0 + sec
        }
        3 => {
            let h: u64 = parts[0].parse().map_err(|_| ())?;
            let m: u64 = parts[1].parse().map_err(|_| ())?;
            let sec: f64 = parts[2].replace(',', ".").parse().map_err(|_| ())?;
            if m >= 60 || !sec.is_finite() || sec < 0.0 || sec >= 60.0 {
                return Err(());
            }
            (h as f64) * 3600.0 + (m as f64) * 60.0 + sec
        }
        _ => return Err(()),
    };
    if val.is_finite() && val >= 0.0 {
        Ok(Some(val))
    } else {
        Err(())
    }
}

fn measure_loudness(ffmpeg: &std::path::Path, path: &std::path::Path) -> Option<(f32, f32)> {
    let mut cmd = Command::new(ffmpeg);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000);
    let out = cmd
        .args(["-hide_banner", "-nostats", "-i"])
        .arg(path)
        .args(["-af", "ebur128=peak=true", "-f", "null", "-"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stderr);
    let mut lufs: Option<f32> = None;
    let mut peak: Option<f32> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("I:") {
            if let Some(num) = rest.split_whitespace().next().and_then(|v| v.parse::<f32>().ok()) {
                lufs = Some(num);
            }
        } else if let Some(rest) = trimmed.strip_prefix("Peak:") {
            if let Some(num) = rest.split_whitespace().next().and_then(|v| v.parse::<f32>().ok()) {
                peak = Some(num);
            }
        }
    }
    Some((lufs?, peak?))
}

fn draw_star(
    painter: &egui::Painter,
    center: egui::Pos2,
    r_outer: f32,
    filled: bool,
    color: egui::Color32,
) {
    let r_inner = r_outer * 0.44;
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = (i as f32 * std::f32::consts::PI / 5.0) - std::f32::consts::FRAC_PI_2;
        let r = if i % 2 == 0 { r_outer } else { r_inner };
        pts.push(egui::pos2(center.x + angle.cos() * r, center.y + angle.sin() * r));
    }
    if filled {
        painter.add(egui::Shape::convex_polygon(pts.clone(), color, egui::Stroke::NONE));
        // Also outline so concave star vertices look crisp
        pts.push(pts[0]);
        painter.add(egui::Shape::line(pts, egui::Stroke::new(1.0_f32, color)));
    } else {
        pts.push(pts[0]);
        painter.add(egui::Shape::line(pts, egui::Stroke::new(1.2_f32, color)));
    }
}

type RenderResult = Result<(PathBuf, Option<(f32, f32)>), String>;

struct BassBoostApp {
    lang: Lang,
    theme: Md3Theme,
    ffmpeg: Option<PathBuf>,
    input_path: String,
    folder_tracks: Vec<PathBuf>,
    selected_folder_idx: Option<usize>,
    selected_modes: Vec<usize>,
    multi_mode: bool,
    pan_8d: Pan8D,
    speed_8d: f32,
    drawn_8d: Vec<egui::Pos2>,
    tempo_switches: u8,
    volume_level: u8,
    bass_level: u8,
    sub_hz: u16,
    treble_db: f32,
    anti_clip: bool,
    keep_metadata: bool,
    trim_start: String,
    trim_end: String,
    fade_in_sec: f32,
    fade_out_sec: f32,
    favorites: Vec<usize>,
    presets: Vec<UserPreset>,
    selected_preset_idx: Option<usize>,
    preset_name_buf: String,
    mode_search: String,
    format: OutputFormat,
    status: String,
    is_processing: bool,
    last_output: Option<PathBuf>,
    rx: Option<Receiver<RenderResult>>,
    is_downloading_ffmpeg: bool,
    ffmpeg_dl_rx: Option<Receiver<Result<PathBuf, String>>>,
    batch_done: Arc<AtomicUsize>,
    batch_total: Arc<AtomicUsize>,
    cancel_flag: Arc<AtomicBool>,
    smooth_mx: f32,
    smooth_my: f32,
    lens_alpha: f32,
    last_time: f64,
    cookie_scale: f32,
    cookie_speed: f32,
    cookie_angle: f32,
    theme_menu_open: bool,
    theme_menu_anim: f32,
    preview_theme: Option<Md3Theme>,
    cur_palette: [[f32; 3]; 8],
    winter_mode: bool,
    snowflakes: Vec<Snowflake>,
}

struct Snowflake {
    x: f32,
    y: f32,
    r: f32,
    speed: f32,
    phase: f32,
    drift: f32,
    alpha: u8,
}

fn init_snowflakes() -> Vec<Snowflake> {
    let mut seed: u32 = 0x51A0_2026;
    let mut next_f = || -> f32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        ((seed >> 8) & 0xFFFF) as f32 / 65535.0
    };
    (0..36)
        .map(|_| {
            let depth = next_f();
            Snowflake {
                x: next_f(),
                y: next_f(),
                r: 1.4 + depth * 2.6,
                speed: 0.032 + depth * 0.068,
                phase: next_f() * std::f32::consts::TAU,
                drift: 0.012 + next_f() * 0.022,
                alpha: (55.0 + depth * 125.0) as u8,
            }
        })
        .collect()
}

fn draw_snowflake_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    color: egui::Color32,
) {
    let stroke = egui::Stroke::new(1.35_f32, color);
    for i in 0..3 {
        let a = (i as f32) * (std::f32::consts::PI / 3.0);
        let dx = a.cos() * radius;
        let dy = a.sin() * radius;
        painter.line_segment(
            [
                egui::pos2(center.x - dx, center.y - dy),
                egui::pos2(center.x + dx, center.y + dy),
            ],
            stroke,
        );
    }
    painter.circle_filled(center, 1.4, color);
}

fn palette_to_arr(theme: Md3Theme) -> [[f32; 3]; 8] {
    let (a, b, c, d, e, f, g, h) = theme.colors();
    [a, b, c, d, e, f, g, h].map(|col| [col.r() as f32, col.g() as f32, col.b() as f32])
}

fn arr_to_color(rgb: [f32; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(
        rgb[0].round().clamp(0.0, 255.0) as u8,
        rgb[1].round().clamp(0.0, 255.0) as u8,
        rgb[2].round().clamp(0.0, 255.0) as u8,
    )
}

impl BassBoostApp {
    fn new() -> Self {
        let folder_tracks = scan_exe_folder();
        let cli_arg = std::env::args_os()
            .nth(1)
            .and_then(|s| s.into_string().ok())
            .filter(|s| !s.trim().is_empty());
        let has_cli_arg = cli_arg.is_some();
        let initial_path = cli_arg
            .or_else(|| folder_tracks.first().map(|p| p.display().to_string()))
            .unwrap_or_default();

        let mut app = Self {
            lang: Lang::Ru,
            theme: Md3Theme::Lilac,
            ffmpeg: find_ffmpeg(),
            input_path: initial_path,
            folder_tracks,
            selected_folder_idx: None,
            selected_modes: vec![2],
            multi_mode: false,
            pan_8d: Pan8D::Loop,
            speed_8d: 0.25,
            drawn_8d: Vec::new(),
            tempo_switches: 1,
            volume_level: 30,
            bass_level: 30,
            sub_hz: 50,
            treble_db: 0.0,
            anti_clip: false,
            keep_metadata: true,
            trim_start: String::new(),
            trim_end: String::new(),
            fade_in_sec: 0.0,
            fade_out_sec: 0.0,
            favorites: Vec::new(),
            presets: Vec::new(),
            selected_preset_idx: None,
            preset_name_buf: String::new(),
            mode_search: String::new(),
            format: OutputFormat::Mp3,
            status: "Перетащи трек в окно или выбери файл".to_owned(),
            is_processing: false,
            last_output: None,
            rx: None,
            is_downloading_ffmpeg: false,
            ffmpeg_dl_rx: None,
            batch_done: Arc::new(AtomicUsize::new(0)),
            batch_total: Arc::new(AtomicUsize::new(0)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            smooth_mx: 400.0,
            smooth_my: 300.0,
            lens_alpha: 0.0,
            last_time: 0.0,
            cookie_scale: 1.0,
            cookie_speed: 0.35,
            cookie_angle: 0.0,
            theme_menu_open: false,
            theme_menu_anim: 0.0,
            preview_theme: None,
            cur_palette: palette_to_arr(Md3Theme::Frost),
            winter_mode: true,
            snowflakes: init_snowflakes(),
        };
        app.load_settings();
        if has_cli_arg {
            app.refresh_folder();
        }
        app.cur_palette = palette_to_arr(app.theme);
        app
    }

    fn load_settings(&mut self) {
        let Some(path) = settings_file_path() else {
            return;
        };
        let Ok(content) = std::fs::read_to_string(path) else {
            return;
        };
        for line in content.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                match k.trim() {
                    "lang" => self.lang = if v == "en" { Lang::En } else { Lang::Ru },
                    "theme" => self.theme = Md3Theme::from_str(v),
                    "format" => {
                        if let Ok(idx) = v.parse::<usize>() {
                            if let Some(&fmt) = OutputFormat::ALL.get(idx) {
                                self.format = fmt;
                            }
                        }
                    }
                    "volume" => {
                        if let Ok(val) = v.parse::<u8>() {
                            self.volume_level = val.clamp(1, 60);
                        }
                    }
                    "bass" => {
                        if let Ok(val) = v.parse::<u8>() {
                            self.bass_level = val.clamp(1, 60);
                        }
                    }
                    "speed_8d" => {
                        if let Ok(val) = v.parse::<f32>() {
                            if val.is_finite() {
                                self.speed_8d = val.clamp(0.05, 1.50);
                            }
                        }
                    }
                    "pan_8d" => {
                        if let Ok(idx) = v.parse::<usize>() {
                            if let Some(&p) = Pan8D::ALL.get(idx) {
                                self.pan_8d = p;
                            }
                        }
                    }
                    "multi_mode" => self.multi_mode = v == "true",
                    "tempo_switches" => {
                        if let Ok(val) = v.parse::<u8>() {
                            self.tempo_switches = val.clamp(1, 8);
                        }
                    }
                    "sub_hz" => {
                        if let Ok(val) = v.parse::<u16>() {
                            self.sub_hz = val.clamp(30, 100);
                        }
                    }
                    "treble_db" => {
                        if let Ok(val) = v.parse::<f32>() {
                            if val.is_finite() {
                                self.treble_db = val.clamp(-6.0, 12.0);
                            }
                        }
                    }
                    "anti_clip" => self.anti_clip = v == "true",
                    "keep_metadata" => self.keep_metadata = v == "true",
                    "winter_mode" => self.winter_mode = v == "true",
                    "selected_modes" => {
                        let m: Vec<usize> = v
                            .split(',')
                            .filter_map(|x| x.trim().parse::<usize>().ok())
                            .collect();
                        if !m.is_empty() {
                            self.selected_modes = m;
                        }
                    }
                    "trim_start" => {
                        self.trim_start = v.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
                    }
                    "trim_end" => {
                        self.trim_end = v.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
                    }
                    "fade_in" => {
                        if let Ok(val) = v.parse::<f32>() {
                            if val.is_finite() {
                                self.fade_in_sec = val.clamp(0.0, 8.0);
                            }
                        }
                    }
                    "fade_out" => {
                        if let Ok(val) = v.parse::<f32>() {
                            if val.is_finite() {
                                self.fade_out_sec = val.clamp(0.0, 8.0);
                            }
                        }
                    }
                    "favorites" => {
                        self.favorites = v
                            .split(',')
                            .filter_map(|x| x.trim().parse::<usize>().ok())
                            .filter(|&i| i < MODES.len())
                            .collect();
                    }
                    "preset" => {
                        if let Some(p) = UserPreset::from_line(v) {
                            self.presets.push(p);
                        }
                    }
                    _ => {}
                }
            }
        }
        sanitize_modes(&mut self.selected_modes, self.multi_mode);
        if self.lang == Lang::En {
            self.status = "Drop an audio file or choose below".to_owned();
        }
    }

    fn save_settings(&self) {
        let Some(path) = settings_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let fmt_idx = OutputFormat::ALL
            .iter()
            .position(|&f| f == self.format)
            .unwrap_or(0);
        let pan_idx = Pan8D::ALL
            .iter()
            .position(|&p| p == self.pan_8d)
            .unwrap_or(0);
        let favs = self
            .favorites
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let sel_modes = self
            .selected_modes
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        let t_start = self.trim_start.replace(['\n', '\r'], " ");
        let t_end = self.trim_end.replace(['\n', '\r'], " ");
        let mut data = format!(
            "lang={}\ntheme={}\nformat={}\nvolume={}\nbass={}\nspeed_8d={:.2}\npan_8d={}\nmulti_mode={}\ntempo_switches={}\nsub_hz={}\ntreble_db={:.1}\nanti_clip={}\nkeep_metadata={}\nwinter_mode={}\nselected_modes={}\ntrim_start={}\ntrim_end={}\nfade_in={:.2}\nfade_out={:.2}\nfavorites={}\n",
            if self.lang == Lang::En { "en" } else { "ru" },
            self.theme.as_str(),
            fmt_idx,
            self.volume_level,
            self.bass_level,
            self.speed_8d,
            pan_idx,
            self.multi_mode,
            self.tempo_switches,
            self.sub_hz,
            self.treble_db,
            self.anti_clip,
            self.keep_metadata,
            self.winter_mode,
            sel_modes,
            t_start,
            t_end,
            self.fade_in_sec,
            self.fade_out_sec,
            favs
        );
        for p in &self.presets {
            data.push_str(&format!("preset={}\n", p.to_line()));
        }
        let tmp = path.with_extension("ini.tmp");
        if std::fs::write(&tmp, &data).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        } else {
            let _ = std::fs::write(path, data);
        }
    }

    fn start_ffmpeg_download(&mut self, ctx: &egui::Context) {
        if self.is_downloading_ffmpeg {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.ffmpeg_dl_rx = Some(rx);
        self.is_downloading_ffmpeg = true;
        self.status = self
            .t("Установка FFmpeg через WinGet...", "Installing FFmpeg via WinGet...")
            .to_owned();
        let ctx_c = ctx.clone();
        let fallback_msg = self
            .t(
                "Открыт сайт FFmpeg — скачай и укажи ffmpeg.exe",
                "Opened FFmpeg download page — download and locate ffmpeg.exe",
            )
            .to_owned();

        thread::spawn(move || {
            let winget_bin = std::env::var("LOCALAPPDATA")
                .map(|d| PathBuf::from(d).join("Microsoft").join("WindowsApps").join("winget.exe"))
                .ok()
                .filter(|p| p.is_file())
                .unwrap_or_else(|| PathBuf::from("winget.exe"));

            let mut cmd = Command::new(&winget_bin);
            #[cfg(target_os = "windows")]
            cmd.creation_flags(0x08000000);
            let installed = cmd
                .args([
                    "install",
                    "-e",
                    "--id",
                    "Gyan.FFmpeg",
                    "--accept-package-agreements",
                    "--accept-source-agreements",
                    "--silent",
                ])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);

            if installed {
                if let Some(found) = find_ffmpeg() {
                    let _ = tx.send(Ok(found));
                    ctx_c.request_repaint();
                    return;
                }
            }
            // Fallback: open official FFmpeg builds page in default browser
            let mut open_cmd = Command::new(explorer_exe());
            open_cmd.arg("https://www.gyan.dev/ffmpeg/builds/");
            let _ = open_cmd.spawn();
            let _ = tx.send(Err(fallback_msg));
            ctx_c.request_repaint();
        });
    }

    fn has_8d_selected(&self) -> bool {
        self.selected_modes
            .iter()
            .any(|&idx| MODES[idx].suffix == "_8d_bass")
    }

    fn has_tempo_ramp_selected(&self) -> bool {
        self.selected_modes.iter().any(|&idx| {
            let e = MODES[idx].filter_expr;
            e == "DYNAMIC_SLOW_TO_FAST" || e == "DYNAMIC_FAST_TO_SLOW"
        })
    }

    fn t(&self, ru: &'static str, en: &'static str) -> &'static str {
        match self.lang {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }

    fn refresh_folder(&mut self) {
        let raw = self.input_path.trim().trim_matches('"');
        let p = PathBuf::from(raw);
        if !raw.is_empty() && p.is_dir() {
            self.folder_tracks = scan_folder(&p);
        } else if !raw.is_empty() && p.is_file() {
            if let Some(parent) = p.parent() {
                self.folder_tracks = scan_folder(parent);
            } else {
                self.folder_tracks = scan_exe_folder();
            }
        } else {
            self.folder_tracks = scan_exe_folder();
        }
        self.selected_folder_idx = None;
    }

    fn start_processing(&mut self, ctx: &egui::Context, force_folder: bool) {
        let raw = self.input_path.trim().trim_matches('"');
        if raw.is_empty() {
            self.status = self
                .t(
                    "Выбери или перетащи аудиофайл",
                    "Select or drop an audio file",
                )
                .to_owned();
            return;
        }
        let mut input = PathBuf::from(raw);
        if force_folder && input.is_file() {
            if let Some(parent) = input.parent() {
                input = parent.to_path_buf();
            }
        }
        if !input.exists() {
            self.status = format!(
                "{}: {}",
                self.t("Файл не найден", "File not found"),
                input.display()
            );
            return;
        }
        if !input.is_dir() && !is_supported_audio(&input) {
            self.status = self
                .t(
                    "Неподдерживаемый формат файла",
                    "Unsupported file format",
                )
                .to_owned();
            return;
        }
        let batch_files: Vec<(PathBuf, PathBuf)> = if input.is_dir() {
            let out_dir = input.join("bassboosted");
            let mut list: Vec<(PathBuf, PathBuf)> = std::fs::read_dir(&input)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| is_supported_audio(p))
                .map(|p| {
                    let s = p.file_stem().and_then(|x| x.to_str()).unwrap_or("output");
                    let out = out_dir.join(format!("{s}.{}", self.format.ext()));
                    (p, out)
                })
                .collect();
            list.sort_by(|a, b| a.0.cmp(&b.0));
            if list.is_empty() {
                self.status = self
                    .t("В папке нет аудиофайлов", "No audio files in folder")
                    .to_owned();
                return;
            }
            if let Err(e) = std::fs::create_dir_all(&out_dir) {
                self.status = format!(
                    "{}: {e}",
                    self.t("Не удалось создать папку", "Failed to create folder")
                );
                return;
            }
            list
        } else {
            Vec::new()
        };
        let Some(ffmpeg) = self.ffmpeg.clone().or_else(find_ffmpeg) else {
            self.status = self
                .t(
                    "FFmpeg не найден. Укажи путь к ffmpeg.exe",
                    "FFmpeg not found. Locate ffmpeg.exe",
                )
                .to_owned();
            return;
        };
        self.ffmpeg = Some(ffmpeg.clone());

        let mut ordered = self.selected_modes.clone();
        sanitize_modes(&mut ordered, self.multi_mode);
        ordered.sort_by_key(|&idx| {
            let expr = MODES[idx].filter_expr;
            if expr.starts_with("DYNAMIC_") {
                0_u8
            } else if MODES[idx].suffix == "_8d_bass" {
                2_u8
            } else {
                1_u8
            }
        });

        let combined_suffix = if ordered.len() == 1 {
            MODES[ordered[0]].suffix.to_owned()
        } else {
            ordered.iter().map(|&i| MODES[i].suffix).collect::<String>()
        };
        let speed_8d = self.speed_8d;
        let pan_8d = self.pan_8d;
        let drawn_8d = self.drawn_8d.clone();
        let tempo_switches = self.tempo_switches;
        let extra_bass_db = (self.bass_level as f32 - 30.0) * 0.6;
        let volume_db = (self.volume_level as f32 - 30.0) * 0.65;
        let sub_hz = self.sub_hz;
        let treble_db = self.treble_db;
        let anti_clip = self.anti_clip;
        let keep_metadata = self.keep_metadata;
        let trim_start_sec = match parse_time_sec(&self.trim_start) {
            Ok(v) => v,
            Err(()) => {
                self.status = self
                    .t("Некорректное время «От» (пример: 0:30)", "Invalid 'From' time (e.g. 0:30)")
                    .to_owned();
                return;
            }
        };
        let trim_end_sec = match parse_time_sec(&self.trim_end) {
            Ok(v) => v,
            Err(()) => {
                self.status = self
                    .t("Некорректное время «До» (пример: 1:30)", "Invalid 'To' time (e.g. 1:30)")
                    .to_owned();
                return;
            }
        };
        if let (Some(s), Some(e)) = (trim_start_sec, trim_end_sec) {
            if e <= s {
                self.status = self
                    .t("Время «До» должно быть больше «От»", "'To' time must be greater than 'From'")
                    .to_owned();
                return;
            }
        }
        let fade_in_sec = if self.fade_in_sec.is_finite() {
            self.fade_in_sec.clamp(0.0, 8.0)
        } else {
            0.0
        };
        let fade_out_sec = if self.fade_out_sec.is_finite() {
            self.fade_out_sec.clamp(0.0, 8.0)
        } else {
            0.0
        };
        let out_is_wav = self.format.ext() == "wav";
        let supports_cover_out = matches!(self.format.ext(), "mp3" | "flac" | "m4a");

        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let ext_str = self.format.ext();
        let mut used_outputs: Vec<PathBuf> = Vec::new();
        let output = unique_output_path(
            input.with_file_name(format!("{}{}.{}", stem, combined_suffix, ext_str)),
            &mut used_outputs,
        );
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

        let is_batch = !batch_files.is_empty();
        let jobs: Vec<(PathBuf, PathBuf)> = if is_batch {
            used_outputs.clear();
            batch_files
                .into_iter()
                .map(|(src, out_base)| {
                    let s = src.file_stem().and_then(|x| x.to_str()).unwrap_or("output");
                    let desired = out_base.with_file_name(format!("{}{}.{}", s, combined_suffix, ext_str));
                    let out = unique_output_path(desired, &mut used_outputs);
                    (src, out)
                })
                .collect()
        } else {
            vec![(input.clone(), output.clone())]
        };
        let final_target = if is_batch {
            input.join("bassboosted")
        } else {
            output.clone()
        };

        self.batch_done.store(0, Ordering::Relaxed);
        self.batch_total.store(jobs.len(), Ordering::Relaxed);
        self.cancel_flag.store(false, Ordering::Relaxed);
        let done_arc = Arc::clone(&self.batch_done);
        let cancel_arc = Arc::clone(&self.cancel_flag);
        let cancelled_msg = self.t("Отменено", "Cancelled").to_owned();
        let trim_oob_msg = self
            .t(
                "Интервал обрезки выходит за длительность файла",
                "Trim range is outside the file duration",
            )
            .to_owned();
        let empty_out_msg = self
            .t("FFmpeg создал пустой файл", "FFmpeg produced an empty file")
            .to_owned();

        let ctx_clone = ctx.clone();
        thread::spawn(move || {
            let total_jobs = jobs.len();
            for (job_i, (job_in, job_out)) in jobs.into_iter().enumerate() {
                if cancel_arc.load(Ordering::Relaxed) {
                    let _ = tx.send(Err(cancelled_msg));
                    ctx_clone.request_repaint();
                    return;
                }
                let probed_dur = probe_duration(&ffmpeg, &job_in);
                let raw_dur = probed_dur.unwrap_or(60.0);
                let start = trim_start_sec.unwrap_or(0.0);
                let end = trim_end_sec.map(|e| e.min(raw_dur)).unwrap_or(raw_dur);
                if (trim_start_sec.is_some() || trim_end_sec.is_some())
                    && (start >= raw_dur || end <= start || (end - start) < 0.05)
                {
                    let _ = tx.send(Err(trim_oob_msg));
                    ctx_clone.request_repaint();
                    return;
                }
                let eff_dur = (end - start).max(0.05);
                let mut dur_cur = eff_dur;

                let mut stages: Vec<String> = Vec::with_capacity(ordered.len());
                let total = ordered.len();
                for (stage_i, &mode_idx) in ordered.iter().enumerate() {
                    let mode = &MODES[mode_idx];
                    let in_label = if stage_i == 0 {
                        "[0:a]".to_owned()
                    } else {
                        format!("[s{}]", stage_i - 1)
                    };
                    let out_label = if stage_i + 1 == total {
                        String::new()
                    } else {
                        format!("[s{stage_i}]")
                    };

                    let (is_complex, raw_expr) = if mode.suffix == "_8d_bass" {
                        if !drawn_8d.is_empty() {
                            (true, build_drawn_8d_filter(&drawn_8d, speed_8d))
                        } else {
                            (false, pan_8d.build_filter(speed_8d))
                        }
                    } else if mode.filter_expr == "DYNAMIC_SLOW_TO_FAST" || mode.filter_expr == "DYNAMIC_FAST_TO_SLOW" {
                        let dur = dur_cur;
                        let slow_first = mode.filter_expr == "DYNAMIC_SLOW_TO_FAST";
                        let n = (tempo_switches as usize + 1).clamp(2, 9);
                        let split_labels: String = (0..n).map(|k| format!("[ts_{stage_i}_{k}]")).collect();
                        let mut segs = Vec::with_capacity(n);
                        let mut concat_in = String::new();
                        for k in 0..n {
                            let t_start = (dur * k as f64) / n as f64;
                            let t_end = (dur * (k + 1) as f64) / n as f64;
                            let is_slow = if slow_first { k % 2 == 0 } else { k % 2 == 1 };
                            let rate = if is_slow { 0.72 } else { 1.38 };
                            let trim = if k + 1 == n {
                                format!("atrim={t_start:.3}")
                            } else {
                                format!("atrim={t_start:.3}:{t_end:.3}")
                            };
                            segs.push(format!(
                                "[ts_{stage_i}_{k}]{trim},asetpts=PTS-STARTPTS,asetrate=44100*{rate},aresample=44100[ta_{stage_i}_{k}]"
                            ));
                            concat_in.push_str(&format!("[ta_{stage_i}_{k}]"));
                        }
                        let slow_cnt = if slow_first { n.div_ceil(2) } else { n / 2 };
                        let fast_cnt = n - slow_cnt;
                        dur_cur = dur
                            * (slow_cnt as f64 / (n as f64 * 0.72)
                                + fast_cnt as f64 / (n as f64 * 1.38));
                        let bass_g = if slow_first { 14 } else { 18 };
                        (
                            true,
                            format!(
                                "[0:a]aformat=sample_rates=44100:channel_layouts=stereo,asplit={n}{split_labels};{};{concat_in}concat=n={n}:v=0:a=1,bass=g={bass_g}:f=72:w=0.6,alimiter=limit=0.95",
                                segs.join(";")
                            ),
                        )
                    } else {
                        dur_cur *= mode_duration_factor(mode);
                        (mode.filter_flag == "-filter_complex", mode.filter_expr.to_owned())
                    };

                    if is_complex {
                        let mut expr = raw_expr.replace("[0:a]", &in_label);
                        for pad in ["low", "high", "b", "h", "l", "r", "lo", "ro", "a0", "a1", "a2"] {
                            expr = expr.replace(&format!("[{pad}]"), &format!("[{pad}_{stage_i}]"));
                        }
                        stages.push(format!("{expr}{out_label}"));
                    } else {
                        stages.push(format!("{in_label}{raw_expr}{out_label}"));
                    }
                }

                let mut post_filters: Vec<String> = Vec::new();
                if extra_bass_db.abs() > 0.2 {
                    post_filters.push(format!("bass=g={extra_bass_db:.1}:f={sub_hz}:w=0.6"));
                }
                if treble_db.abs() > 0.2 {
                    post_filters.push(format!("treble=g={treble_db:.1}:f=6500:w=0.5"));
                }
                if volume_db.abs() > 0.2 {
                    post_filters.push(format!("volume={volume_db:.1}dB"));
                }
                if fade_in_sec > 0.05 {
                    let d = (fade_in_sec as f64).min(dur_cur);
                    post_filters.push(format!("afade=t=in:st=0:d={d:.2}"));
                }
                if fade_out_sec > 0.05 {
                    let d = (fade_out_sec as f64).min(dur_cur);
                    let st = (dur_cur - d).max(0.0);
                    post_filters.push(format!("afade=t=out:st={st:.2}:d={d:.2}"));
                }
                if anti_clip {
                    post_filters.push("alimiter=limit=0.89:attack=2:release=50".to_owned());
                }
                if !post_filters.is_empty() {
                    let last_idx = stages.len() - 1;
                    stages[last_idx] = format!("{},{}", stages[last_idx], post_filters.join(","));
                }
                let last_idx = stages.len() - 1;
                stages[last_idx] = format!("{}[aout]", stages[last_idx]);

                let filter_expr = stages.join(";");

                // Write to a temporary sibling file, then rename atomically on success
                let part_name = format!(
                    ".{}.part.{}",
                    job_out.file_stem().and_then(|s| s.to_str()).unwrap_or("out"),
                    ext_str
                );
                let job_part = job_out.with_file_name(part_name);
                let safe_in = safe_ffmpeg_path(&job_in);
                let safe_part = safe_ffmpeg_path(&job_part);

                let mut cmd = Command::new(&ffmpeg);
                #[cfg(target_os = "windows")]
                cmd.creation_flags(0x08000000);

                cmd.args(["-nostdin", "-hide_banner", "-nostats", "-y"]);
                if let Some(s) = trim_start_sec {
                    cmd.arg("-ss").arg(format!("{s:.3}"));
                }
                if trim_start_sec.is_some() || trim_end_sec.is_some() {
                    cmd.arg("-t").arg(format!("{eff_dur:.3}"));
                }
                cmd.arg("-i")
                    .arg(&safe_in)
                    .arg("-filter_complex")
                    .arg(&filter_expr)
                    .arg("-map")
                    .arg("[aout]");

                let in_ext = job_in
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .unwrap_or_default();
                let is_video_src = matches!(in_ext.as_str(), "mp4" | "mkv" | "webm" | "mov");
                let input_marks_attached_pic = matches!(
                    in_ext.as_str(),
                    "mp3" | "flac" | "m4a" | "aac" | "ogg" | "opus" | "wma" | "aiff" | "aif" | "wav"
                );
                if keep_metadata {
                    cmd.arg("-map_metadata").arg("0");
                    if supports_cover_out && input_marks_attached_pic && !is_video_src {
                        cmd.args(["-map", "0:v?", "-c:v", "copy"]);
                    } else if !out_is_wav {
                        cmd.arg("-vn");
                    }
                } else {
                    cmd.args(["-map_metadata", "-1"]);
                    if !out_is_wav {
                        cmd.arg("-vn");
                    }
                }

                for arg in &codec_args {
                    cmd.arg(arg);
                }
                cmd.arg(&safe_part)
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped());

                let mut child = match cmd.spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx.send(Err(format!("Failed to launch ffmpeg: {e}")));
                        ctx_clone.request_repaint();
                        return;
                    }
                };

                let stderr_pipe = child.stderr.take();
                let stderr_handle = thread::spawn(move || {
                    let mut buf = String::new();
                    if let Some(mut s) = stderr_pipe {
                        let _ = s.read_to_string(&mut buf);
                    }
                    buf
                });

                let status = loop {
                    if cancel_arc.load(Ordering::Relaxed) {
                        let _ = child.kill();
                        let _ = child.wait();
                        let _ = std::fs::remove_file(&job_part);
                        let _ = tx.send(Err(cancelled_msg));
                        ctx_clone.request_repaint();
                        return;
                    }
                    match child.try_wait() {
                        Ok(Some(st)) => break Ok(st),
                        Ok(None) => thread::sleep(Duration::from_millis(40)),
                        Err(e) => break Err(e),
                    }
                };
                let stderr_text = stderr_handle.join().unwrap_or_default();

                match status {
                    Ok(st) if st.success() => {
                        let sz = std::fs::metadata(&job_part).map(|m| m.len()).unwrap_or(0);
                        if sz < 128 {
                            let _ = std::fs::remove_file(&job_part);
                            let _ = tx.send(Err(empty_out_msg));
                            ctx_clone.request_repaint();
                            return;
                        }
                        if let Err(e) = std::fs::rename(&job_part, &job_out) {
                            let _ = std::fs::remove_file(&job_part);
                            let _ = tx.send(Err(format!("Failed to save output: {e}")));
                            ctx_clone.request_repaint();
                            return;
                        }
                        done_arc.store(job_i + 1, Ordering::Relaxed);
                        ctx_clone.request_repaint();
                    }
                    Ok(_) => {
                        let _ = std::fs::remove_file(&job_part);
                        let tail = stderr_text
                            .lines()
                            .rev()
                            .take(4)
                            .collect::<Vec<_>>()
                            .into_iter()
                            .rev()
                            .collect::<Vec<_>>()
                            .join("\n");
                        let msg = if tail.is_empty() {
                            format!("FFmpeg error ({}/{})", job_i + 1, total_jobs)
                        } else {
                            tail
                        };
                        let _ = tx.send(Err(msg));
                        ctx_clone.request_repaint();
                        return;
                    }
                    Err(e) => {
                        let _ = std::fs::remove_file(&job_part);
                        let _ = tx.send(Err(format!("FFmpeg wait error: {e}")));
                        ctx_clone.request_repaint();
                        return;
                    }
                }
            }
            if cancel_arc.load(Ordering::Relaxed) {
                let _ = tx.send(Err(cancelled_msg));
                ctx_clone.request_repaint();
                return;
            }
            let loudness = if !is_batch && final_target.is_file() {
                measure_loudness(&ffmpeg, &final_target)
            } else {
                None
            };
            let _ = tx.send(Ok((final_target, loudness)));
            ctx_clone.request_repaint();
        });
    }
}

impl eframe::App for BassBoostApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(result) => {
                    self.is_processing = false;
                    self.rx = None;
                    match result {
                        Ok((out, loudness)) => {
                            let name = out.file_name().and_then(|s| s.to_str()).unwrap_or("");
                            self.status = if let Some((lufs, peak)) = loudness {
                                format!(
                                    "{}: {}  •  {:.1} LUFS / {:.1} dBTP",
                                    self.t("Готово", "Done"),
                                    name,
                                    lufs,
                                    peak
                                )
                            } else {
                                format!("{}: {}", self.t("Готово", "Done"), name)
                            };
                            self.last_output = Some(out);
                            self.refresh_folder();
                        }
                        Err(err) => {
                            self.status = format!("{}: {err}", self.t("Ошибка", "Error"));
                        }
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.is_processing = false;
                    self.rx = None;
                    self.status = self
                        .t("Обработка прервана неожиданно", "Processing stopped unexpectedly")
                        .to_owned();
                }
                Err(TryRecvError::Empty) => {}
            }
        }

        if let Some(rx) = &self.ffmpeg_dl_rx {
            match rx.try_recv() {
                Ok(Ok(path)) => {
                    self.is_downloading_ffmpeg = false;
                    self.ffmpeg_dl_rx = None;
                    self.ffmpeg = Some(path);
                    self.status = self
                        .t("FFmpeg установлен и подключён!", "FFmpeg installed and connected!")
                        .to_owned();
                }
                Ok(Err(msg)) => {
                    self.is_downloading_ffmpeg = false;
                    self.ffmpeg_dl_rx = None;
                    self.status = msg;
                }
                Err(TryRecvError::Disconnected) => {
                    self.is_downloading_ffmpeg = false;
                    self.ffmpeg_dl_rx = None;
                }
                Err(TryRecvError::Empty) => {}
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
            if first.is_dir() || is_supported_audio(first) {
                self.input_path = first.display().to_string();
                self.refresh_folder();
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

        let mut visuals = egui::Visuals::dark();
        // Material Design 3 (Dynamic Tonal Palette with smooth crossfade)
        let active_theme = self.preview_theme.unwrap_or(self.theme);
        let target_pal = palette_to_arr(active_theme);
        let now_col = ctx.input(|i| i.time);
        let dt_col = if self.last_time == 0.0 {
            0.016_f32
        } else {
            (now_col - self.last_time).clamp(0.001, 0.05) as f32
        };
        let col_k = 1.0 - (-dt_col * 11.0).exp();
        let mut col_animating = false;
        for (cur_row, tgt_row) in self.cur_palette.iter_mut().zip(target_pal.iter()) {
            for (cur_ch, &tgt_ch) in cur_row.iter_mut().zip(tgt_row.iter()) {
                let diff = tgt_ch - *cur_ch;
                if diff.abs() > 0.4 {
                    *cur_ch += diff * col_k;
                    col_animating = true;
                } else {
                    *cur_ch = tgt_ch;
                }
            }
        }
        let is_active_window =
            ctx.input(|i| i.focused && !i.viewport().minimized.unwrap_or(false));
        let mut fast_anim = col_animating || self.is_processing || self.is_downloading_ffmpeg;
        if col_animating {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        let bg = arr_to_color(self.cur_palette[0]);
        let surface = arr_to_color(self.cur_palette[1]);
        let well = arr_to_color(self.cur_palette[2]);
        let bar_bg = arr_to_color(self.cur_palette[3]);
        let accent = arr_to_color(self.cur_palette[4]);
        let on_primary = arr_to_color(self.cur_palette[5]);
        let secondary_container = arr_to_color(self.cur_palette[6]);
        let on_secondary_container = arr_to_color(self.cur_palette[7]);
        let text_primary = egui::Color32::from_rgb(230, 224, 233);
        let text_secondary = egui::Color32::from_rgb(202, 196, 208);
        let text_muted = egui::Color32::from_rgb(147, 143, 153);

        visuals.panel_fill = bg;
        visuals.window_fill = surface;
        visuals.extreme_bg_color = well;
        visuals.faint_bg_color = surface;
        visuals.selection.bg_fill = secondary_container;
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, accent);
        visuals.widgets.noninteractive.bg_fill = surface;
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, text_primary);
        visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.inactive.bg_fill = secondary_container;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, on_secondary_container);
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.hovered.bg_fill = well;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);
        visuals.widgets.active.bg_fill = secondary_container;
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);
        ctx.set_visuals(visuals);

        egui::TopBottomPanel::bottom("action_bar")
            .frame(
                egui::Frame::new()
                    .fill(bar_bg)
                    .stroke(egui::Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(24, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let btn_text = if self.is_processing {
                        self.t("Обработка...", "Processing...")
                    } else {
                        self.t("Обработать трек", "Render track")
                    };
                    // Material 3 Expressive 9-sided cookie button (1:1 symmetric + animated)
                    let (cookie_rect, cookie_resp) = ui.allocate_exact_size(
                        egui::vec2(58.0, 58.0),
                        if self.is_processing {
                            egui::Sense::hover()
                        } else {
                            egui::Sense::click()
                        },
                    );
                    let target_scale = if self.is_processing {
                        0.96_f32
                    } else if cookie_resp.is_pointer_button_down_on() {
                        0.92_f32
                    } else if cookie_resp.hovered() {
                        1.07_f32
                    } else {
                        1.0_f32
                    };
                    let target_speed = if self.is_processing {
                        2.6_f32
                    } else if cookie_resp.hovered() {
                        1.2_f32
                    } else {
                        0.35_f32
                    };
                    let now = ctx.input(|i| i.time);
                    let dt = if self.last_time == 0.0 {
                        0.016_f32
                    } else {
                        (now - self.last_time).clamp(0.001, 0.05) as f32
                    };
                    let k = 1.0 - (-dt * 10.0).exp();
                    self.cookie_scale += (target_scale - self.cookie_scale) * k;
                    self.cookie_speed += (target_speed - self.cookie_speed) * k;
                    self.cookie_angle = (self.cookie_angle + dt * self.cookie_speed) % std::f32::consts::TAU;
                    let scale = self.cookie_scale;
                    let fill_col = if self.is_processing {
                        secondary_container
                    } else {
                        accent
                    };
                    let text_col = if self.is_processing {
                        on_secondary_container
                    } else {
                        on_primary
                    };
                    {
                        let center = cookie_rect.center();
                        let r_base = 25.0_f32 * scale;
                        let rot = self.cookie_angle;
                        let segments = 54_usize;
                        let mut mesh = egui::Mesh::default();
                        mesh.colored_vertex(center, fill_col);
                        for i in 0..=segments {
                            let theta = (i as f32 / segments as f32) * std::f32::consts::TAU;
                            let lobe = 1.0 + 0.085 * (9.0 * theta).cos();
                            let angle = theta + rot;
                            let pt = egui::pos2(
                                center.x + r_base * lobe * angle.cos(),
                                center.y + r_base * lobe * angle.sin(),
                            );
                            mesh.colored_vertex(pt, fill_col);
                        }
                        for i in 1..=segments {
                            mesh.add_triangle(0, i as u32, (i + 1) as u32);
                        }
                        ui.painter().add(egui::Shape::mesh(mesh));

                        // Crisp Play icon inside the 9-sided cookie
                        let play_pts = vec![
                            center + egui::vec2(-5.5 * scale, -7.5 * scale),
                            center + egui::vec2(8.0 * scale, 0.0),
                            center + egui::vec2(-5.5 * scale, 7.5 * scale),
                        ];
                        ui.painter().add(egui::Shape::convex_polygon(
                            play_pts,
                            text_col,
                            egui::Stroke::NONE,
                        ));
                    }
                    if cookie_resp.hovered() || self.is_processing {
                        fast_anim = true;
                    }

                    let lbl_resp = ui.add(
                        egui::Label::new(
                            egui::RichText::new(btn_text)
                                .size(14.0)
                                .strong()
                                .color(text_primary),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if (cookie_resp.clicked() || lbl_resp.clicked()) && !self.is_processing {
                        self.start_processing(ctx, false);
                    }

                    if !self.is_processing && self.folder_tracks.len() > 1 {
                        let folder_btn = format!(
                            "{} ({})",
                            self.t("Вся папка", "Batch folder"),
                            self.folder_tracks.len()
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(folder_btn)
                                        .size(12.0)
                                        .color(on_secondary_container),
                                )
                                .fill(secondary_container)
                                .corner_radius(egui::CornerRadius::same(12))
                                .min_size(egui::vec2(120.0, 38.0)),
                            )
                            .clicked()
                        {
                            self.start_processing(ctx, true);
                        }
                    }

                    if self.is_processing {
                        let done = self.batch_done.load(Ordering::Relaxed);
                        let total = self.batch_total.load(Ordering::Relaxed).max(1);
                        if total > 1 {
                            let frac = (done as f32 / total as f32).clamp(0.0, 1.0);
                            ui.add(
                                egui::ProgressBar::new(frac)
                                    .desired_width(120.0)
                                    .text(format!("{done}/{total}")),
                            );
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(self.t("Отмена", "Cancel"))
                                        .size(12.0)
                                        .color(text_primary),
                                )
                                .fill(well)
                                .corner_radius(egui::CornerRadius::same(12))
                                .min_size(egui::vec2(76.0, 34.0)),
                            )
                            .clicked()
                        {
                            self.cancel_flag.store(true, Ordering::Relaxed);
                        }
                    }

                    if self.ffmpeg.is_none() {
                        let dl_lbl = if self.is_downloading_ffmpeg {
                            self.t("Установка FFmpeg...", "Installing FFmpeg...")
                        } else {
                            self.t("Скачать FFmpeg", "Download FFmpeg")
                        };
                        if ui
                            .add_enabled(
                                !self.is_downloading_ffmpeg,
                                egui::Button::new(egui::RichText::new(dl_lbl).color(on_primary))
                                    .fill(accent)
                                    .corner_radius(egui::CornerRadius::same(12))
                                    .min_size(egui::vec2(138.0, 40.0)),
                            )
                            .clicked()
                        {
                            self.start_ffmpeg_download(ctx);
                        }
                        if ui
                            .add(
                                egui::Button::new(self.t("Указать ffmpeg.exe", "Locate ffmpeg.exe"))
                                    .fill(secondary_container)
                                    .corner_radius(egui::CornerRadius::same(12))
                                    .min_size(egui::vec2(144.0, 40.0)),
                            )
                            .clicked()
                        {
                            if let Some(file) = rfd::FileDialog::new()
                                .add_filter("ffmpeg.exe", &["exe"])
                                .pick_file()
                            {
                                self.ffmpeg = Some(file);
                                self.status = self
                                    .t("FFmpeg подключён", "FFmpeg connected")
                                    .to_owned();
                            }
                        }
                    }

                    if let Some(out) = &self.last_output {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(self.t("Показать в папке", "Show in folder"))
                                        .color(on_secondary_container),
                                )
                                .fill(secondary_container)
                                .corner_radius(egui::CornerRadius::same(12))
                                .min_size(egui::vec2(144.0, 40.0)),
                            )
                            .clicked()
                        {
                            let _ = Command::new(explorer_exe()).arg("/select,").arg(out).spawn();
                        }
                    }

                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&self.status)
                                .size(12.0)
                                .color(text_secondary),
                        )
                        .truncate(),
                    );
                });
            });

        let surface_card = egui::Color32::from_rgba_unmultiplied(surface.r(), surface.g(), surface.b(), 230);
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .fill(bg)
                    .inner_margin(egui::Margin::same(20)),
            )
            .show(ctx, |ui| {
                // Interactive Material 3 Expressive shape backdrop
                let now = ctx.input(|i| i.time);
                let dt = if self.last_time == 0.0 {
                    0.016_f32
                } else {
                    (now - self.last_time).clamp(0.001, 0.05) as f32
                };
                self.last_time = now;
                let lerp_k = 1.0 - (-dt * 6.5).exp();
                if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                    self.smooth_mx += (pos.x - self.smooth_mx) * lerp_k;
                    self.smooth_my += (pos.y - self.smooth_my) * lerp_k;
                    self.lens_alpha += (1.0 - self.lens_alpha) * lerp_k;
                } else {
                    self.lens_alpha += (0.0 - self.lens_alpha) * lerp_k;
                }

                let screen_rect = ctx.screen_rect();
                let bg_p = ui.painter_at(screen_rect);
                let t = now as f32;
                let col_a = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 16);
                let col_b = egui::Color32::from_rgba_unmultiplied(secondary_container.r(), secondary_container.g(), secondary_container.b(), 26);
                let col_c = egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), (22.0 * self.lens_alpha) as u8);

                let c1 = egui::pos2(
                    screen_rect.left() + screen_rect.width() * 0.16 + (t * 0.35).sin() * 14.0,
                    screen_rect.top() + screen_rect.height() * 0.24 + (t * 0.28).cos() * 12.0,
                );
                draw_md3_lobe_shape(&bg_p, c1, 145.0, 9.0, 0.08, t * 0.08, col_a);

                let c2 = egui::pos2(
                    screen_rect.right() - screen_rect.width() * 0.14 + (t * 0.25).cos() * 18.0,
                    screen_rect.bottom() - screen_rect.height() * 0.22 + (t * 0.31).sin() * 14.0,
                );
                draw_md3_lobe_shape(&bg_p, c2, 175.0, 4.0, 0.10, -t * 0.06, col_b);

                if self.lens_alpha > 0.02 {
                    draw_md3_lobe_shape(
                        &bg_p,
                        egui::pos2(self.smooth_mx, self.smooth_my),
                        96.0,
                        7.0,
                        0.07,
                        t * 0.25,
                        col_c,
                    );
                }
                if is_active_window {
                    if fast_anim {
                        ctx.request_repaint_after(Duration::from_millis(16));
                    } else if self.winter_mode {
                        ctx.request_repaint_after(Duration::from_millis(33));
                    } else {
                        ctx.request_repaint_after(Duration::from_millis(50));
                    }
                }

                // Quiet top bar
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("BassBoost Studio")
                            .size(18.0)
                            .color(text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.selectable_label(self.lang == Lang::En, "EN").clicked() {
                            self.lang = Lang::En;
                            if !self.is_processing && self.last_output.is_none() {
                                self.status = "Drop an audio file or choose below".to_owned();
                            }
                            self.save_settings();
                        }
                        if ui.selectable_label(self.lang == Lang::Ru, "RU").clicked() {
                            self.lang = Lang::Ru;
                            if !self.is_processing && self.last_output.is_none() {
                                self.status = "Перетащи аудиофайл или выбери ниже".to_owned();
                            }
                            self.save_settings();
                        }
                        ui.add_space(8.0);
                        // Winter Vibe toggle button (6-ray vector snowflake)
                        let winter_tip = if self.winter_mode {
                            self.t("Зимний вайб: ВКЛ", "Winter vibe: ON")
                        } else {
                            self.t("Зимний вайб: ВЫКЛ", "Winter vibe: OFF")
                        };
                        let (snow_rect, snow_resp) =
                            ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::click());
                        let snow_resp = snow_resp.on_hover_text(winter_tip);
                        let snow_bg = if self.winter_mode {
                            secondary_container
                        } else if snow_resp.hovered() {
                            well
                        } else {
                            egui::Color32::from_rgba_unmultiplied(well.r(), well.g(), well.b(), 140)
                        };
                        ui.painter().rect_filled(snow_rect, egui::CornerRadius::same(11), snow_bg);
                        let snow_col = if self.winter_mode {
                            accent
                        } else {
                            text_muted
                        };
                        draw_snowflake_icon(ui.painter(), snow_rect.center(), 5.5, snow_col);
                        if snow_resp.clicked() {
                            self.winter_mode = !self.winter_mode;
                            self.save_settings();
                        }

                        ui.add_space(8.0);
                        // Single compact Material 3 color-dot dropdown button
                        let (theme_btn_rect, theme_btn_resp) =
                            ui.allocate_exact_size(egui::vec2(34.0, 22.0), egui::Sense::click());
                        let pill_bg = if self.theme_menu_open || theme_btn_resp.hovered() {
                            secondary_container
                        } else {
                            well
                        };
                        ui.painter().rect_filled(
                            theme_btn_rect,
                            egui::CornerRadius::same(11),
                            pill_bg,
                        );
                        ui.painter().circle_filled(
                            egui::pos2(theme_btn_rect.left() + 11.0, theme_btn_rect.center().y),
                            6.5,
                            accent,
                        );
                        let chevy = if self.theme_menu_open { -2.0_f32 } else { 2.0_f32 };
                        let cx = theme_btn_rect.right() - 9.5;
                        let cy = theme_btn_rect.center().y;
                        let chev_col = if self.theme_menu_open {
                            on_secondary_container
                        } else {
                            text_secondary
                        };
                        ui.painter().line_segment(
                            [egui::pos2(cx - 3.5, cy - chevy), egui::pos2(cx, cy + chevy)],
                            egui::Stroke::new(1.6_f32, chev_col),
                        );
                        ui.painter().line_segment(
                            [egui::pos2(cx, cy + chevy), egui::pos2(cx + 3.5, cy - chevy)],
                            egui::Stroke::new(1.6_f32, chev_col),
                        );
                        if theme_btn_resp.clicked() {
                            self.theme_menu_open = !self.theme_menu_open;
                        }

                        let target_tm = if self.theme_menu_open { 1.0_f32 } else { 0.0_f32 };
                        let tm_k = 1.0 - (-dt * 14.0).exp();
                        self.theme_menu_anim += (target_tm - self.theme_menu_anim) * tm_k;
                        if (self.theme_menu_anim - target_tm).abs() < 0.005 {
                            self.theme_menu_anim = target_tm;
                        } else {
                            ctx.request_repaint();
                        }

                        if self.theme_menu_anim > 0.02 {
                            let anim = self.theme_menu_anim;
                            let cols = 2_usize;
                            let rows = Md3Theme::ALL.len().div_ceil(cols);
                            let drop_w = 66.0_f32;
                            let full_h = rows as f32 * 26.0 + (rows.saturating_sub(1)) as f32 * 4.0 + 16.0;
                            let cur_h = (full_h * anim).max(10.0);
                            let drop_pos = egui::pos2(
                                (theme_btn_rect.center().x - drop_w * 0.5).max(8.0),
                                theme_btn_rect.bottom() + 6.0,
                            );
                            let mut hovered_theme: Option<Md3Theme> = None;
                            let area_resp = egui::Area::new(egui::Id::new("theme_color_dropdown"))
                                .order(egui::Order::Foreground)
                                .fixed_pos(drop_pos)
                                .show(ctx, |ui| {
                                    if anim < 0.98 {
                                        let clip_rect =
                                            egui::Rect::from_min_size(drop_pos, egui::vec2(drop_w, cur_h));
                                        ui.set_clip_rect(clip_rect);
                                    }
                                    egui::Frame::new()
                                        .fill(surface)
                                        .stroke(egui::Stroke::new(1.0_f32, well))
                                        .corner_radius(egui::CornerRadius::same(16))
                                        .inner_margin(egui::Margin::same(6))
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                                            for (row_i, chunk) in Md3Theme::ALL.chunks(cols).enumerate() {
                                                ui.horizontal(|ui| {
                                                    for (col_i, &t_opt) in chunk.iter().enumerate() {
                                                        let i = row_i * cols + col_i;
                                                        let item_t = (anim * rows as f32 - row_i as f32 * 0.5).clamp(0.0, 1.0);
                                                        let (_, _, _, _, swatch_col, _, _, _) = t_opt.colors();
                                                        let (dot_rect, dot_resp) = ui.allocate_exact_size(
                                                            egui::vec2(25.0, 26.0),
                                                            egui::Sense::click(),
                                                        );
                                                        if dot_resp.hovered() {
                                                            hovered_theme = Some(t_opt);
                                                        }
                                                        let is_cur = self.theme == t_opt;
                                                        let r = (if dot_resp.hovered() { 9.0 } else { 7.5 }) * item_t;
                                                        if r > 0.5 {
                                                            ui.painter().circle_filled(
                                                                dot_rect.center(),
                                                                r,
                                                                swatch_col,
                                                            );
                                                            if is_cur || dot_resp.hovered() {
                                                                ui.painter().circle_stroke(
                                                                    dot_rect.center(),
                                                                    r + 2.2,
                                                                    egui::Stroke::new(
                                                                        1.5_f32,
                                                                        if dot_resp.hovered() { swatch_col } else { text_primary },
                                                                    ),
                                                                );
                                                            }
                                                        }
                                                        let _ = i;
                                                        if dot_resp.clicked() {
                                                            self.theme = t_opt;
                                                            self.preview_theme = None;
                                                            self.theme_menu_open = false;
                                                            self.save_settings();
                                                        }
                                                    }
                                                });
                                            }
                                        });
                                });
                            if self.theme_menu_open {
                                self.preview_theme = hovered_theme;
                            } else {
                                self.preview_theme = None;
                            }
                            if ctx.input(|i| i.pointer.any_click())
                                && !theme_btn_resp.hovered()
                                && !area_resp.response.hovered()
                            {
                                self.theme_menu_open = false;
                                self.preview_theme = None;
                            }
                        } else {
                            self.preview_theme = None;
                        }
                        ui.add_space(8.0);
                        let ff_text = if self.ffmpeg.is_some() {
                            self.t("FFmpeg готов", "FFmpeg ready")
                        } else {
                            self.t("FFmpeg не найден", "FFmpeg missing")
                        };
                        let ff_color = if self.ffmpeg.is_some() {
                            text_muted
                        } else {
                            egui::Color32::from_rgb(220, 95, 95)
                        };
                        ui.label(egui::RichText::new(ff_text).size(12.0).color(ff_color));
                    });
                });

                ui.add_space(16.0);

                // Two-column studio layout (explicit widths so columns never overlap)
                let total_w = ui.available_width();
                let gap = 16.0_f32;
                let left_w = (total_w * 0.40).clamp(250.0, 310.0);
                let right_w = (total_w - left_w - gap).max(260.0);
                let col_h = ui.available_height();

                ui.horizontal_top(|ui| {
                    // LEFT COLUMN: Source, Format, Sliders, 8D (scrollable so nothing ever clips)
                    ui.allocate_ui_with_layout(
                        egui::vec2(left_w, col_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |left_outer| {
                            left_outer.set_max_width(left_w);
                            egui::ScrollArea::vertical()
                                .id_salt("left_col_scroll")
                                .show(left_outer, |left| {
                                    egui::Frame::new()
                                        .fill(surface_card)
                                        .stroke(egui::Stroke::NONE)
                                        .corner_radius(egui::CornerRadius::same(24))
                                        .inner_margin(egui::Margin::same(14))
                                        .show(left, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(egui::RichText::new(self.t("Источник", "Source")).size(13.0).color(text_secondary));
                                    ui.add_space(8.0);

                                    let hint = self.t("Путь к файлу или папке", "File or folder path");
                                    let browse_lbl = self.t("Файл", "File");
                                    let folder_lbl = self.t("Папка", "Folder");
                                    ui.horizontal(|ui| {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add(egui::Button::new(folder_lbl).min_size(egui::vec2(54.0, 30.0))).clicked() {
                                                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                                    self.input_path = folder.display().to_string();
                                                    self.refresh_folder();
                                                    self.status = format!(
                                                        "{}: {} ({})",
                                                        self.t("Папка", "Folder"),
                                                        folder.file_name().and_then(|s| s.to_str()).unwrap_or(""),
                                                        self.folder_tracks.len()
                                                    );
                                                }
                                            }
                                            if ui.add(egui::Button::new(browse_lbl).min_size(egui::vec2(54.0, 30.0))).clicked() {
                                                if let Some(file) = rfd::FileDialog::new()
                                                    .add_filter("Audio / Video", AUDIO_EXTS)
                                                    .pick_file()
                                                {
                                                    self.input_path = file.display().to_string();
                                                    self.refresh_folder();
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

                                    ui.add_space(8.0);

                                    let refresh_lbl = self.t("Обновить", "Refresh");
                                    let empty_msg = self.t("Нет треков в папке", "No tracks in folder");
                                    let pick_msg = self.t("Из папки рядом", "From folder");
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

                                    ui.horizontal(|ui| {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add(egui::Button::new(refresh_lbl).min_size(egui::vec2(68.0, 28.0))).clicked() {
                                                self.refresh_folder();
                                            }
                                            egui::ComboBox::from_id_salt("folder_tracks")
                                                .selected_text(selected_text)
                                                .width(ui.available_width())
                                                .truncate()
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

                            left.add_space(12.0);

                            egui::Frame::new()
                                .fill(surface_card)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(egui::CornerRadius::same(24))
                                .inner_margin(egui::Margin::same(14))
                                .show(left, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(egui::RichText::new(self.t("Формат вывода", "Export format")).size(13.0).color(text_secondary));
                                    ui.add_space(6.0);
                                    let prev_fmt = self.format;
                                    let current_fmt_label = self.format.label(self.lang);
                                    egui::ComboBox::from_id_salt("output_format")
                                        .selected_text(current_fmt_label)
                                        .width(ui.available_width())
                                        .truncate()
                                        .show_ui(ui, |ui| {
                                            for &fmt in OutputFormat::ALL {
                                                ui.selectable_value(&mut self.format, fmt, fmt.label(self.lang));
                                            }
                                        });
                                    if self.format != prev_fmt {
                                        self.save_settings();
                                    }

                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("Громкость", "Volume")).size(12.0).color(text_secondary));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(egui::RichText::new(format!("{}/60", self.volume_level)).size(12.0).color(text_muted));
                                        });
                                    });
                                    ui.spacing_mut().slider_width = (ui.available_width() - 10.0).max(100.0);
                                    if ui.add(egui::Slider::new(&mut self.volume_level, 1..=60).show_value(false)).changed() {
                                        self.save_settings();
                                    }

                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("Сила баса", "Bass power")).size(12.0).color(text_secondary));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(egui::RichText::new(format!("{}/60", self.bass_level)).size(12.0).color(text_muted));
                                        });
                                    });
                                    ui.spacing_mut().slider_width = (ui.available_width() - 10.0).max(100.0);
                                    if ui.add(egui::Slider::new(&mut self.bass_level, 1..=60).show_value(false)).changed() {
                                        self.save_settings();
                                    }

                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("Частота саба", "Sub-bass")).size(12.0).color(text_secondary));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            for &hz in &[80_u16, 65, 50, 35] {
                                                let active = self.sub_hz == hz;
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            egui::RichText::new(format!("{hz}Hz"))
                                                                .size(10.5)
                                                                .color(if active { on_primary } else { text_secondary }),
                                                        )
                                                        .fill(if active { accent } else { well })
                                                        .corner_radius(egui::CornerRadius::same(8))
                                                        .min_size(egui::vec2(38.0, 20.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    self.sub_hz = hz;
                                                    self.save_settings();
                                                }
                                            }
                                        });
                                    });

                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("Высокие (Treble)", "Treble")).size(12.0).color(text_secondary));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(egui::RichText::new(format!("{:+.1} dB", self.treble_db)).size(12.0).color(text_muted));
                                        });
                                    });
                                    ui.spacing_mut().slider_width = (ui.available_width() - 10.0).max(100.0);
                                    if ui.add(egui::Slider::new(&mut self.treble_db, -6.0_f32..=12.0_f32).show_value(false)).changed() {
                                        self.save_settings();
                                    }

                                    ui.add_space(4.0);
                                    let anti_clip_lbl = self.t("Без клиппинга", "Anti-clip");
                                    let tags_lbl = self.t("Теги и обложка", "Tags & cover");
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut self.anti_clip, anti_clip_lbl).changed() {
                                            self.save_settings();
                                        }
                                        if ui.checkbox(&mut self.keep_metadata, tags_lbl).changed() {
                                            self.save_settings();
                                        }
                                    });

                                    ui.add_space(6.0);
                                    ui.label(egui::RichText::new(self.t("Обрезка и Fade", "Trim & Fade")).size(12.0).color(text_secondary));
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("От", "From")).size(11.0).color(text_muted));
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut self.trim_start)
                                                    .desired_width(58.0)
                                                    .hint_text("0:00"),
                                            )
                                            .lost_focus()
                                        {
                                            self.save_settings();
                                        }
                                        ui.label(egui::RichText::new(self.t("До", "To")).size(11.0).color(text_muted));
                                        if ui
                                            .add(
                                                egui::TextEdit::singleline(&mut self.trim_end)
                                                    .desired_width(58.0)
                                                    .hint_text("1:30"),
                                            )
                                            .lost_focus()
                                        {
                                            self.save_settings();
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Fade In {:.1}s", self.fade_in_sec)).size(11.0).color(text_muted));
                                        ui.spacing_mut().slider_width = 72.0;
                                        if ui.add(egui::Slider::new(&mut self.fade_in_sec, 0.0_f32..=8.0_f32).show_value(false)).changed() {
                                            self.save_settings();
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Fade Out {:.1}s", self.fade_out_sec)).size(11.0).color(text_muted));
                                        ui.spacing_mut().slider_width = 66.0;
                                        if ui.add(egui::Slider::new(&mut self.fade_out_sec, 0.0_f32..=8.0_f32).show_value(false)).changed() {
                                            self.save_settings();
                                        }
                                    });

                                    if self.has_tempo_ramp_selected() {
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(self.t("Смены темпа", "Tempo switches")).size(12.0).color(text_secondary));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                let lbl = if self.tempo_switches == 1 {
                                                    self.t("1 раз (плавно)", "1x (ramp)").to_owned()
                                                } else {
                                                    format!("{}x", self.tempo_switches)
                                                };
                                                ui.label(egui::RichText::new(lbl).size(12.0).color(text_muted));
                                            });
                                        });
                                        ui.spacing_mut().slider_width = (ui.available_width() - 10.0).max(100.0);
                                        if ui.add(egui::Slider::new(&mut self.tempo_switches, 1..=8).show_value(false)).changed() {
                                            self.save_settings();
                                        }

                                        // Animated MD3 Expressive wavy tempo indicator
                                        let (wave_rect, _) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 32.0),
                                            egui::Sense::hover(),
                                        );
                                        let wp = ui.painter_at(wave_rect);
                                        wp.rect_filled(wave_rect, egui::CornerRadius::same(12), well);
                                        let pts_count = 48_usize;
                                        let freq = self.tempo_switches as f32;
                                        let phase = (ctx.input(|i| i.time) as f32) * (1.2 + freq * 0.45);
                                        let mut wave_pts = Vec::with_capacity(pts_count);
                                        for i in 0..pts_count {
                                            let u = i as f32 / (pts_count - 1) as f32;
                                            let x = wave_rect.left() + 10.0 + u * (wave_rect.width() - 20.0);
                                            let amp = 7.0 * (0.35 + 0.65 * u);
                                            let y = wave_rect.center().y + (u * std::f32::consts::TAU * freq - phase).sin() * amp;
                                            wave_pts.push(egui::pos2(x, y));
                                        }
                                        wp.add(egui::Shape::line(wave_pts, egui::Stroke::new(2.5_f32, accent)));
                                    }

                                    if self.has_8d_selected() {
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(self.t("Скорость 8D", "8D Speed")).size(12.0).color(text_secondary));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(egui::RichText::new(format!("{:.2} Hz", self.speed_8d)).size(12.0).color(text_muted));
                                            });
                                        });
                                        ui.spacing_mut().slider_width = (ui.available_width() - 10.0).max(100.0);
                                        if ui.add(egui::Slider::new(&mut self.speed_8d, 0.05_f32..=1.50_f32).show_value(false)).changed() {
                                            self.save_settings();
                                        }

                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(self.t("Нарисуй путь звука", "Draw 8D path")).size(12.0).color(text_secondary));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if !self.drawn_8d.is_empty() && ui.small_button(self.t("Сброс", "Clear")).clicked() {
                                                    self.drawn_8d.clear();
                                                }
                                            });
                                        });
                                        let (pad_rect, pad_resp) = ui.allocate_exact_size(
                                            egui::vec2(ui.available_width(), 64.0),
                                            egui::Sense::click_and_drag(),
                                        );
                                        let p = ui.painter_at(pad_rect);
                                        p.rect_filled(pad_rect, egui::CornerRadius::same(12), well);
                                        p.circle_stroke(pad_rect.center(), 9.0, egui::Stroke::new(1.0_f32, text_muted));
                                        p.text(pad_rect.left_center() + egui::vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, "L", egui::FontId::proportional(11.0), text_muted);
                                        p.text(pad_rect.right_center() - egui::vec2(8.0, 0.0), egui::Align2::RIGHT_CENTER, "R", egui::FontId::proportional(11.0), text_muted);

                                        if pad_resp.drag_started() {
                                            self.drawn_8d.clear();
                                        }
                                        if pad_resp.dragged() || pad_resp.clicked() {
                                            if let Some(pos) = pad_resp.interact_pointer_pos() {
                                                let nx = ((pos.x - pad_rect.center().x) / (pad_rect.width() * 0.5)).clamp(-1.0, 1.0);
                                                let ny = ((pos.y - pad_rect.center().y) / (pad_rect.height() * 0.5)).clamp(-1.0, 1.0);
                                                let norm = egui::pos2(nx, ny);
                                                if self.drawn_8d.last().map(|last| last.distance(norm) > 0.04).unwrap_or(true) {
                                                    self.drawn_8d.push(norm);
                                                }
                                            }
                                        }
                                        if !self.drawn_8d.is_empty() {
                                            if self.drawn_8d.len() >= 2 {
                                                let screen_pts: Vec<egui::Pos2> = self
                                                    .drawn_8d
                                                    .iter()
                                                    .map(|pt| {
                                                        egui::pos2(
                                                            pad_rect.center().x + pt.x * (pad_rect.width() * 0.5),
                                                            pad_rect.center().y + pt.y * (pad_rect.height() * 0.5),
                                                        )
                                                    })
                                                    .collect();
                                                p.add(egui::Shape::line(screen_pts.clone(), egui::Stroke::new(2.0_f32, accent)));
                                                let t = ctx.input(|i| i.time) as f32 * self.speed_8d;
                                                let idx = ((t.fract() * screen_pts.len() as f32) as usize).min(screen_pts.len() - 1);
                                                p.circle_filled(screen_pts[idx], 4.0, text_primary);
                                                ctx.request_repaint();
                                            } else {
                                                let pt = self.drawn_8d[0];
                                                let sp = egui::pos2(
                                                    pad_rect.center().x + pt.x * (pad_rect.width() * 0.5),
                                                    pad_rect.center().y + pt.y * (pad_rect.height() * 0.5),
                                                );
                                                p.circle_filled(sp, 5.0, accent);
                                            }
                                        } else {
                                            let prev_pan = self.pan_8d;
                                            let pan_label = self.pan_8d.label(self.lang);
                                            ui.add_space(4.0);
                                            egui::ComboBox::from_id_salt("pan_8d_dir")
                                                .selected_text(pan_label)
                                                .width(ui.available_width())
                                                .truncate()
                                                .show_ui(ui, |ui| {
                                                    for &p in Pan8D::ALL {
                                                        ui.selectable_value(&mut self.pan_8d, p, p.label(self.lang));
                                                    }
                                                });
                                            if self.pan_8d != prev_pan {
                                                self.save_settings();
                                            }
                                        }
                                    }
                                });
                                });
                        },
                    );

                    ui.add_space(gap);

                    // RIGHT COLUMN: Searchable 32 Presets
                    ui.allocate_ui_with_layout(
                        egui::vec2(right_w, col_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |right| {
                            right.set_max_width(right_w);

                            egui::Frame::new()
                                .fill(surface_card)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(egui::CornerRadius::same(24))
                                .inner_margin(egui::Margin::same(14))
                                .show(right, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(self.t("Режимы", "Presets")).size(13.0).color(text_secondary));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(egui::RichText::new(MODES.len().to_string()).size(12.0).color(text_muted));
                                            ui.add_space(6.0);
                                            let stack_lbl = if self.multi_mode {
                                                self.t("Стек (до 3): ВКЛ", "Stack (max 3): ON")
                                            } else {
                                                self.t("+ Стек (до 3)", "+ Stack (max 3)")
                                            };
                                            if ui.selectable_label(self.multi_mode, stack_lbl).clicked() {
                                                self.multi_mode = !self.multi_mode;
                                                sanitize_modes(&mut self.selected_modes, self.multi_mode);
                                                self.save_settings();
                                            }
                                        });
                                    });
                                    if self.selected_modes.len() > 1 {
                                        ui.add_space(4.0);
                                        let names: Vec<&str> = self
                                            .selected_modes
                                            .iter()
                                            .map(|&i| MODES[i].label(self.lang).split(" — ").next().unwrap_or(""))
                                            .collect();
                                        ui.label(
                                            egui::RichText::new(format!("{} {}", self.t("Микс:", "Mix:"), names.join(" + ")))
                                                .size(12.0)
                                                .color(accent),
                                        );
                                    }
                                    ui.add_space(6.0);
                                    // User Presets bar
                                    let preset_hint = self.t("Имя пресета...", "Preset name...");
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.preset_name_buf)
                                                .desired_width(110.0)
                                                .hint_text(preset_hint),
                                        );
                                        if ui
                                            .add_enabled(
                                                !self.preset_name_buf.trim().is_empty(),
                                                egui::Button::new(self.t("Сохранить", "Save")),
                                            )
                                            .clicked()
                                        {
                                            let fmt_idx = OutputFormat::ALL
                                                .iter()
                                                .position(|&f| f == self.format)
                                                .unwrap_or(0);
                                            let pan_idx = Pan8D::ALL
                                                .iter()
                                                .position(|&p| p == self.pan_8d)
                                                .unwrap_or(0);
                                            let preset = UserPreset {
                                                name: self.preset_name_buf.trim().to_owned(),
                                                modes: self.selected_modes.clone(),
                                                multi_mode: self.multi_mode,
                                                volume_level: self.volume_level,
                                                bass_level: self.bass_level,
                                                sub_hz: self.sub_hz,
                                                treble_db: self.treble_db,
                                                format_idx: fmt_idx,
                                                pan_idx,
                                                speed_8d: self.speed_8d,
                                                tempo_switches: self.tempo_switches,
                                            };
                                            if let Some(existing) = self.presets.iter().position(|p| p.name == preset.name) {
                                                self.presets[existing] = preset;
                                                self.selected_preset_idx = Some(existing);
                                            } else {
                                                self.presets.push(preset);
                                                self.selected_preset_idx = Some(self.presets.len() - 1);
                                            }
                                            self.preset_name_buf.clear();
                                            self.save_settings();
                                        }

                                        let preset_label = self
                                            .selected_preset_idx
                                            .and_then(|i| self.presets.get(i))
                                            .map(|p| p.name.as_str())
                                            .unwrap_or(self.t("Пресеты", "Presets"));
                                        let mut apply_idx: Option<usize> = None;
                                        egui::ComboBox::from_id_salt("user_presets_combo")
                                            .selected_text(preset_label)
                                            .width(120.0)
                                            .truncate()
                                            .show_ui(ui, |ui| {
                                                if self.presets.is_empty() {
                                                    ui.label(self.t("Нет пресетов", "No presets"));
                                                } else {
                                                    for (i, p) in self.presets.iter().enumerate() {
                                                        if ui.selectable_label(self.selected_preset_idx == Some(i), &p.name).clicked() {
                                                            apply_idx = Some(i);
                                                        }
                                                    }
                                                }
                                            });
                                        if let Some(i) = apply_idx {
                                            if let Some(p) = self.presets.get(i).cloned() {
                                                self.selected_preset_idx = Some(i);
                                                self.selected_modes = p.modes;
                                                self.multi_mode = p.multi_mode;
                                                sanitize_modes(&mut self.selected_modes, self.multi_mode);
                                                self.volume_level = p.volume_level;
                                                self.bass_level = p.bass_level;
                                                self.sub_hz = p.sub_hz;
                                                self.treble_db = p.treble_db;
                                                if let Some(&fmt) = OutputFormat::ALL.get(p.format_idx) {
                                                    self.format = fmt;
                                                }
                                                if let Some(&pan) = Pan8D::ALL.get(p.pan_idx) {
                                                    self.pan_8d = pan;
                                                }
                                                self.speed_8d = p.speed_8d;
                                                self.tempo_switches = p.tempo_switches;
                                                self.save_settings();
                                            }
                                        }
                                        if let Some(i) = self.selected_preset_idx {
                                            if i < self.presets.len() && ui.small_button("X").clicked() {
                                                self.presets.remove(i);
                                                self.selected_preset_idx = None;
                                                self.save_settings();
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);

                                    let search_hint = self.t("Поиск", "Search");
                                    let clear_lbl = self.t("Сброс", "Clear");
                                    ui.horizontal(|ui| {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.add_enabled(!self.mode_search.is_empty(), egui::Button::new(clear_lbl)).clicked() {
                                                self.mode_search.clear();
                                            }
                                            ui.add(
                                                egui::TextEdit::singleline(&mut self.mode_search)
                                                    .id(egui::Id::new("mode_search_input"))
                                                    .desired_width(f32::INFINITY)
                                                    .hint_text(search_hint),
                                            );
                                        });
                                    });

                                    ui.add_space(8.0);

                                    let query = self.mode_search.trim().to_lowercase();
                                    let words: Vec<&str> = query.split_whitespace().collect();
                                    let mut ordered_indices: Vec<usize> = (0..MODES.len()).collect();
                                    ordered_indices.sort_by_key(|&idx| (!self.favorites.contains(&idx), idx));
                                    egui::ScrollArea::vertical()
                                        .max_height((col_h - 140.0).max(200.0))
                                        .show(ui, |ui| {
                                            let mut any_shown = false;
                                            let row_w = (ui.available_width() - 10.0).max(100.0);
                                            for idx in ordered_indices {
                                                let mode = &MODES[idx];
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
                                                let is_sel = self.selected_modes.contains(&idx);
                                                let is_fav = self.favorites.contains(&idx);
                                                let (row_rect, row_resp) = ui.allocate_exact_size(
                                                    egui::vec2(row_w, 32.0),
                                                    egui::Sense::click(),
                                                );
                                                if is_sel || row_resp.hovered() {
                                                    let fill = if is_sel {
                                                        secondary_container
                                                    } else {
                                                        well
                                                    };
                                                    ui.painter().rect_filled(
                                                        row_rect,
                                                        egui::CornerRadius::same(16),
                                                        fill,
                                                    );
                                                }

                                                let star_rect = egui::Rect::from_center_size(
                                                    egui::pos2(row_rect.right() - 16.0, row_rect.center().y),
                                                    egui::vec2(24.0, 24.0),
                                                );
                                                let star_resp = ui.interact(
                                                    star_rect,
                                                    ui.id().with(("fav_star", idx)),
                                                    egui::Sense::click(),
                                                );
                                                let star_col = if is_fav {
                                                    accent
                                                } else if star_resp.hovered() {
                                                    text_secondary
                                                } else {
                                                    text_muted
                                                };
                                                draw_star(ui.painter(), star_rect.center(), 6.5, is_fav, star_col);

                                                let text_clip = egui::Rect::from_min_max(
                                                    egui::pos2(row_rect.left() + 14.0, row_rect.top()),
                                                    egui::pos2(row_rect.right() - 30.0, row_rect.bottom()),
                                                );
                                                let mut job = egui::text::LayoutJob::simple_singleline(
                                                    label.to_owned(),
                                                    egui::FontId::proportional(13.0),
                                                    if is_sel { on_secondary_container } else { text_secondary },
                                                );
                                                job.wrap.max_width = text_clip.width();
                                                job.wrap.max_rows = 1;
                                                job.wrap.break_anywhere = false;
                                                let galley = ui.fonts(|f| f.layout_job(job));
                                                ui.painter_at(text_clip).galley(
                                                    egui::pos2(
                                                        text_clip.left(),
                                                        row_rect.center().y - galley.size().y * 0.5,
                                                    ),
                                                    galley,
                                                    text_primary,
                                                );

                                                if star_resp.clicked() {
                                                    if let Some(pos) = self.favorites.iter().position(|&x| x == idx) {
                                                        self.favorites.remove(pos);
                                                    } else {
                                                        self.favorites.push(idx);
                                                    }
                                                    self.save_settings();
                                                } else if row_resp.clicked() {
                                                    if self.multi_mode {
                                                        if let Some(pos) = self.selected_modes.iter().position(|&x| x == idx) {
                                                            if self.selected_modes.len() > 1 {
                                                                self.selected_modes.remove(pos);
                                                            }
                                                        } else if self.selected_modes.len() < 3 {
                                                            self.selected_modes.push(idx);
                                                        }
                                                    } else {
                                                        self.selected_modes = vec![idx];
                                                    }
                                                    sanitize_modes(&mut self.selected_modes, self.multi_mode);
                                                    self.save_settings();
                                                }
                                            }
                                            if !any_shown {
                                                ui.label(
                                                    egui::RichText::new(self.t("Ничего не найдено", "No matches"))
                                                        .size(13.0)
                                                        .color(text_muted),
                                                );
                                            }
                                        });
                                });
                        },
                    );
                });
            });

        if self.winter_mode {
            let winter_p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("winter_vibe_overlay"),
            ));
            let srect = ctx.screen_rect();
            let now_w = ctx.input(|i| i.time) as f32;
            let dt_w = if is_active_window { dt_col } else { 0.0 };

            // Festive fairy-lights garland along the top edge
            let bulbs = 22_usize;
            let bulb_palette = [
                egui::Color32::from_rgb(255, 214, 112), // warm gold
                egui::Color32::from_rgb(152, 224, 255), // ice blue
                egui::Color32::from_rgb(166, 242, 209), // mint
                egui::Color32::from_rgb(255, 168, 178), // cozy coral
                egui::Color32::from_rgb(208, 188, 255), // lilac
            ];
            let mut wire_pts = Vec::with_capacity(bulbs + 1);
            for i in 0..=bulbs {
                let u = i as f32 / bulbs as f32;
                let x = srect.left() + u * srect.width();
                let sag = ((u * 4.0 * std::f32::consts::PI).sin().abs()) * 7.0;
                wire_pts.push(egui::pos2(x, srect.top() + 2.0 + sag));
            }
            winter_p.add(egui::Shape::line(
                wire_pts.clone(),
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(200, 220, 240, 38)),
            ));
            for (i, pt) in wire_pts.iter().enumerate().skip(1).take(bulbs - 1) {
                let c = bulb_palette[i % bulb_palette.len()];
                let twinkle = 0.55 + 0.45 * (now_w * 2.4 + i as f32 * 0.9).sin();
                let glow_a = (26.0 * twinkle) as u8;
                let core_a = (150.0 + 100.0 * twinkle) as u8;
                let bp = egui::pos2(pt.x, pt.y + 3.0);
                winter_p.circle_filled(
                    bp,
                    8.5,
                    egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), glow_a),
                );
                winter_p.circle_filled(
                    bp,
                    2.6,
                    egui::Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), core_a),
                );
            }

            // Interactive drifting snowfall (gently swirls away from cursor)
            let mx = self.smooth_mx;
            let my = self.smooth_my;
            let has_mouse = self.lens_alpha > 0.05;
            for f in &mut self.snowflakes {
                f.y += f.speed * dt_w;
                f.x += (now_w * 0.9 + f.phase).sin() * f.drift * dt_w;
                if f.y > 1.03 {
                    f.y = -0.03;
                    f.x = (f.x + 0.37).fract();
                }
                if f.x < -0.02 {
                    f.x = 1.02;
                } else if f.x > 1.02 {
                    f.x = -0.02;
                }
                let mut sx = srect.left() + f.x * srect.width();
                let mut sy = srect.top() + f.y * srect.height();
                if has_mouse {
                    let dx = sx - mx;
                    let dy = sy - my;
                    let dist = (dx * dx + dy * dy).sqrt();
                    if dist < 110.0 && dist > 1.0 {
                        let push = (1.0 - dist / 110.0) * 18.0;
                        sx += (dx / dist) * push;
                        sy += (dy / dist) * push;
                    }
                }
                let col = egui::Color32::from_rgba_unmultiplied(228, 244, 255, f.alpha);
                if f.r > 3.2 {
                    draw_snowflake_icon(&winter_p, egui::pos2(sx, sy), f.r, col);
                } else {
                    winter_p.circle_filled(egui::pos2(sx, sy), f.r, col);
                }
            }
        }

        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            let rect = ctx.screen_rect();
            painter.rect_filled(
                rect,
                0.0,
                egui::Color32::from_rgba_unmultiplied(20, 20, 22, 210),
            );
            painter.rect_stroke(
                rect.shrink(16.0),
                egui::CornerRadius::same(12),
                egui::Stroke::new(1.5_f32, accent),
                egui::StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                self.t("Отпусти файл сюда", "Drop file here"),
                egui::FontId::proportional(20.0),
                text_primary,
            );
        }
    }
}

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).ok();
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([820.0, 640.0])
        .with_min_inner_size([720.0, 560.0])
        .with_maximized(true)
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
        Box::new(|_cc| Ok(Box::new(BassBoostApp::new()))),
    )
}
