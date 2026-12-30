use std::fs;
use std::path::PathBuf;
use std::ptr;

use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, RegCloseKey,
    RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, VK_F5,
};

use crate::generator::{ContentMode, GenConfig, MAX_COUNT, MIN_COUNT, PovMode};
use crate::langs::LanguageId;
use crate::poem::PoemStyle;

pub const SLOT_COUNT: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HotkeySlot {
    QuickPaste = 0,
    Generate = 1,
    RandomAll = 2,
    ToggleLang = 3,
}

impl HotkeySlot {
    pub const ALL: [HotkeySlot; SLOT_COUNT] = [
        HotkeySlot::QuickPaste,
        HotkeySlot::Generate,
        HotkeySlot::RandomAll,
        HotkeySlot::ToggleLang,
    ];

    pub fn label(self) -> &'static str {
        match self {
            HotkeySlot::QuickPaste => "Quick Generate & Paste (global):",
            HotkeySlot::Generate => "Generate (in-app):",
            HotkeySlot::RandomAll => "Randomize All (in-app):",
            HotkeySlot::ToggleLang => "Toggle EN / VI (global):",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct HotkeyBinding {
    pub enabled: bool,
    pub modifiers: u32,
    pub vk: u32,
}

impl HotkeyBinding {
    pub fn register_flags(self) -> u32 {
        (self.modifiers & (MOD_CONTROL | MOD_ALT | MOD_SHIFT)) | MOD_NOREPEAT
    }

    pub fn is_set(self) -> bool {
        self.vk != 0 || self.modifiers != 0
    }

    pub fn format(self) -> String {
        if !self.is_set() {
            return "(Not set)".to_string();
        }
        let mut parts = Vec::new();
        if (self.modifiers & MOD_CONTROL) != 0 {
            parts.push("Ctrl".to_string());
        }
        if (self.modifiers & MOD_ALT) != 0 {
            parts.push("Alt".to_string());
        }
        if (self.modifiers & MOD_SHIFT) != 0 {
            parts.push("Shift".to_string());
        }
        if self.vk != 0 {
            parts.push(vk_name(self.vk));
        }
        parts.join("+")
    }
}

fn vk_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).unwrap_or('?').to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x70 + 1),
        0x20 => "Space".to_string(),
        0x2D => "Ins".to_string(),
        0x2E => "Del".to_string(),
        0x24 => "Home".to_string(),
        0x23 => "End".to_string(),
        0x21 => "PgUp".to_string(),
        0x22 => "PgDn".to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        _ => format!("VK_{vk:02X}"),
    }
}

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub bindings: [HotkeyBinding; SLOT_COUNT],
    pub gen_cfg: GenConfig,
    pub auto_copy: bool,
    pub quick_paste_enabled: bool,
    pub dark_theme: bool,
    pub startup_enabled: bool,
    pub win_w: i32,
    pub win_h: i32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            bindings: [
                HotkeyBinding {
                    enabled: true,
                    modifiers: MOD_CONTROL | MOD_ALT,
                    vk: b'G' as u32,
                },
                HotkeyBinding {
                    enabled: true,
                    modifiers: 0,
                    vk: VK_F5 as u32,
                },
                HotkeyBinding {
                    enabled: true,
                    modifiers: MOD_CONTROL,
                    vk: b'R' as u32,
                },
                HotkeyBinding {
                    enabled: true,
                    modifiers: MOD_CONTROL,
                    vk: b'L' as u32,
                },
            ],
            gen_cfg: GenConfig::default(),
            auto_copy: true,
            quick_paste_enabled: true,
            dark_theme: false,
            startup_enabled: false,
            win_w: 0,
            win_h: 0,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        return Some(dir.join("random-bs-gen.cfg"));
    }
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("random-bs-gen.cfg"))
}

impl AppSettings {
    pub fn load() -> Self {
        let mut settings = Self::default();
        if let Some(path) = config_path()
            && let Ok(content) = fs::read_to_string(path)
        {
            settings.parse_str(&content);
        } else if let Some(appdata) = std::env::var_os("APPDATA")
            && let Ok(content) =
                fs::read_to_string(PathBuf::from(appdata).join("random-bs-gen.cfg"))
        {
            settings.parse_str(&content);
        }
        settings.startup_enabled = is_startup_registry_enabled();
        settings
    }

    pub fn save(&self) {
        let Some(path) = config_path() else {
            return;
        };
        let data = self.serialize();
        if fs::write(&path, &data).is_err()
            && let Some(appdata) = std::env::var_os("APPDATA")
        {
            let _ = fs::write(PathBuf::from(appdata).join("random-bs-gen.cfg"), data);
        }
    }

    fn serialize(&self) -> String {
        let mut out = String::new();
        for (i, b) in self.bindings.iter().enumerate() {
            out.push_str(&format!(
                "slot{i}={},{},{}\n",
                u8::from(b.enabled),
                b.modifiers,
                b.vk
            ));
        }
        let mode = match self.gen_cfg.mode {
            ContentMode::RandomWords => 0,
            ContentMode::RandomChars => 1,
            ContentMode::AllRandom => 2,
            ContentMode::Poem => 3,
            ContentMode::SmartRandom => 4,
        };
        let poem_style = match self.gen_cfg.poem_style {
            PoemStyle::LucBat => 0,
            PoemStyle::SongThatLucBat => 1,
            PoemStyle::DuongLuat => 2,
        };
        let pov_mode = match self.gen_cfg.pov_mode {
            PovMode::Off => 0,
            PovMode::FirstPerson => 1,
            PovMode::ThirdPerson => 2,
        };
        let safe_name = self
            .gen_cfg
            .third_person_name
            .replace(['\r', '\n'], "")
            .trim()
            .to_string();

        out.push_str(&format!("lang_mask={}\n", self.gen_cfg.lang_mask));
        out.push_str(&format!("mode={mode}\n"));
        out.push_str(&format!("poem_style={poem_style}\n"));
        out.push_str(&format!("count={}\n", self.gen_cfg.count));
        out.push_str(&format!("random_count={}\n", u8::from(self.gen_cfg.random_count)));
        out.push_str(&format!("max_random_count={}\n", self.gen_cfg.max_random_count));
        out.push_str(&format!("include_numbers={}\n", u8::from(self.gen_cfg.include_numbers)));
        out.push_str(&format!("include_special={}\n", u8::from(self.gen_cfg.include_special)));
        out.push_str(&format!("no_spaces={}\n", u8::from(self.gen_cfg.no_spaces)));
        out.push_str(&format!("to_ascii={}\n", u8::from(self.gen_cfg.to_ascii)));
        out.push_str(&format!("dr_doom={}\n", u8::from(self.gen_cfg.dr_doom)));
        out.push_str(&format!("pov_mode={pov_mode}\n"));
        out.push_str(&format!("pov_rate={}\n", self.gen_cfg.pov_rate));
        out.push_str(&format!("third_person_name={safe_name}\n"));
        out.push_str(&format!(
            "capitalize_sentence={}\n",
            u8::from(self.gen_cfg.capitalize_sentence)
        ));
        out.push_str(&format!(
            "capitalize_words={}\n",
            u8::from(self.gen_cfg.capitalize_words)
        ));
        out.push_str(&format!("cap_rate={}\n", self.gen_cfg.cap_rate));
        out.push_str(&format!("include_emoji={}\n", u8::from(self.gen_cfg.include_emoji)));
        out.push_str(&format!("emoji_rate={}\n", self.gen_cfg.emoji_rate));
        out.push_str(&format!("trailing_period={}\n", u8::from(self.gen_cfg.trailing_period)));
        out.push_str(&format!("auto_copy={}\n", u8::from(self.auto_copy)));
        out.push_str(&format!(
            "quick_paste_enabled={}\n",
            u8::from(self.quick_paste_enabled)
        ));
        out.push_str(&format!("dark_theme={}\n", u8::from(self.dark_theme)));
        out.push_str(&format!("win_w={}\n", self.win_w));
        out.push_str(&format!("win_h={}\n", self.win_h));
        out
    }

    fn parse_str(&mut self, content: &str) {
        let mut saw_lang_mask = false;
        for line in content.lines() {
            let Some((key, val)) = line.trim().split_once('=') else {
                continue;
            };
            if let Some(idx_str) = key.strip_prefix("slot")
                && let Ok(idx) = idx_str.parse::<usize>()
                && idx < SLOT_COUNT
            {
                let parts: Vec<&str> = val.split(',').collect();
                if parts.len() == 3
                    && let (Ok(en), Ok(mods), Ok(vk)) = (
                        parts[0].parse::<u8>(),
                        parts[1].parse::<u32>(),
                        parts[2].parse::<u32>(),
                    )
                {
                    self.bindings[idx] = HotkeyBinding {
                        enabled: en != 0,
                        modifiers: mods & (MOD_CONTROL | MOD_ALT | MOD_SHIFT),
                        vk,
                    };
                }
                continue;
            }

            match key {
                "lang_mask" => {
                    if let Ok(m) = val.parse::<u32>() {
                        let masked = m & LanguageId::all_mask();
                        self.gen_cfg.lang_mask = if masked == 0 {
                            LanguageId::DEFAULT_MASK
                        } else {
                            masked
                        };
                        saw_lang_mask = true;
                    }
                }
                // Migrate legacy single-enum lang setting if lang_mask not present
                "lang" if !saw_lang_mask => {
                    self.gen_cfg.lang_mask = match val {
                        "0" => LanguageId::Vietnamese.bit(),
                        "1" => LanguageId::English.bit(),
                        "2" => LanguageId::Vietnamese.bit() | LanguageId::English.bit(),
                        "3" => LanguageId::British.bit(),
                        _ => LanguageId::DEFAULT_MASK,
                    };
                }
                "mode" => {
                    self.gen_cfg.mode = match val {
                        "1" => ContentMode::RandomChars,
                        "2" => ContentMode::AllRandom,
                        "3" => ContentMode::Poem,
                        "4" => ContentMode::SmartRandom,
                        _ => ContentMode::RandomWords,
                    };
                }
                "poem_style" => {
                    self.gen_cfg.poem_style = match val {
                        "1" => PoemStyle::SongThatLucBat,
                        "2" => PoemStyle::DuongLuat,
                        _ => PoemStyle::LucBat,
                    };
                }
                "count" => {
                    if let Ok(n) = val.parse::<usize>() {
                        self.gen_cfg.count = n.clamp(MIN_COUNT, MAX_COUNT);
                    }
                }
                "random_count" => self.gen_cfg.random_count = val == "1",
                "max_random_count" => {
                    if let Ok(n) = val.parse::<usize>() {
                        self.gen_cfg.max_random_count = n.clamp(MIN_COUNT, MAX_COUNT);
                    }
                }
                "include_numbers" => self.gen_cfg.include_numbers = val == "1",
                "include_special" => self.gen_cfg.include_special = val == "1",
                "no_spaces" => self.gen_cfg.no_spaces = val == "1",
                "to_ascii" | "no_diacritics" => self.gen_cfg.to_ascii = val == "1",
                "dr_doom" => self.gen_cfg.dr_doom = val == "1",
                "pov_mode" => {
                    self.gen_cfg.pov_mode = match val {
                        "1" => PovMode::FirstPerson,
                        "2" => PovMode::ThirdPerson,
                        _ => PovMode::Off,
                    };
                }
                "pov_rate" => {
                    if let Ok(n) = val.parse::<u8>() {
                        self.gen_cfg.pov_rate = n.min(100);
                    }
                }
                "third_person_name" => {
                    self.gen_cfg.third_person_name = val.trim().to_string();
                }
                "capitalize_sentence" => self.gen_cfg.capitalize_sentence = val == "1",
                "capitalize_words" => self.gen_cfg.capitalize_words = val == "1",
                "cap_rate" => {
                    if let Ok(n) = val.parse::<u8>() {
                        self.gen_cfg.cap_rate = n.min(100);
                    }
                }
                "include_emoji" => self.gen_cfg.include_emoji = val == "1",
                "emoji_rate" => {
                    if let Ok(n) = val.parse::<u8>() {
                        self.gen_cfg.emoji_rate = n.min(100);
                    }
                }
                "trailing_period" => self.gen_cfg.trailing_period = val == "1",
                "auto_copy" => self.auto_copy = val == "1",
                "quick_paste_enabled" => self.quick_paste_enabled = val == "1",
                "dark_theme" => self.dark_theme = val == "1",
                "win_w" => {
                    if let Ok(n) = val.parse::<i32>() {
                        self.win_w = n;
                    }
                }
                "win_h" => {
                    if let Ok(n) = val.parse::<i32>() {
                        self.win_h = n;
                    }
                }
                _ => {}
            }
        }
    }
}

fn to_wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE_NAME: &str = "RandomBullshitGenerator";

pub fn is_startup_registry_enabled() -> bool {
    let subkey = to_wide_z(RUN_SUBKEY);
    let val_name = to_wide_z(RUN_VALUE_NAME);
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_QUERY_VALUE, &mut hkey) != 0 {
            return false;
        }
        let res = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        );
        RegCloseKey(hkey);
        res == 0
    }
}

pub fn apply_startup_registry(enable: bool) -> bool {
    let subkey = to_wide_z(RUN_SUBKEY);
    let val_name = to_wide_z(RUN_VALUE_NAME);
    unsafe {
        let mut hkey: HKEY = ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_SET_VALUE, &mut hkey) != 0 {
            return false;
        }
        let ok = if enable {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\" --minimized", exe.display());
                let cmd_w = to_wide_z(&cmd);
                let bytes = (cmd_w.len() * std::mem::size_of::<u16>()) as u32;
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    cmd_w.as_ptr() as *const u8,
                    bytes,
                ) == 0
            } else {
                false
            }
        } else {
            let res = RegDeleteValueW(hkey, val_name.as_ptr());
            res == 0 || res == 2 // ERROR_FILE_NOT_FOUND
        };
        RegCloseKey(hkey);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_serialize_parse() {
        let mut orig = AppSettings::default();
        orig.bindings[1] = HotkeyBinding {
            enabled: true,
            modifiers: MOD_CONTROL | MOD_SHIFT,
            vk: b'V' as u32,
        };
        orig.gen_cfg.lang_mask = LanguageId::Japanese.bit() | LanguageId::French.bit();
        orig.gen_cfg.mode = ContentMode::SmartRandom;
        orig.gen_cfg.dr_doom = true;
        orig.gen_cfg.pov_mode = PovMode::ThirdPerson;
        orig.gen_cfg.pov_rate = 40;
        orig.gen_cfg.third_person_name = "DOOM".to_string();
        orig.gen_cfg.to_ascii = true;
        orig.gen_cfg.include_emoji = true;
        orig.gen_cfg.emoji_rate = 35;
        orig.auto_copy = false;
        orig.dark_theme = true;

        let raw = orig.serialize();
        let mut loaded = AppSettings::default();
        loaded.parse_str(&raw);
        assert_eq!(loaded.bindings[1], orig.bindings[1]);
        assert_eq!(loaded.gen_cfg, orig.gen_cfg);
        assert_eq!(loaded.auto_copy, orig.auto_copy);
        assert_eq!(loaded.dark_theme, orig.dark_theme);
    }

    #[test]
    fn migrates_legacy_lang_and_no_diacritics() {
        let mut loaded = AppSettings::default();
        loaded.parse_str("lang=2\nno_diacritics=1\n");
        assert_eq!(
            loaded.gen_cfg.lang_mask,
            LanguageId::Vietnamese.bit() | LanguageId::English.bit()
        );
        assert!(loaded.gen_cfg.to_ascii);
    }
}
