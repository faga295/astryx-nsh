//! A pasted number is accepted only when its grouping or decimal notation is unambiguous.
use nsh_core::platform::Locale;
use regex::Regex;
use std::sync::LazyLock;
use unicode_normalization::UnicodeNormalization;

fn separators(locale: Locale) -> (char, char, usize) {
    if locale.region() == Some("CH") && matches!(locale.language(), "de" | "it") {
        return ('’', '.', 3);
    }
    if locale.region() == Some("IN") || matches!(locale.language(), "hi" | "bn" | "mr") {
        return (',', '.', 2);
    }
    match locale.language() {
        "fr" | "sv" | "fi" | "ru" | "nb" | "pl" | "uk" | "cs" | "sk" => (' ', ',', 3),
        "de" | "es" | "it" | "pt" | "da" | "nl" | "tr" | "el" | "id" => ('.', ',', 3),
        "ar" | "fa" => ('٬', '٫', 3),
        _ => (',', '.', 3),
    }
}

fn read(core: &str, group: char, decimal: char, secondary: usize) -> Option<String> {
    let (integer, fraction) = core.split_once(decimal).unwrap_or((core, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if !digits(fraction) || integer.is_empty() && fraction.is_empty() {
        return None;
    }
    let chunks = integer.split(group).collect::<Vec<_>>();
    if !chunks.iter().all(|s| digits(s)) {
        return None;
    }
    if chunks.len() > 1
        && (chunks[0].is_empty()
            || chunks[0].len() > secondary
            || chunks.last()?.len() != 3
            || !chunks[1..chunks.len() - 1]
                .iter()
                .all(|part| part.len() == secondary))
    {
        return None;
    }
    Some(format!("{}.{}", chunks.concat(), fraction))
}

fn magnitude(core: &str, locale: Locale) -> Option<String> {
    let (group, decimal, secondary) = separators(locale);
    if let Some(value) = read(core, group, decimal, secondary).or_else(|| read(core, '\0', '.', 3))
    {
        return Some(value);
    }
    let mut separators = Vec::new();
    for c in core.chars().filter(|c| !c.is_ascii_digit()) {
        if !matches!(c, '.' | ',' | ' ' | '\'' | '’' | '٬' | '٫') {
            return None;
        }
        if !separators.contains(&c) {
            separators.push(c);
        }
    }
    if separators.len() > 2 {
        return None;
    }
    separators.iter().find_map(|group| {
        if !matches!(group, ' ' | '\'' | '’') && core.matches(*group).count() < 2 {
            return None;
        }
        let decimal = separators
            .iter()
            .find(|c| *c != group)
            .copied()
            .unwrap_or('\0');
        read(core, *group, decimal, 3)
    })
}

static CURRENCY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\p{Sc}\s*|\s*\p{Sc}$").unwrap());
static EXPONENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*[eE]\s*([+-]?[0-9]+)$").unwrap());
static DIGIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\p{Nd}$").unwrap());

fn fold(c: char) -> Option<char> {
    match c {
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2066}'..='\u{2069}' => None,
        '−' | '﹣' => Some('-'),
        c if c.is_ascii() => Some(c),
        c if DIGIT.is_match(c.encode_utf8(&mut [0; 4])) => {
            // Unicode decimal digits occur in contiguous sets of ten.
            let code = c as u32;
            let mut first = code;
            while let Some(prev) = char::from_u32(first - 1)
                && DIGIT.is_match(prev.encode_utf8(&mut [0; 4]))
            {
                first -= 1;
            }
            char::from_digit((code - first) % 10, 10)
        }
        c => Some(c),
    }
}
pub(super) fn parse(text: &str, locale: Locale) -> Option<f64> {
    let normalized: String = text.nfkc().filter_map(fold).collect();
    let s = normalized.trim();
    let accounting = s.strip_prefix('(').and_then(|rest| rest.strip_suffix(')'));
    let s = CURRENCY.replace_all(accounting.unwrap_or(s).trim(), "");
    let (negative, number) = if let Some(rest) = s.strip_prefix('-').or_else(|| s.strip_suffix('-'))
    {
        if accounting.is_some() {
            return None;
        }
        (true, rest)
    } else if let Some(rest) = s.strip_prefix('+').or_else(|| s.strip_suffix('+')) {
        if accounting.is_some() {
            return None;
        }
        (false, rest)
    } else {
        (accounting.is_some(), s.as_ref())
    };
    let core = CURRENCY.replace_all(number.trim(), "");
    let (core, exponent) = EXPONENT
        .captures(&core)
        .map_or((core.as_ref(), ""), |caps| {
            (
                &core[..caps.get(0).unwrap().start()],
                caps.get(1).unwrap().as_str(),
            )
        });
    let mut plain = magnitude(core.trim(), locale)?;
    if !exponent.is_empty() {
        plain.push('e');
        plain.push_str(exponent);
    }
    let value: f64 = plain.parse().ok()?;
    value.is_finite().then_some(if negative && value != 0. {
        -value
    } else {
        value
    })
}
