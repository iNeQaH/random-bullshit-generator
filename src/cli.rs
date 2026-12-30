use std::env;
#[cfg(target_os = "windows")]
use windows_sys::Win32::System::Console::{
    ATTACH_PARENT_PROCESS, AttachConsole, SetConsoleOutputCP,
};

use crate::clipboard;
use crate::generator::{ContentMode, GenConfig, MAX_COUNT, MIN_COUNT, PovMode, generate};
use crate::langs::LanguageId;
use crate::poem::PoemStyle;
use crate::rng::Rng;

pub enum CliAction {
    LaunchGui { minimized: bool },
    Handled(i32),
}

#[derive(Debug, PartialEq, Eq)]
enum ParseResult {
    Help,
    Run {
        config: GenConfig,
        randomize_all: bool,
        copy: bool,
    },
    Error(String),
}

fn parse_lang_mask(val: &str) -> Result<u32, String> {
    let lower = val.to_ascii_lowercase();
    if lower == "all" {
        return Ok(LanguageId::all_mask());
    }
    if lower == "mix" || lower == "mixed" || lower == "both" {
        return Ok(LanguageId::English.bit() | LanguageId::Vietnamese.bit());
    }
    let mut mask = 0u32;
    for part in lower.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Some(lang) = LanguageId::from_code(trimmed) else {
            return Err(format!(
                "Invalid language `{trimmed}`. Use comma-separated codes (en,vi,uk,ja,ko,zh,fr,de,es,it,pt,ru,el,ar,hi,th,la,pl) or `all`."
            ));
        };
        mask |= lang.bit();
    }
    if mask == 0 {
        return Err("No valid language specified.".to_string());
    }
    Ok(mask)
}

fn parse_args<I>(args: I) -> ParseResult
where
    I: IntoIterator<Item = String>,
{
    let mut config = GenConfig::default();
    let mut randomize_all = false;
    let mut copy = false;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" | "/?" => return ParseResult::Help,
            "-n" | "--count" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing value after `{arg}`."));
                };
                match val.parse::<usize>() {
                    Ok(n) if (MIN_COUNT..=MAX_COUNT).contains(&n) => config.count = n,
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid count `{val}` (must be {MIN_COUNT}..={MAX_COUNT})."
                        ));
                    }
                }
            }
            "-l" | "--lang" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing value after `{arg}`."));
                };
                match parse_lang_mask(&val) {
                    Ok(mask) => config.lang_mask = mask,
                    Err(e) => return ParseResult::Error(e),
                }
            }
            "-m" | "--mode" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing value after `{arg}`."));
                };
                config.mode = match val.to_ascii_lowercase().as_str() {
                    "words" | "word" | "w" => ContentMode::RandomWords,
                    "chars" | "char" | "c" => ContentMode::RandomChars,
                    "all" | "mix" | "a" => ContentMode::AllRandom,
                    "smart" | "grammar" | "sentence" | "sentences" | "s" | "smart-random" => {
                        ContentMode::SmartRandom
                    }
                    "poem" | "tho" | "p" => ContentMode::Poem,
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid mode `{val}` (use: words | chars | all | smart | poem)."
                        ));
                    }
                };
            }
            "--smart" => config.mode = ContentMode::SmartRandom,
            "--poem" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!(
                        "Missing poem style after `{arg}` (lucbat | songthat | duongluat)."
                    ));
                };
                config.mode = ContentMode::Poem;
                config.poem_style = match val.to_ascii_lowercase().as_str() {
                    "lucbat" | "68" => PoemStyle::LucBat,
                    "songthat" | "7768" => PoemStyle::SongThatLucBat,
                    "duongluat" | "78" | "74" | "tutuyet" => PoemStyle::DuongLuat,
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid poem style `{val}` (use: lucbat | songthat | duongluat)."
                        ));
                    }
                };
            }
            "--num" | "--numbers" => config.include_numbers = true,
            "--sym" | "--special" => config.include_special = true,
            "--no-spaces" | "--compact" => config.no_spaces = true,
            "--ascii" | "--no-diacritics" | "--no-accent" => config.to_ascii = true,
            "--doom" | "--dr-doom" => config.dr_doom = true,
            "--pov" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!(
                        "Missing POV mode after `{arg}` (off | first | third)."
                    ));
                };
                config.pov_mode = match val.to_ascii_lowercase().as_str() {
                    "off" | "none" | "0" => PovMode::Off,
                    "first" | "1" | "1st" | "i" => PovMode::FirstPerson,
                    "third" | "3" | "3rd" => PovMode::ThirdPerson,
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid POV mode `{val}` (use: off | first | third)."
                        ));
                    }
                };
            }
            "--pov-rate" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing 0..100 value after `{arg}`."));
                };
                match val.parse::<u8>() {
                    Ok(n) if n <= 100 => config.pov_rate = n,
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid POV rate `{val}` (must be 0..=100)."
                        ));
                    }
                }
            }
            "--name" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing name after `{arg}`."));
                };
                config.third_person_name = val;
                if config.pov_mode == PovMode::Off {
                    config.pov_mode = PovMode::ThirdPerson;
                }
            }
            "--no-cap" | "--lower" => {
                config.capitalize_sentence = false;
                config.capitalize_words = false;
            }
            "--no-cap-sentence" => config.capitalize_sentence = false,
            "--no-cap-words" => config.capitalize_words = false,
            "--cap-rate" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing 0..100 value after `{arg}`."));
                };
                match val.parse::<u8>() {
                    Ok(n) if n <= 100 => {
                        config.capitalize_words = true;
                        config.cap_rate = n;
                    }
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid capitalization rate `{val}` (must be 0..=100)."
                        ));
                    }
                }
            }
            "--emoji" => config.include_emoji = true,
            "--emoji-rate" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing 0..100 value after `{arg}`."));
                };
                match val.parse::<u8>() {
                    Ok(n) if n <= 100 => {
                        config.include_emoji = true;
                        config.emoji_rate = n;
                    }
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid emoji rate `{val}` (must be 0..=100)."
                        ));
                    }
                }
            }
            "--dot" | "--period" => config.trailing_period = true,
            "--rand-len" => {
                let Some(val) = iter.next() else {
                    return ParseResult::Error(format!("Missing max length after `{arg}`."));
                };
                match val.parse::<usize>() {
                    Ok(n) if (MIN_COUNT..=MAX_COUNT).contains(&n) => {
                        config.random_count = true;
                        config.max_random_count = n;
                    }
                    _ => {
                        return ParseResult::Error(format!(
                            "Invalid max length `{val}` (must be {MIN_COUNT}..={MAX_COUNT})."
                        ));
                    }
                }
            }
            "--all" | "--random-all" => randomize_all = true,
            "-c" | "--copy" => copy = true,
            other => {
                return ParseResult::Error(format!(
                    "Unknown argument `{other}`. Use --help for usage."
                ));
            }
        }
    }

    ParseResult::Run {
        config,
        randomize_all,
        copy,
    }
}

#[cfg(target_os = "windows")]
fn attach_parent_console() {
    unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS) != 0 {
            SetConsoleOutputCP(65001);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn attach_parent_console() {}

fn print_help() {
    println!(
        "Random Bullshit Generator (Ultra-Light Rust)
Usage:
  random-bs-gen.exe                  Open GUI window
  random-bs-gen.exe [OPTIONS]        Generate text directly to terminal

Options:
  -n, --count <1..10000>   Number of words or chars (default: 15)
  -l, --lang <codes|all>   Comma-separated language codes (default: en)
                           Available: en, vi, uk, ja, ko, zh, fr, de, es, it,
                                      pt, ru, el, ar, hi, th, la, pl, mix, all
  -m, --mode <words|chars|all|smart|poem>
                           Content mode (default: words)
      --smart              Shortcut for -m smart (grammatical English)
      --poem <lucbat|songthat|duongluat>
                           Vietnamese poem style (4 lines)
      --num, --numbers     Include numbers (0-9)
      --sym, --special     Include special characters (- , . ... # @)
      --no-spaces          Join without spaces
      --ascii              Convert all text to plain ASCII / Romanized letters
      --doom               Mix in Dr. Doom vocabulary
      --pov <off|first|third>
                           Boost 1st-person or 3rd-person pronouns
      --pov-rate <0..100>  Probability (%) for POV injection (default: 25)
      --name <TEXT>        Custom name used for 3rd-person POV
      --no-cap             Disable capitalization
      --cap-rate <0..100>  Word capitalization rate (%) (default: 15)
      --emoji              Include random emojis
      --emoji-rate <0..100> Emoji rate (%) (default: 15)
      --dot                Add trailing punctuation (. ... ? !)
      --rand-len <1..10000> Random length from 1 to max
      --all                Randomize all options
  -c, --copy               Copy generated output to Clipboard
  -h, --help               Show this help message

Examples:
  random-bs-gen.exe -n 20 -l en,ja,fr --ascii --doom --name DOOM --pov-rate 30
  random-bs-gen.exe -n 32 -l all --ascii -m chars --num --no-spaces -c"
    );
}

pub fn try_run_cli() -> CliAction {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        #[cfg(target_os = "windows")]
        {
            return CliAction::LaunchGui { minimized: false };
        }
        #[cfg(not(target_os = "windows"))]
        {
            let mut rng = Rng::new();
            let result = generate(&GenConfig::default(), &mut rng);
            println!("{result}");
            return CliAction::Handled(0);
        }
    }
    #[cfg(target_os = "windows")]
    if args.len() == 1 && matches!(args[0].as_str(), "--minimized" | "--tray") {
        return CliAction::LaunchGui { minimized: true };
    }

    attach_parent_console();

    match parse_args(args) {
        ParseResult::Help => {
            print_help();
            CliAction::Handled(0)
        }
        ParseResult::Error(msg) => {
            eprintln!("Error: {msg}");
            CliAction::Handled(1)
        }
        ParseResult::Run {
            config,
            randomize_all,
            copy,
        } => {
            let mut rng = Rng::new();
            let final_cfg = if randomize_all {
                GenConfig::randomize(&mut rng)
            } else {
                config
            };
            let result = generate(&final_cfg, &mut rng);
            println!("{result}");
            if copy {
                #[cfg(target_os = "windows")]
                let _ = clipboard::copy_text(std::ptr::null_mut(), &result);
                #[cfg(not(target_os = "windows"))]
                let _ = clipboard::copy_text(&result);
            }
            CliAction::Handled(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_combined_cli_flags() {
        let args = [
            "-n", "25", "-l", "ja,fr", "--ascii", "--doom", "--name", "DOOM", "--pov-rate", "40",
            "-m", "words", "-c",
        ]
        .into_iter()
        .map(String::from);

        match parse_args(args) {
            ParseResult::Run {
                config,
                randomize_all,
                copy,
            } => {
                assert_eq!(config.count, 25);
                assert_eq!(
                    config.lang_mask,
                    LanguageId::Japanese.bit() | LanguageId::French.bit()
                );
                assert!(config.to_ascii);
                assert!(config.dr_doom);
                assert_eq!(config.pov_mode, PovMode::ThirdPerson);
                assert_eq!(config.pov_rate, 40);
                assert_eq!(config.third_person_name, "DOOM");
                assert!(!randomize_all);
                assert!(copy);
            }
            other => panic!("Expected Run, got {other:?}"),
        }
    }

    #[test]
    fn rejects_out_of_range_count() {
        let args = ["-n", "0"].into_iter().map(String::from);
        assert!(matches!(parse_args(args), ParseResult::Error(_)));
    }

    #[test]
    fn parses_smart_mode_flags() {
        for flag_set in [vec!["-m", "smart"], vec!["--smart"]] {
            let args = flag_set.into_iter().map(String::from);
            match parse_args(args) {
                ParseResult::Run { config, .. } => {
                    assert_eq!(config.mode, ContentMode::SmartRandom);
                }
                other => panic!("Expected Run, got {other:?}"),
            }
        }
    }
}
