use crate::data::{
    DIGITS, EMOJIS, EN_BRITISH_COMMON, EN_BRITISH_COMPLEX, EN_BRITISH_SLANG, EN_CHARS,
    EN_COMMON_WORDS, EN_COMPLEX_WORDS, EN_SLANG_WORDS, SPECIAL_CHARS, VI_CHARS, VI_COMMON_WORDS,
    VI_COMPLEX_WORDS, VI_SLANG_WORDS,
};
use crate::langs::{
    AR_WORDS, DE_CHARS, DE_WORDS, DR_DOOM_WORDS, EL_CHARS, EL_WORDS, ES_CHARS, ES_WORDS, FR_CHARS,
    FR_WORDS, HI_WORDS, IT_WORDS, JA_CHARS, JA_WORDS, KO_CHARS, KO_WORDS, LA_WORDS, LanguageId,
    PL_CHARS, PL_WORDS, PT_WORDS, RU_CHARS, RU_WORDS, TH_WORDS, ZH_WORDS, char_to_ascii,
    to_ascii_str,
};
use crate::poem::{PoemStyle, generate_poem};
use crate::rng::Rng;

pub const MIN_COUNT: usize = 1;
pub const MAX_COUNT: usize = 10_000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContentMode {
    RandomWords,
    RandomChars,
    AllRandom,
    SmartRandom,
    Poem,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PovMode {
    Off,
    FirstPerson,
    ThirdPerson,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct GenConfig {
    /// Bitmask of enabled `LanguageId` values. If 0, falls back to English.
    pub lang_mask: u32,
    pub mode: ContentMode,
    pub poem_style: PoemStyle,
    pub count: usize,
    pub random_count: bool,
    pub max_random_count: usize,
    pub include_numbers: bool,
    pub include_special: bool,
    pub no_spaces: bool,
    pub to_ascii: bool,
    pub dr_doom: bool,
    pub pov_mode: PovMode,
    pub pov_rate: u8,
    pub third_person_name: String,
    pub capitalize_sentence: bool,
    pub capitalize_words: bool,
    pub cap_rate: u8,
    pub include_emoji: bool,
    pub emoji_rate: u8,
    pub trailing_period: bool,
}

impl Default for GenConfig {
    fn default() -> Self {
        Self {
            lang_mask: LanguageId::DEFAULT_MASK,
            mode: ContentMode::RandomWords,
            poem_style: PoemStyle::LucBat,
            count: 15,
            random_count: false,
            max_random_count: 30,
            include_numbers: false,
            include_special: false,
            no_spaces: false,
            to_ascii: false,
            dr_doom: false,
            pov_mode: PovMode::Off,
            pov_rate: 25,
            third_person_name: String::new(),
            capitalize_sentence: true,
            capitalize_words: true,
            cap_rate: 15,
            include_emoji: false,
            emoji_rate: 15,
            trailing_period: false,
        }
    }
}

impl GenConfig {
    /// Randomizes all options for the "Random All" quick action while keeping selected languages.
    pub fn randomize(rng: &mut Rng) -> Self {
        Self::randomize_with_langs(rng, LanguageId::DEFAULT_MASK)
    }

    pub fn randomize_with_langs(rng: &mut Rng, current_mask: u32) -> Self {
        let lang_mask = if current_mask != 0 && rng.chance(1, 2) {
            current_mask
        } else {
            let pick_count = rng.range(1, 3);
            let mut mask = 0u32;
            for _ in 0..pick_count {
                let lang = *rng.choose(&LanguageId::ALL);
                mask |= lang.bit();
            }
            mask
        };
        let mode = match rng.next_usize(5) {
            0 => ContentMode::RandomWords,
            1 => ContentMode::RandomChars,
            2 => ContentMode::AllRandom,
            3 => ContentMode::SmartRandom,
            _ => ContentMode::Poem,
        };
        let poem_style = match rng.next_usize(3) {
            0 => PoemStyle::LucBat,
            1 => PoemStyle::SongThatLucBat,
            _ => PoemStyle::DuongLuat,
        };
        let count = rng.range(6, 32);
        let include_numbers = rng.chance(2, 3);
        let include_special = rng.chance(2, 3);
        let no_spaces = mode == ContentMode::RandomChars && rng.chance(1, 3);
        let to_ascii = rng.chance(1, 3);
        let dr_doom = rng.chance(1, 3);
        let pov_mode = match rng.next_usize(4) {
            0 => PovMode::FirstPerson,
            1 => PovMode::ThirdPerson,
            _ => PovMode::Off,
        };
        let pov_rate = rng.range(15, 45) as u8;
        let capitalize_sentence = rng.chance(2, 3);
        let capitalize_words = rng.chance(1, 2);
        let cap_rate = rng.range(10, 40) as u8;
        let include_emoji = rng.chance(1, 2);
        let emoji_rate = rng.range(10, 35) as u8;
        let trailing_period = mode != ContentMode::RandomChars && rng.chance(1, 2);

        Self {
            lang_mask,
            mode,
            poem_style,
            count,
            random_count: false,
            max_random_count: 30,
            include_numbers,
            include_special,
            no_spaces,
            to_ascii,
            dr_doom,
            pov_mode,
            pov_rate,
            third_person_name: if dr_doom {
                "DOOM".to_string()
            } else {
                String::new()
            },
            capitalize_sentence,
            capitalize_words,
            cap_rate,
            include_emoji,
            emoji_rate,
            trailing_period,
        }
    }

    pub fn enabled_languages(&self) -> Vec<LanguageId> {
        let mut out = Vec::new();
        for lang in LanguageId::ALL {
            if (self.lang_mask & lang.bit()) != 0 {
                out.push(lang);
            }
        }
        if out.is_empty() {
            out.push(LanguageId::English);
        }
        out
    }

    pub fn language_summary(&self) -> String {
        let langs = self.enabled_languages();
        if langs.len() == LanguageId::COUNT {
            return "All (18)".to_string();
        }
        if langs.len() <= 3 {
            langs
                .iter()
                .map(|l| l.display_name())
                .collect::<Vec<_>>()
                .join(", ")
        } else {
            format!(
                "{}, {} +{}",
                langs[0].display_name(),
                langs[1].display_name(),
                langs.len() - 2
            )
        }
    }
}

pub fn generate(config: &GenConfig, rng: &mut Rng) -> String {
    let count = if config.random_count {
        let max = config.max_random_count.clamp(MIN_COUNT, MAX_COUNT);
        rng.range(MIN_COUNT, max)
    } else {
        config.count.clamp(MIN_COUNT, MAX_COUNT)
    };

    if config.mode == ContentMode::Poem {
        let poem = generate_poem(
            config.poem_style,
            count,
            config.capitalize_sentence,
            config.to_ascii,
            config.trailing_period,
            rng,
        );
        if config.include_emoji && config.emoji_rate > 0 {
            let rate = config.emoji_rate.min(100) as usize;
            let lines: Vec<String> = poem
                .split("\r\n")
                .map(|line| {
                    if rng.chance(rate, 100) {
                        format!("{line} {}", *rng.choose(EMOJIS))
                    } else {
                        line.to_string()
                    }
                })
                .collect();
            return lines.join("\r\n");
        }
        return poem;
    }

    let langs = config.enabled_languages();
    let mut out = match config.mode {
        ContentMode::RandomWords => generate_words(config, &langs, count, rng),
        ContentMode::RandomChars => generate_chars(config, &langs, count, rng),
        ContentMode::AllRandom => generate_all_random(config, &langs, count, rng),
        ContentMode::SmartRandom => crate::smart::generate_smart(config, count, rng),
        ContentMode::Poem => unreachable!(),
    };

    if config.trailing_period && !config.no_spaces && !out.is_empty() {
        let ends_with_punct = out
            .chars()
            .last()
            .is_some_and(|c| matches!(c, '.' | '!' | '?'));
        if !ends_with_punct {
            let punct = *rng.choose(&[".", ".", "...", "?", "!"]);
            out.push_str(punct);
        }
    }

    out
}

fn pick_pair_word(pairs: &[(&str, &str)], to_ascii: bool, rng: &mut Rng) -> String {
    let &(native, rom) = rng.choose(pairs);
    if to_ascii {
        rom.to_string()
    } else {
        native.to_string()
    }
}

fn pick_lang_word(lang: LanguageId, to_ascii: bool, rng: &mut Rng) -> String {
    let roll = rng.next_usize(20);
    let raw = match lang {
        LanguageId::Vietnamese => {
            let w = *rng.choose(if roll < 3 {
                VI_SLANG_WORDS
            } else if roll < 7 {
                VI_COMPLEX_WORDS
            } else {
                VI_COMMON_WORDS
            });
            return if to_ascii {
                to_ascii_str(w)
            } else {
                w.to_string()
            };
        }
        LanguageId::English => *rng.choose(if roll < 3 {
            EN_SLANG_WORDS
        } else if roll < 7 {
            EN_COMPLEX_WORDS
        } else {
            EN_COMMON_WORDS
        }),
        LanguageId::British => *rng.choose(if roll < 3 {
            EN_BRITISH_SLANG
        } else if roll < 7 {
            EN_BRITISH_COMPLEX
        } else {
            EN_BRITISH_COMMON
        }),
        LanguageId::Japanese => return pick_pair_word(JA_WORDS, to_ascii, rng),
        LanguageId::Korean => return pick_pair_word(KO_WORDS, to_ascii, rng),
        LanguageId::Chinese => return pick_pair_word(ZH_WORDS, to_ascii, rng),
        LanguageId::Arabic => return pick_pair_word(AR_WORDS, to_ascii, rng),
        LanguageId::Hindi => return pick_pair_word(HI_WORDS, to_ascii, rng),
        LanguageId::Thai => return pick_pair_word(TH_WORDS, to_ascii, rng),
        LanguageId::French => *rng.choose(FR_WORDS),
        LanguageId::German => *rng.choose(DE_WORDS),
        LanguageId::Spanish => *rng.choose(ES_WORDS),
        LanguageId::Italian => *rng.choose(IT_WORDS),
        LanguageId::Portuguese => *rng.choose(PT_WORDS),
        LanguageId::Russian => *rng.choose(RU_WORDS),
        LanguageId::Greek => *rng.choose(EL_WORDS),
        LanguageId::Latin => *rng.choose(LA_WORDS),
        LanguageId::Polish => *rng.choose(PL_WORDS),
    };
    if to_ascii {
        to_ascii_str(raw)
    } else {
        raw.to_string()
    }
}

fn pick_pov_word(config: &GenConfig, lang: LanguageId, rng: &mut Rng) -> Option<String> {
    if config.pov_mode == PovMode::Off || config.pov_rate == 0 {
        return None;
    }
    if !rng.chance(config.pov_rate.min(100) as usize, 100) {
        return None;
    }
    let word = match config.pov_mode {
        PovMode::Off => return None,
        PovMode::FirstPerson => pick_pair_word(lang.first_person_pronouns(), config.to_ascii, rng),
        PovMode::ThirdPerson => {
            let trimmed = config.third_person_name.trim();
            if !trimmed.is_empty() {
                if rng.chance(1, 5) {
                    format!("{trimmed}'s")
                } else {
                    trimmed.to_string()
                }
            } else if config.dr_doom {
                "DOOM".to_string()
            } else {
                pick_pair_word(lang.third_person_fallbacks(), config.to_ascii, rng)
            }
        }
    };
    Some(if config.to_ascii {
        to_ascii_str(&word)
    } else {
        word
    })
}

fn pick_word(config: &GenConfig, langs: &[LanguageId], rng: &mut Rng) -> String {
    let lang = *rng.choose(langs);
    if let Some(pov) = pick_pov_word(config, lang, rng)
        && !pov.is_empty()
    {
        return pov;
    }
    // When Dr. Doom option is enabled, ~45% of words draw from the Dr. Doom library.
    if config.dr_doom && rng.chance(9, 20) {
        let w = *rng.choose(DR_DOOM_WORDS);
        return if config.to_ascii {
            to_ascii_str(w)
        } else {
            w.to_string()
        };
    }
    let w = pick_lang_word(lang, config.to_ascii, rng);
    if w.is_empty() {
        "a".to_string()
    } else {
        w
    }
}

fn pick_letter_str(config: &GenConfig, langs: &[LanguageId], rng: &mut Rng) -> String {
    let lang = *rng.choose(langs);
    let ch = match lang {
        LanguageId::Vietnamese => *rng.choose(VI_CHARS),
        LanguageId::Japanese => *rng.choose(JA_CHARS),
        LanguageId::Korean => *rng.choose(KO_CHARS),
        LanguageId::Russian => *rng.choose(RU_CHARS),
        LanguageId::Greek => *rng.choose(EL_CHARS),
        LanguageId::French => *rng.choose(FR_CHARS),
        LanguageId::German => *rng.choose(DE_CHARS),
        LanguageId::Spanish => *rng.choose(ES_CHARS),
        LanguageId::Polish => *rng.choose(PL_CHARS),
        _ => *rng.choose(EN_CHARS),
    };
    let mut s = String::new();
    if config.to_ascii {
        char_to_ascii(ch, &mut s);
        if s.is_empty() {
            s.push(*rng.choose(EN_CHARS));
        }
    } else {
        s.push(ch);
    }
    if !config.capitalize_sentence
        && !config.capitalize_words
        && config.mode != ContentMode::RandomChars
    {
        s.to_lowercase()
    } else {
        s
    }
}

fn random_number_string(rng: &mut Rng) -> String {
    let len = rng.range(1, 4);
    let mut s = String::with_capacity(len);
    for i in 0..len {
        let d = if i == 0 && len > 1 {
            DIGITS[rng.range(1, 9)]
        } else {
            *rng.choose(DIGITS)
        };
        s.push(d);
    }
    s
}

fn apply_special_to_token(
    token: &mut String,
    config: &GenConfig,
    langs: &[LanguageId],
    rng: &mut Rng,
) {
    match rng.next_usize(6) {
        0 => token.push(','),
        1 => token.push('.'),
        2 => token.push_str("..."),
        3 => token.insert(0, '#'),
        4 => token.insert(0, '@'),
        _ => {
            token.push('-');
            token.push_str(&pick_word(config, langs, rng));
        }
    }
}

fn capitalize_first(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(word.len());
            for c in first.to_uppercase() {
                out.push(c);
            }
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

fn generate_words(config: &GenConfig, langs: &[LanguageId], count: usize, rng: &mut Rng) -> String {
    let mut tokens = Vec::with_capacity(count);
    let num_idx = if config.include_numbers {
        Some(rng.next_usize(count))
    } else {
        None
    };
    let sym_idx = if config.include_special {
        let mut idx = rng.next_usize(count);
        if count > 1 && Some(idx) == num_idx {
            idx = (idx + 1) % count;
        }
        Some(idx)
    } else {
        None
    };

    let mut sentence_start = true;
    for i in 0..count {
        let mut token = if Some(i) == num_idx && count > 1 {
            random_number_string(rng)
        } else if config.include_numbers && rng.chance(1, 12) {
            if rng.chance(1, 2) {
                random_number_string(rng)
            } else {
                format!("{}{}", pick_word(config, langs, rng), *rng.choose(DIGITS))
            }
        } else {
            let base = pick_word(config, langs, rng);
            let word_cap =
                config.capitalize_words && rng.chance(config.cap_rate.min(100) as usize, 100);
            let sent_cap = config.capitalize_sentence && sentence_start;
            if sent_cap || word_cap {
                capitalize_first(&base)
            } else {
                base
            }
        };

        if Some(i) == num_idx && count == 1 && !token.chars().any(|c| c.is_ascii_digit()) {
            token.push(*rng.choose(DIGITS));
        }

        if Some(i) == sym_idx || (config.include_special && rng.chance(1, 4)) {
            apply_special_to_token(&mut token, config, langs, rng);
        }

        sentence_start = token.ends_with('.') && !token.ends_with("..");
        if config.include_emoji && rng.chance(config.emoji_rate.min(100) as usize, 100) {
            if !config.no_spaces {
                token.push(' ');
            }
            token.push(*rng.choose(EMOJIS));
        }
        tokens.push(token);
    }

    join_tokens(&tokens, config.no_spaces)
}

fn pick_char_from_pool(config: &GenConfig, langs: &[LanguageId], rng: &mut Rng) -> String {
    let roll = rng.next_usize(20);
    if config.include_numbers && roll < 2 {
        rng.choose(DIGITS).to_string()
    } else if config.include_special && (2..6).contains(&roll) {
        rng.choose(SPECIAL_CHARS).to_string()
    } else {
        pick_letter_str(config, langs, rng)
    }
}

fn generate_chars(config: &GenConfig, langs: &[LanguageId], count: usize, rng: &mut Rng) -> String {
    if config.no_spaces {
        let mut chars: Vec<char> = Vec::with_capacity(count);
        let erate = config.emoji_rate.min(100) as usize;
        while chars.len() < count {
            if config.include_emoji && rng.chance(erate, 100) {
                chars.push(*rng.choose(EMOJIS));
            } else {
                let s = pick_char_from_pool(config, langs, rng);
                for c in s.chars() {
                    if chars.len() < count {
                        chars.push(c);
                    }
                }
            }
        }
        ensure_char_constraints(&mut chars, config, rng);
        return chars.into_iter().collect();
    }

    let mut tokens = Vec::with_capacity(count);
    let erate = config.emoji_rate.min(100) as usize;
    for _ in 0..count {
        let chunk_len = rng.range(2, 7);
        let mut chunk = String::with_capacity(chunk_len);
        for _ in 0..chunk_len {
            chunk.push_str(&pick_char_from_pool(config, langs, rng));
        }
        if config.include_emoji && rng.chance(erate, 100) {
            chunk.push(' ');
            chunk.push(*rng.choose(EMOJIS));
        }
        tokens.push(chunk);
    }

    if config.include_numbers
        && !tokens.iter().any(|t| t.chars().any(|c| c.is_ascii_digit()))
    {
        let idx = rng.next_usize(tokens.len());
        tokens[idx].push(*rng.choose(DIGITS));
    }
    if config.include_special
        && !tokens
            .iter()
            .any(|t| t.chars().any(|c| SPECIAL_CHARS.contains(&c)))
    {
        let idx = rng.next_usize(tokens.len());
        tokens[idx].push(*rng.choose(SPECIAL_CHARS));
    }

    tokens.join(" ")
}

fn ensure_char_constraints(chars: &mut [char], config: &GenConfig, rng: &mut Rng) {
    if chars.is_empty() {
        return;
    }
    let mut num_pos = None;
    if config.include_numbers && !chars.iter().any(|c| c.is_ascii_digit()) {
        let idx = rng.next_usize(chars.len());
        chars[idx] = *rng.choose(DIGITS);
        num_pos = Some(idx);
    }
    if config.include_special && !chars.iter().any(|c| SPECIAL_CHARS.contains(&c)) {
        let mut idx = rng.next_usize(chars.len());
        if chars.len() > 1 && Some(idx) == num_pos {
            idx = (idx + 1) % chars.len();
        }
        chars[idx] = *rng.choose(SPECIAL_CHARS);
    }
}

fn generate_all_random(
    config: &GenConfig,
    langs: &[LanguageId],
    count: usize,
    rng: &mut Rng,
) -> String {
    let mut tokens = Vec::with_capacity(count);
    let mut sentence_start = true;
    for i in 0..count {
        let mut token = match rng.next_usize(6) {
            0..=3 => {
                let w = pick_word(config, langs, rng);
                let word_cap =
                    config.capitalize_words && rng.chance(config.cap_rate.min(100) as usize, 100);
                let sent_cap = config.capitalize_sentence && sentence_start;
                if sent_cap || word_cap {
                    capitalize_first(&w)
                } else {
                    w
                }
            }
            4 => {
                let len = rng.range(2, 6);
                let mut s = String::with_capacity(len);
                for _ in 0..len {
                    s.push_str(&pick_letter_str(config, langs, rng));
                }
                s
            }
            _ => {
                if config.include_numbers && rng.chance(1, 2) {
                    random_number_string(rng)
                } else {
                    pick_word(config, langs, rng)
                }
            }
        };

        if config.include_numbers && rng.chance(1, 10) && !token.chars().any(|c| c.is_ascii_digit())
        {
            token.push(*rng.choose(DIGITS));
        }
        if config.include_special && rng.chance(1, 3) {
            apply_special_to_token(&mut token, config, langs, rng);
        }
        if i == 0 && count > 1 && token.is_empty() {
            token.push_str(&pick_word(config, langs, rng));
        }
        sentence_start = token.ends_with('.') && !token.ends_with("..");
        if config.include_emoji && rng.chance(config.emoji_rate.min(100) as usize, 100) {
            if !config.no_spaces {
                token.push(' ');
            }
            token.push(*rng.choose(EMOJIS));
        }
        tokens.push(token);
    }

    if config.include_numbers
        && !tokens.iter().any(|t| t.chars().any(|c| c.is_ascii_digit()))
    {
        let idx = rng.next_usize(tokens.len());
        tokens[idx].push(*rng.choose(DIGITS));
    }
    if config.include_special
        && !tokens
            .iter()
            .any(|t| t.chars().any(|c| SPECIAL_CHARS.contains(&c)))
    {
        let idx = rng.next_usize(tokens.len());
        apply_special_to_token(&mut tokens[idx], config, langs, rng);
    }

    join_tokens(&tokens, config.no_spaces)
}

fn join_tokens(tokens: &[String], no_spaces: bool) -> String {
    if no_spaces {
        tokens.concat()
    } else {
        tokens.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_count_matches_for_all_languages() {
        let mut rng = Rng::from_seed(42);
        for lang in LanguageId::ALL {
            let cfg = GenConfig {
                lang_mask: lang.bit(),
                mode: ContentMode::RandomWords,
                count: 20,
                ..Default::default()
            };
            let out = generate(&cfg, &mut rng);
            let words: Vec<&str> = out.split_whitespace().collect();
            assert_eq!(words.len(), 20, "failed for {:?}", lang);
        }
    }

    #[test]
    fn to_ascii_converts_all_languages_to_pure_ascii() {
        let mut rng = Rng::from_seed(111);
        let cfg = GenConfig {
            lang_mask: LanguageId::all_mask(),
            mode: ContentMode::RandomWords,
            count: 150,
            to_ascii: true,
            ..Default::default()
        };
        let out = generate(&cfg, &mut rng);
        assert!(out.is_ascii(), "expected pure ASCII, got: {out}");
    }

    #[test]
    fn dr_doom_and_third_person_name_inject() {
        let mut rng = Rng::from_seed(77);
        let cfg = GenConfig {
            lang_mask: LanguageId::English.bit(),
            mode: ContentMode::RandomWords,
            count: 30,
            dr_doom: true,
            pov_mode: PovMode::ThirdPerson,
            pov_rate: 100,
            third_person_name: "DOOM".to_string(),
            ..Default::default()
        };
        let out = generate(&cfg, &mut rng);
        assert!(out.contains("DOOM"));
    }

    #[test]
    fn first_person_rate_100_injects_pronouns() {
        let mut rng = Rng::from_seed(88);
        let cfg = GenConfig {
            lang_mask: LanguageId::English.bit(),
            mode: ContentMode::RandomWords,
            count: 10,
            pov_mode: PovMode::FirstPerson,
            pov_rate: 100,
            capitalize_sentence: false,
            capitalize_words: false,
            ..Default::default()
        };
        let out = generate(&cfg, &mut rng);
        let allowed = ["I", "i", "me", "my", "mine", "myself"];
        for w in out.split_whitespace() {
            assert!(allowed.contains(&w), "unexpected word: {w}");
        }
    }

    #[test]
    fn random_chars_no_spaces_exact_length() {
        let mut rng = Rng::from_seed(777);
        let cfg = GenConfig {
            lang_mask: LanguageId::Japanese.bit() | LanguageId::Korean.bit(),
            mode: ContentMode::RandomChars,
            count: 32,
            include_numbers: true,
            include_special: true,
            no_spaces: true,
            to_ascii: true,
            ..Default::default()
        };
        let out = generate(&cfg, &mut rng);
        assert!(out.is_ascii());
        assert!(!out.contains(' '));
        assert_eq!(out.chars().count(), 32);
    }
}
