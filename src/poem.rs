use crate::data::{VI_COMMON_WORDS, VI_COMPLEX_WORDS, strip_vi_char};
use crate::rng::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PoemStyle {
    LucBat,
    SongThatLucBat,
    DuongLuat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Bang,
    Trac,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubTone {
    Ngang,
    Huyen,
    Sac,
    Hoi,
    Nga,
    Nang,
}

impl SubTone {
    pub fn tone(self) -> Tone {
        match self {
            SubTone::Ngang | SubTone::Huyen => Tone::Bang,
            SubTone::Sac | SubTone::Hoi | SubTone::Nga | SubTone::Nang => Tone::Trac,
        }
    }

    pub fn opposite_bang(self) -> SubTone {
        match self {
            SubTone::Ngang => SubTone::Huyen,
            _ => SubTone::Ngang,
        }
    }
}

#[derive(Clone, Debug)]
struct ViSyllable {
    word: &'static str,
    tone: Tone,
    sub_tone: SubTone,
    rime: String,
    is_complex: bool,
}

const EXCLUDED_WORDS: &[&str] = &[
    "web", "buýt", "tệp", "nhựa", "chuột", "phím", "thoại", "khoản", "phiếu", "băm", "nén", "cài",
    "tắt", "bật", "lỗi", "mạng", "trang", "nút", "bấm", "cuộn", "xưởng", "siêu", "ga", "ô", "xì",
    "ỉ", "ĩ", "ủ", "ẻ", "ả", "ọ", "ệ",
];

const POETIC_WORDS: &[&str] = &[
    "trăng", "gió", "mây", "ngàn", "sương", "khói", "chiều", "thu", "đông", "xuân", "hạ", "sầu",
    "mơ", "nhớ", "thương", "đò", "sông", "bến", "non", "bóng", "tà", "hồng", "đào", "mai", "lan",
    "trúc", "cúc", "tùng", "thuyền", "duyên", "tình", "mộng", "hồn", "hoa", "cỏ", "lá", "cành",
    "chim", "trời", "biển", "sóng", "cồn", "cát", "bụi", "đường", "xa", "quê", "hương", "khuya",
    "vắng", "lặng", "buồn", "vui", "cười", "say", "chén", "quỳnh", "đàn", "sáo", "cung", "tiếng",
    "lòng", "đời", "chàng", "nàng", "khách", "bước", "dặm", "trường", "giang", "sơn", "thủy",
    "nguyệt", "phong", "vân", "tuyết", "lệ", "châu", "ngọc", "vàng", "son", "phai", "tàn", "rơi",
    "bay", "trôi", "về", "qua", "sang", "ngang", "mang", "nhạn", "én", "quyên", "liễu", "thông",
    "bèo", "sen", "khê", "đồi", "nương", "xưa", "nay", "sau", "đầu", "cầu", "lâu", "sâu", "đâu",
    "màu", "nhau", "cau", "lau", "đau", "thâu", "ngâu", "hiên", "miền", "tiên", "hiền", "biên",
    "niềm", "thềm", "đêm", "mềm", "êm", "trông", "đồng", "lồng", "bồng", "nồng", "không", "mông",
    "ngóng", "rộng", "lộng", "thấy", "mấy", "đấy", "ấy", "lấy", "cấy", "nỗi", "lối", "tối",
    "cội", "đợi", "vợi", "hỡi", "bởi", "gửi", "hoàng", "quân", "yêu", "yên", "tuy", "thuê",
    "giếng", "biết", "người", "nước", "trước", "bến", "làn", "ngàn", "hàn", "đàn", "tàn", "màn",
    "vang", "sáng", "lắng", "trắng", "nắng", "vắng", "nặng", "đắng", "tĩnh", "lĩnh", "đỉnh",
    "cảnh", "lạnh", "mảnh", "xanh", "cành", "lanh", "thanh", "quanh", "chờ", "bờ", "tơ", "thơ",
];

fn char_subtone(c: char) -> Option<SubTone> {
    match c {
        'à' | 'ằ' | 'ầ' | 'è' | 'ề' | 'ì' | 'ò' | 'ồ' | 'ờ' | 'ù' | 'ừ' | 'ỳ' => {
            Some(SubTone::Huyen)
        }
        'á' | 'ắ' | 'ấ' | 'é' | 'ế' | 'í' | 'ó' | 'ố' | 'ớ' | 'ú' | 'ứ' | 'ý' => {
            Some(SubTone::Sac)
        }
        'ả' | 'ẳ' | 'ẩ' | 'ẻ' | 'ể' | 'ỉ' | 'ỏ' | 'ổ' | 'ở' | 'ủ' | 'ử' | 'ỷ' => {
            Some(SubTone::Hoi)
        }
        'ã' | 'ẵ' | 'ẫ' | 'ẽ' | 'ễ' | 'ĩ' | 'õ' | 'ỗ' | 'ỡ' | 'ũ' | 'ữ' | 'ỹ' => {
            Some(SubTone::Nga)
        }
        'ạ' | 'ặ' | 'ậ' | 'ẹ' | 'ệ' | 'ị' | 'ọ' | 'ộ' | 'ợ' | 'ụ' | 'ự' | 'ỵ' => {
            Some(SubTone::Nang)
        }
        _ => None,
    }
}

/// Strips only the 5 tone marks (`á à ả ã ạ`) while preserving vowel quality (`ă â ê ô ơ ư`).
fn strip_tone_only(c: char) -> char {
    match c {
        'á' | 'à' | 'ả' | 'ã' | 'ạ' => 'a',
        'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' => 'ă',
        'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' => 'â',
        'é' | 'è' | 'ẻ' | 'ẽ' | 'ẹ' => 'e',
        'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => 'ê',
        'í' | 'ì' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'ó' | 'ò' | 'ỏ' | 'õ' | 'ọ' => 'o',
        'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' => 'ô',
        'ớ' | 'ờ' | 'ở' | 'ỡ' | 'ợ' => 'ơ',
        'ú' | 'ù' | 'ủ' | 'ũ' | 'ụ' => 'u',
        'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => 'ư',
        'ý' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        other => other,
    }
}

fn is_vi_vowel(c: char) -> bool {
    matches!(
        strip_tone_only(c),
        'a' | 'ă' | 'â' | 'e' | 'ê' | 'i' | 'o' | 'ô' | 'ơ' | 'u' | 'ư' | 'y'
    )
}

fn extract_subtone_and_rime(word: &str) -> Option<(SubTone, String)> {
    if word.contains('-') {
        return None;
    }
    let lower = word.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    if chars.is_empty() || chars.iter().any(|c| matches!(c, 'f' | 'j' | 'w' | 'z')) {
        return None;
    }

    let mut sub_tone = SubTone::Ngang;
    for &c in &chars {
        if let Some(st) = char_subtone(c) {
            sub_tone = st;
            break;
        }
    }

    // Determine initial consonant length so we extract the true rime (vần).
    let start_idx = if chars.len() >= 4 && chars[0] == 'n' && chars[1] == 'g' && chars[2] == 'h' {
        3
    } else if chars.len() >= 3 && chars[0] == 'q' && chars[1] == 'u' {
        // Keep `u` as medial (e.g. `qua` -> `oa`, `quân` -> `uân`, `quy` -> `uy`).
        1
    } else if chars.len() >= 3 && chars[0] == 'g' && chars[1] == 'i' && is_vi_vowel(chars[2]) {
        if strip_tone_only(chars[2]) == 'ê' && chars.len() >= 4 {
            1
        } else {
            2
        }
    } else if chars.len() >= 2 && chars[0] == 'g' && chars[1] == 'i' {
        1
    } else if chars.len() >= 2
        && matches!(
            (chars[0], chars[1]),
            ('c', 'h')
                | ('g', 'h')
                | ('k', 'h')
                | ('n', 'g')
                | ('n', 'h')
                | ('p', 'h')
                | ('t', 'h')
                | ('t', 'r')
        )
    {
        2
    } else if !is_vi_vowel(chars[0]) {
        1
    } else {
        0
    };

    if start_idx >= chars.len() {
        return None;
    }

    let mut rime: String = chars[start_idx..].iter().map(|&c| strip_tone_only(c)).collect();
    if chars.len() >= 3 && chars[0] == 'q' && chars[1] == 'u' {
        if let Some(rest) = rime.strip_prefix("ua") {
            rime = format!("oa{rest}");
        } else if let Some(rest) = rime.strip_prefix("uă") {
            rime = format!("oă{rest}");
        }
    }
    if rime == "y" {
        rime = "i".to_string();
    } else if let Some(rest) = rime.strip_prefix("yê") {
        rime = format!("iê{rest}");
    }

    Some((sub_tone, rime))
}

fn analyze_syllable(word: &'static str, is_complex: bool) -> Option<ViSyllable> {
    if EXCLUDED_WORDS.contains(&word) {
        return None;
    }
    let (sub_tone, rime) = extract_subtone_and_rime(word)?;
    Some(ViSyllable {
        word,
        tone: sub_tone.tone(),
        sub_tone,
        rime,
        is_complex,
    })
}

fn push_unique(out: &mut Vec<ViSyllable>, word: &'static str, is_complex: bool) {
    if out.iter().any(|s| s.word == word) {
        return;
    }
    if let Some(s) = analyze_syllable(word, is_complex) {
        out.push(s);
    }
}

fn build_vocab() -> Vec<ViSyllable> {
    let mut out =
        Vec::with_capacity(POETIC_WORDS.len() + VI_COMMON_WORDS.len() + VI_COMPLEX_WORDS.len());
    for &w in POETIC_WORDS {
        push_unique(&mut out, w, false);
    }
    for &w in VI_COMMON_WORDS {
        push_unique(&mut out, w, false);
    }
    for &w in VI_COMPLEX_WORDS {
        push_unique(&mut out, w, true);
    }
    out
}

fn pick_tone(
    vocab: &[ViSyllable],
    tone: Tone,
    used_words: &[&str],
    rng: &mut Rng,
) -> &'static str {
    let want_complex = rng.chance(3, 25); // ~12% complex, ~88% poetic/common
    let mut matches: Vec<&'static str> = vocab
        .iter()
        .filter(|s| s.tone == tone && s.is_complex == want_complex && !used_words.contains(&s.word))
        .map(|s| s.word)
        .collect();
    if matches.is_empty() {
        matches = vocab
            .iter()
            .filter(|s| s.tone == tone && !used_words.contains(&s.word))
            .map(|s| s.word)
            .collect();
    }
    if matches.is_empty() {
        matches = vocab
            .iter()
            .filter(|s| s.tone == tone)
            .map(|s| s.word)
            .collect();
    }
    *rng.choose(&matches)
}

fn pick_any(vocab: &[ViSyllable], used_words: &[&str], rng: &mut Rng) -> &'static str {
    let want_complex = rng.chance(3, 25);
    let mut matches: Vec<&'static str> = vocab
        .iter()
        .filter(|s| s.is_complex == want_complex && !used_words.contains(&s.word))
        .map(|s| s.word)
        .collect();
    if matches.is_empty() {
        matches = vocab
            .iter()
            .filter(|s| !used_words.contains(&s.word))
            .map(|s| s.word)
            .collect();
    }
    if matches.is_empty() {
        matches = vocab.iter().map(|s| s.word).collect();
    }
    *rng.choose(&matches)
}

/// Collects Bằng rimes with enough Ngang, Huyền, and total distinct words for strict Lục bát / Đường luật.
fn collect_rich_bang_rimes(
    vocab: &[ViSyllable],
    min_ngang: usize,
    min_huyen: usize,
    min_total: usize,
) -> Vec<String> {
    let mut buckets: Vec<(String, Vec<(&'static str, SubTone)>)> = Vec::new();
    for s in vocab.iter().filter(|s| s.tone == Tone::Bang) {
        if let Some((_, list)) = buckets.iter_mut().find(|(r, _)| r == &s.rime) {
            if !list.iter().any(|&(w, _)| w == s.word) {
                list.push((s.word, s.sub_tone));
            }
        } else {
            buckets.push((s.rime.clone(), vec![(s.word, s.sub_tone)]));
        }
    }
    buckets
        .into_iter()
        .filter(|(_, list)| {
            let n_ngang = list
                .iter()
                .filter(|&&(_, st)| st == SubTone::Ngang)
                .count();
            let n_huyen = list
                .iter()
                .filter(|&&(_, st)| st == SubTone::Huyen)
                .count();
            list.len() >= min_total && n_ngang >= min_ngang && n_huyen >= min_huyen
        })
        .map(|(r, _)| r)
        .collect()
}

fn collect_trac_rimes(vocab: &[ViSyllable], min_words: usize) -> Vec<String> {
    let mut buckets: Vec<(String, Vec<&'static str>)> = Vec::new();
    for s in vocab.iter().filter(|s| s.tone == Tone::Trac) {
        if let Some((_, words)) = buckets.iter_mut().find(|(r, _)| r == &s.rime) {
            if !words.contains(&s.word) {
                words.push(s.word);
            }
        } else {
            buckets.push((s.rime.clone(), vec![s.word]));
        }
    }
    buckets
        .into_iter()
        .filter(|(_, words)| words.len() >= min_words)
        .map(|(r, _)| r)
        .collect()
}

#[derive(Clone, Copy)]
struct RhymeTarget<'a> {
    pos: usize,
    rime: Option<&'a str>,
    avoid_rime: Option<&'a str>,
    tone: Tone,
    prefer_subtone: Option<SubTone>,
    strict_subtone: Option<SubTone>,
}

fn pick_rhyme_syllable<'a>(
    vocab: &'a [ViSyllable],
    target: &RhymeTarget<'_>,
    used_words: &[&str],
    rng: &mut Rng,
) -> &'a ViSyllable {
    let base_filter = |s: &&ViSyllable, check_used: bool, check_prefer: bool| -> bool {
        if s.tone != target.tone {
            return false;
        }
        if let Some(r) = target.rime
            && s.rime != r
        {
            return false;
        }
        if let Some(ar) = target.avoid_rime
            && s.rime == ar
        {
            return false;
        }
        if let Some(st) = target.strict_subtone
            && s.sub_tone != st
        {
            return false;
        }
        if check_prefer
            && let Some(pst) = target.prefer_subtone
            && s.sub_tone != pst
        {
            return false;
        }
        if check_used && used_words.contains(&s.word) {
            return false;
        }
        true
    };

    let mut cands: Vec<&ViSyllable> = vocab.iter().filter(|s| base_filter(s, true, true)).collect();
    if cands.is_empty() {
        cands = vocab.iter().filter(|s| base_filter(s, true, false)).collect();
    }
    if cands.is_empty() {
        cands = vocab.iter().filter(|s| base_filter(s, false, true)).collect();
    }
    if cands.is_empty() {
        cands = vocab
            .iter()
            .filter(|s| base_filter(s, false, false))
            .collect();
    }
    *rng.choose(&cands)
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => {
            let mut out = String::with_capacity(s.len());
            for c in first.to_uppercase() {
                out.push(c);
            }
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

fn build_line(
    vocab: &[ViSyllable],
    pattern: &[Option<Tone>],
    rhymes: &[RhymeTarget<'_>],
    used_words: &mut Vec<&'static str>,
    capitalize_start: bool,
    no_diacritics: bool,
    rng: &mut Rng,
) -> (String, Vec<(usize, SubTone, String)>) {
    let mut words = Vec::with_capacity(pattern.len());
    let mut picked_meta = Vec::new();

    for (idx, &tone_opt) in pattern.iter().enumerate() {
        let w = if let Some(target) = rhymes.iter().find(|t| t.pos == idx) {
            let syl = pick_rhyme_syllable(vocab, target, used_words, rng);
            picked_meta.push((idx, syl.sub_tone, syl.rime.clone()));
            syl.word
        } else if let Some(t) = tone_opt {
            pick_tone(vocab, t, used_words, rng)
        } else {
            pick_any(vocab, used_words, rng)
        };

        used_words.push(w);
        let mut word_str = if no_diacritics {
            w.chars().map(strip_vi_char).collect()
        } else {
            w.to_string()
        };
        if idx == 0 && capitalize_start {
            word_str = capitalize_first(&word_str);
        }
        words.push(word_str);
    }

    (words.join(" "), picked_meta)
}

fn choose_distinct_rime(rimes: &[String], avoid: Option<&str>, rng: &mut Rng) -> String {
    let filtered: Vec<&String> = rimes
        .iter()
        .filter(|r| avoid.is_none_or(|a| r.as_str() != a))
        .collect();
    if filtered.is_empty() {
        rng.choose(rimes).clone()
    } else {
        (*rng.choose(&filtered)).clone()
    }
}

/// Generates strictly 4 lines of Vietnamese poetry in Lục bát, Song thất lục bát, or Đường luật.
pub fn generate_poem(
    style: PoemStyle,
    _requested_lines: usize,
    capitalize_sentence: bool,
    no_diacritics: bool,
    trailing_period: bool,
    rng: &mut Rng,
) -> String {
    let vocab = build_vocab();
    let rich_bang = collect_rich_bang_rimes(&vocab, 2, 2, 4);
    let trac_rimes = collect_trac_rimes(&vocab, 2);
    let mut used_words: Vec<&'static str> = Vec::with_capacity(32);

    let mut lines = match style {
        PoemStyle::LucBat => {
            let rime1 = rng.choose(&rich_bang).clone();
            let rime2 = choose_distinct_rime(&rich_bang, Some(&rime1), rng);

            let p6 = |r: &mut Rng| -> [Option<Tone>; 6] {
                [
                    None,
                    Some(Tone::Bang),
                    None,
                    Some(Tone::Trac),
                    Some(if r.chance(3, 4) {
                        Tone::Trac
                    } else {
                        Tone::Bang
                    }),
                    Some(Tone::Bang),
                ]
            };
            let p8 = |r: &mut Rng| -> [Option<Tone>; 8] {
                [
                    None,
                    Some(Tone::Bang),
                    None,
                    Some(Tone::Trac),
                    Some(if r.chance(3, 4) {
                        Tone::Trac
                    } else {
                        Tone::Bang
                    }),
                    Some(Tone::Bang),
                    Some(Tone::Trac),
                    Some(Tone::Bang),
                ]
            };

            // Line 1 (6): pos 5 = Bang(rime1)
            let pat1 = p6(rng);
            let (l1, m1) = build_line(
                &vocab,
                &pat1,
                &[RhymeTarget {
                    pos: 5,
                    rime: Some(&rime1),
                    avoid_rime: None,
                    tone: Tone::Bang,
                    prefer_subtone: None,
                    strict_subtone: None,
                }],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub1_6 = m1[0].1;

            // Line 2 (8): pos 5 = Bang(rime1), pos 7 = Bang(rime2, strict opposite Ngang/Huyền)
            let pat2 = p8(rng);
            let (l2, m2) = build_line(
                &vocab,
                &pat2,
                &[
                    RhymeTarget {
                        pos: 5,
                        rime: Some(&rime1),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: Some(sub1_6.opposite_bang()),
                        strict_subtone: None,
                    },
                    RhymeTarget {
                        pos: 7,
                        rime: Some(&rime2),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub1_6),
                    },
                ],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub2_6 = m2.iter().find(|x| x.0 == 5).unwrap().1;
            let mut sub2_8 = m2.iter().find(|x| x.0 == 7).unwrap().1;
            // Ensure l2[5] vs l2[7] strictly oppose Ngang/Huyền if prefer_subtone on l2[5] fell back.
            let mut l2_final = l2;
            if sub2_8 == sub2_6 {
                // Re-pick pos 7 word via strict opposite of sub2_6
                let mut words2: Vec<String> =
                    l2_final.split_whitespace().map(String::from).collect();
                used_words.pop();
                let alt = pick_rhyme_syllable(
                    &vocab,
                    &RhymeTarget {
                        pos: 7,
                        rime: Some(&rime2),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub2_6.opposite_bang()),
                    },
                    &used_words,
                    rng,
                );
                used_words.push(alt.word);
                sub2_8 = alt.sub_tone;
                words2[7] = if no_diacritics {
                    alt.word.chars().map(strip_vi_char).collect()
                } else {
                    alt.word.to_string()
                };
                l2_final = words2.join(" ");
            }

            // Line 3 (6): pos 5 = Bang(rime2)
            let pat3 = p6(rng);
            let (l3, m3) = build_line(
                &vocab,
                &pat3,
                &[RhymeTarget {
                    pos: 5,
                    rime: Some(&rime2),
                    avoid_rime: None,
                    tone: Tone::Bang,
                    prefer_subtone: Some(sub2_8.opposite_bang()),
                    strict_subtone: None,
                }],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub3_6 = m3[0].1;

            // Line 4 (8): pos 5 = Bang(rime2), pos 7 = Bang(avoid rime2, opposite Ngang/Huyền)
            let pat4 = p8(rng);
            let (mut l4, m4) = build_line(
                &vocab,
                &pat4,
                &[
                    RhymeTarget {
                        pos: 5,
                        rime: Some(&rime2),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: Some(sub3_6.opposite_bang()),
                        strict_subtone: None,
                    },
                    RhymeTarget {
                        pos: 7,
                        rime: None,
                        avoid_rime: Some(&rime2),
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub3_6),
                    },
                ],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub4_6 = m4.iter().find(|x| x.0 == 5).unwrap().1;
            let sub4_8 = m4.iter().find(|x| x.0 == 7).unwrap().1;
            if sub4_8 == sub4_6 {
                let mut words4: Vec<String> = l4.split_whitespace().map(String::from).collect();
                used_words.pop();
                let alt = pick_rhyme_syllable(
                    &vocab,
                    &RhymeTarget {
                        pos: 7,
                        rime: None,
                        avoid_rime: Some(&rime2),
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub4_6.opposite_bang()),
                    },
                    &used_words,
                    rng,
                );
                used_words.push(alt.word);
                words4[7] = if no_diacritics {
                    alt.word.chars().map(strip_vi_char).collect()
                } else {
                    alt.word.to_string()
                };
                l4 = words4.join(" ");
            }

            vec![l1, l2_final, l3, l4]
        }
        PoemStyle::SongThatLucBat => {
            let t_rime = rng.choose(&trac_rimes).clone();
            let b_rime = choose_distinct_rime(&rich_bang, Some(&t_rime), rng);

            // Thất 1 (nhịp 3/4): T B T | T B T T(t_rime)
            let p7_a = [
                None,
                Some(Tone::Bang),
                Some(Tone::Trac),
                None,
                Some(Tone::Bang),
                Some(Tone::Trac),
                Some(Tone::Trac),
            ];
            let (l1, _) = build_line(
                &vocab,
                &p7_a,
                &[RhymeTarget {
                    pos: 6,
                    rime: Some(&t_rime),
                    avoid_rime: None,
                    tone: Tone::Trac,
                    prefer_subtone: None,
                    strict_subtone: None,
                }],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );

            // Thất 2 (nhịp 3/4): T T B | B T(t_rime) B B(b_rime)
            let p7_b = [
                None,
                Some(Tone::Trac),
                Some(Tone::Bang),
                None,
                Some(Tone::Trac),
                Some(Tone::Bang),
                Some(Tone::Bang),
            ];
            let (l2, m2) = build_line(
                &vocab,
                &p7_b,
                &[
                    RhymeTarget {
                        pos: 4,
                        rime: Some(&t_rime),
                        avoid_rime: None,
                        tone: Tone::Trac,
                        prefer_subtone: None,
                        strict_subtone: None,
                    },
                    RhymeTarget {
                        pos: 6,
                        rime: Some(&b_rime),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: None,
                    },
                ],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub2_7 = m2.iter().find(|x| x.0 == 6).unwrap().1;

            // Lục (6): x B x T x B(b_rime)
            let p6 = [
                None,
                Some(Tone::Bang),
                None,
                Some(Tone::Trac),
                Some(if rng.chance(3, 4) {
                    Tone::Trac
                } else {
                    Tone::Bang
                }),
                Some(Tone::Bang),
            ];
            let (l3, _) = build_line(
                &vocab,
                &p6,
                &[RhymeTarget {
                    pos: 5,
                    rime: Some(&b_rime),
                    avoid_rime: None,
                    tone: Tone::Bang,
                    prefer_subtone: Some(sub2_7.opposite_bang()),
                    strict_subtone: None,
                }],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );

            // Bát (8): x B x T x B(b_rime) T B(opposite Ngang/Huyền)
            let p8 = [
                None,
                Some(Tone::Bang),
                None,
                Some(Tone::Trac),
                Some(if rng.chance(3, 4) {
                    Tone::Trac
                } else {
                    Tone::Bang
                }),
                Some(Tone::Bang),
                Some(Tone::Trac),
                Some(Tone::Bang),
            ];
            let (mut l4, m4) = build_line(
                &vocab,
                &p8,
                &[
                    RhymeTarget {
                        pos: 5,
                        rime: Some(&b_rime),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: Some(sub2_7),
                        strict_subtone: None,
                    },
                    RhymeTarget {
                        pos: 7,
                        rime: None,
                        avoid_rime: Some(&b_rime),
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub2_7.opposite_bang()),
                    },
                ],
                &mut used_words,
                capitalize_sentence,
                no_diacritics,
                rng,
            );
            let sub4_6 = m4.iter().find(|x| x.0 == 5).unwrap().1;
            let sub4_8 = m4.iter().find(|x| x.0 == 7).unwrap().1;
            if sub4_8 == sub4_6 {
                let mut words4: Vec<String> = l4.split_whitespace().map(String::from).collect();
                used_words.pop();
                let alt = pick_rhyme_syllable(
                    &vocab,
                    &RhymeTarget {
                        pos: 7,
                        rime: None,
                        avoid_rime: Some(&b_rime),
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: Some(sub4_6.opposite_bang()),
                    },
                    &used_words,
                    rng,
                );
                used_words.push(alt.word);
                words4[7] = if no_diacritics {
                    alt.word.chars().map(strip_vi_char).collect()
                } else {
                    alt.word.to_string()
                };
                l4 = words4.join(" ");
            }

            vec![l1, l2, l3, l4]
        }
        PoemStyle::DuongLuat => {
            // Thất ngôn tứ tuyệt (4 lines x 7 words) with strict Nhị-Tứ-Lục phân minh, Niêm, Đối, no Tam bình vĩ.
            let chosen_rime = rng.choose(&rich_bang).clone();
            let bang_first = rng.chance(1, 2);

            let patterns: [[Option<Tone>; 7]; 4] = if bang_first {
                [
                    [
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                    ],
                    [
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                    ],
                    [
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                    ],
                    [
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                    ],
                ]
            } else {
                [
                    [
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                    ],
                    [
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                    ],
                    [
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                    ],
                    [
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                        Some(Tone::Bang),
                        Some(Tone::Trac),
                        Some(Tone::Trac),
                        Some(Tone::Bang),
                    ],
                ]
            };

            let mut out = Vec::with_capacity(4);
            for (i, pat) in patterns.iter().enumerate() {
                let target = if i == 2 {
                    RhymeTarget {
                        pos: 6,
                        rime: None,
                        avoid_rime: Some(&chosen_rime),
                        tone: Tone::Trac,
                        prefer_subtone: None,
                        strict_subtone: None,
                    }
                } else {
                    RhymeTarget {
                        pos: 6,
                        rime: Some(&chosen_rime),
                        avoid_rime: None,
                        tone: Tone::Bang,
                        prefer_subtone: None,
                        strict_subtone: None,
                    }
                };
                let (line, _) = build_line(
                    &vocab,
                    pat,
                    &[target],
                    &mut used_words,
                    capitalize_sentence,
                    no_diacritics,
                    rng,
                );
                out.push(line);
            }
            out
        }
    };

    if trailing_period && let Some(last) = lines.last_mut() {
        let punct = *rng.choose(&[".", ".", "...", "?", "!"]);
        last.push_str(punct);
    }

    lines.join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn info(w: &str) -> (Tone, SubTone, String) {
        let (st, r) = extract_subtone_and_rime(w).unwrap();
        (st.tone(), st, r)
    }

    #[test]
    fn analyzes_rimes_accurately() {
        assert_eq!(info("mây").2, info("cây").2);
        assert_eq!(info("mây").0, Tone::Bang);
        assert_eq!(info("cá").0, Tone::Trac);
        assert_eq!(info("hoa").2, "oa");
        assert_eq!(info("qua").2, "oa");
        assert_eq!(info("quân").2, info("xuân").2);
        assert_eq!(info("quy").2, info("tuy").2);
        assert_eq!(info("giếng").2, info("tiếng").2);
        assert_eq!(info("yêu").2, info("chiều").2);
        assert!(extract_subtone_and_rime("web").is_none());
    }

    #[test]
    fn luc_bat_strict_4_lines_prosody() {
        for seed in 1..=40u64 {
            let mut rng = Rng::from_seed(seed);
            let out = generate_poem(PoemStyle::LucBat, 15, true, false, false, &mut rng);
            let lines: Vec<Vec<&str>> = out
                .lines()
                .map(|l| l.split_whitespace().collect())
                .collect();
            assert_eq!(lines.len(), 4);
            assert_eq!(lines[0].len(), 6);
            assert_eq!(lines[1].len(), 8);
            assert_eq!(lines[2].len(), 6);
            assert_eq!(lines[3].len(), 8);

            // No repeated words across all 4 lines.
            let mut seen = HashSet::new();
            for line in &lines {
                for &w in line {
                    assert!(seen.insert(w.to_lowercase()), "duplicate word: {w}");
                }
            }

            // 2-4-6-8 Bang/Trac rules
            for (li, line) in lines.iter().enumerate() {
                assert_eq!(info(line[1]).0, Tone::Bang, "seed={seed} line={li} pos 2");
                assert_eq!(info(line[3]).0, Tone::Trac, "seed={seed} line={li} pos 4");
                assert_eq!(info(line[5]).0, Tone::Bang, "seed={seed} line={li} pos 6");
                if line.len() == 8 {
                    assert_eq!(info(line[6]).0, Tone::Trac, "seed={seed} line={li} pos 7");
                    assert_eq!(info(line[7]).0, Tone::Bang, "seed={seed} line={li} pos 8");
                }
            }

            // Rhyme links & Ngang/Huyen opposition in 8-word lines
            assert_eq!(info(lines[0][5]).2, info(lines[1][5]).2);
            assert_eq!(info(lines[1][7]).2, info(lines[2][5]).2);
            assert_eq!(info(lines[2][5]).2, info(lines[3][5]).2);
            assert_ne!(info(lines[1][5]).1, info(lines[1][7]).1);
            assert_ne!(info(lines[3][5]).1, info(lines[3][7]).1);
        }
    }

    #[test]
    fn song_that_luc_bat_strict_4_lines_prosody() {
        for seed in 1..=40u64 {
            let mut rng = Rng::from_seed(seed * 7 + 3);
            let out = generate_poem(PoemStyle::SongThatLucBat, 20, false, false, false, &mut rng);
            let lines: Vec<Vec<&str>> = out
                .lines()
                .map(|l| l.split_whitespace().collect())
                .collect();
            assert_eq!(lines.len(), 4);
            assert_eq!(lines[0].len(), 7);
            assert_eq!(lines[1].len(), 7);
            assert_eq!(lines[2].len(), 6);
            assert_eq!(lines[3].len(), 8);

            let mut seen = HashSet::new();
            for line in &lines {
                for &w in line {
                    assert!(seen.insert(w.to_lowercase()), "duplicate word: {w}");
                }
            }

            // Song thất tone checkpoints (3-5-7): L1 = T-B-T, L2 = B-T-B
            assert_eq!(info(lines[0][2]).0, Tone::Trac);
            assert_eq!(info(lines[0][4]).0, Tone::Bang);
            assert_eq!(info(lines[0][6]).0, Tone::Trac);
            assert_eq!(info(lines[1][2]).0, Tone::Bang);
            assert_eq!(info(lines[1][4]).0, Tone::Trac);
            assert_eq!(info(lines[1][6]).0, Tone::Bang);

            // Trac rhyme L1[6] == L2[4]; Bang rhyme L2[6] == L3[5] == L4[5]
            assert_eq!(info(lines[0][6]).2, info(lines[1][4]).2);
            assert_eq!(info(lines[1][6]).2, info(lines[2][5]).2);
            assert_eq!(info(lines[2][5]).2, info(lines[3][5]).2);
            assert_ne!(info(lines[3][5]).1, info(lines[3][7]).1);
        }
    }

    #[test]
    fn duong_luat_tu_tuyet_strict_4_lines_prosody() {
        for seed in 1..=40u64 {
            let mut rng = Rng::from_seed(seed * 13 + 5);
            let out = generate_poem(PoemStyle::DuongLuat, 15, true, false, false, &mut rng);
            let lines: Vec<Vec<&str>> = out
                .lines()
                .map(|l| l.split_whitespace().collect())
                .collect();
            assert_eq!(lines.len(), 4);
            let mut seen = HashSet::new();
            for line in &lines {
                assert_eq!(line.len(), 7);
                for &w in line {
                    assert!(seen.insert(w.to_lowercase()), "duplicate word: {w}");
                }
                // Nhị-Tứ-Lục phân minh: pos 2 == pos 6 != pos 4
                let t2 = info(line[1]).0;
                let t4 = info(line[3]).0;
                let t6 = info(line[5]).0;
                assert_ne!(t2, t4);
                assert_eq!(t2, t6);
                // Avoid Tam bình vĩ (B-B-B at pos 5-6-7)
                assert!(
                    !(info(line[4]).0 == Tone::Bang
                        && info(line[5]).0 == Tone::Bang
                        && info(line[6]).0 == Tone::Bang)
                );
            }

            // Niêm (1-4, 2-3) & Đối (1-2, 3-4)
            assert_eq!(info(lines[0][1]).0, info(lines[3][1]).0);
            assert_eq!(info(lines[1][1]).0, info(lines[2][1]).0);
            assert_ne!(info(lines[0][1]).0, info(lines[1][1]).0);

            // Rime on lines 1, 2, 4 (Bang), line 3 ends Trac (different rime)
            let r1 = info(lines[0][6]);
            let r2 = info(lines[1][6]);
            let r3 = info(lines[2][6]);
            let r4 = info(lines[3][6]);
            assert_eq!(r1.0, Tone::Bang);
            assert_eq!(r2.0, Tone::Bang);
            assert_eq!(r4.0, Tone::Bang);
            assert_eq!(r3.0, Tone::Trac);
            assert_eq!(r1.2, r2.2);
            assert_eq!(r1.2, r4.2);
            assert_ne!(r3.2, r1.2);
        }
    }
}
