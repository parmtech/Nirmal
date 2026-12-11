// SPDX-License-Identifier: Apache-2.0
//! A selection nominates one displayed file for confirmation. It grants no read.
use super::super::files;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Choice {
    Number(usize),
    Last,
    Named(String),
}

// Only a single script, no leading zero, and at most 16 displayed files.
fn digits(word: &str) -> Option<usize> {
    let first = word.chars().next()?;
    let script = [
        "0123456789",
        "੦੧੨੩੪੫੬੭੮੯",
        "۰۱۲۳۴۵۶۷۸۹",
        "٠١٢٣٤٥٦٧٨٩",
        "०१२३४५६७८९",
    ]
    .into_iter()
    .find(|s| s.contains(first))?;
    if script.starts_with(first) || word.chars().count() > 2 {
        return None;
    }
    let n = word.chars().try_fold(0, |n, c| {
        Some(10 * n + script.chars().position(|x| x == c)?)
    })?;
    (1..=16).contains(&n).then_some(n)
}

fn ordinal(word: &str) -> Option<Choice> {
    let n = match word {
        "ਪਹਿਲੀ" | "pehli" | "pehlii" | "pehali" | "first" | "پہلی" | "पहली" => {
            1
        }
        "ਦੂਜੀ" | "ਦੂਸਰੀ" | "duji" | "dooji" | "second" | "دوجی" | "दूजी" | "दूसरी" => {
            2
        }
        "ਤੀਜੀ" | "teeji" | "tiji" | "third" | "تیجی" | "तीजी" | "तीसरी" => {
            3
        }
        "ਚੌਥੀ" | "chauthi" | "fourth" | "چوتھی" | "चौथी" => 4,
        "ਪੰਜਵੀਂ" | "panjvi" | "panjvin" | "fifth" | "پنجویں" | "पंजवीं" => {
            5
        }
        "ਛੇਵੀਂ" => 6,
        "ਸੱਤਵੀਂ" => 7,
        "ਅੱਠਵੀਂ" => 8,
        "ਨੌਵੀਂ" => 9,
        "ਦਸਵੀਂ" => 10,
        "ਗਿਆਰ੍ਹਵੀਂ" | "ਗਿਆਰਵੀਂ" => 11,
        "ਬਾਰ੍ਹਵੀਂ" | "ਬਾਰਵੀਂ" => 12,
        "ਤੇਰ੍ਹਵੀਂ" | "ਤੇਰਵੀਂ" => 13,
        "ਚੌਦ੍ਹਵੀਂ" | "ਚੌਦਵੀਂ" => 14,
        "ਪੰਦਰ੍ਹਵੀਂ" | "ਪੰਦਰਵੀਂ" => 15,
        "ਸੋਲ੍ਹਵੀਂ" | "ਸੋਲਵੀਂ" => 16,
        "ਆਖ਼ਰੀ" | "ਆਖ਼ਰੀ" | "ਆਖਰੀ" | "ਅਖੀਰਲੀ" | "ਆਖ਼ਰਲੀ" | "ਅਖੀਰੀ" | "last" | "akhri" | "aakhri"
        | "akheerli" | "آخری" | "अखीरली" | "आख़री" | "आखरी" => {
            return Some(Choice::Last)
        }
        _ => digits(word)?,
    };
    Some(Choice::Number(n - 1))
}

fn selector<'a>(words: &'a [&'a str]) -> Option<(Choice, &'a [&'a str])> {
    let (prefix, words) = match words {
        [noun, tail @ ..] if files::file_noun(noun) => (true, tail),
        _ => (false, words),
    };
    let (choice, tail) = match words {
        ["ਨੰਬਰ" | "number" | "nambar" | "نمبر" | "नंबर" | "नम्बर", n, tail @ ..] => {
            (Choice::Number(digits(n)? - 1), tail)
        }
        [word, tail @ ..] => (ordinal(word)?, tail),
        _ => return None,
    };
    let tail = match tail {
        ["ਵਾਲੀ" | "wali" | "vaali" | "waali" | "والی" | "वाली", rest @ ..] => {
            rest
        }
        _ => tail,
    };
    let tail = match tail {
        [noun, rest @ ..] if !prefix && files::file_noun(noun) => rest,
        _ => tail,
    };
    Some((choice, tail))
}

fn no(word: &str) -> bool {
    matches!(
        word,
        "ਨਹੀਂ" | "ਨਹੀ" | "nahi" | "nahin" | "no" | "نہیں" | "नहीं"
    )
}

// Only the correction grammar consumes commas. Keep any rejected ordinal
// separate so that “ਦੂਜੀ ਨਹੀਂ, ਦੂਜੀ” cannot silently select that same file.
fn correction<'a>(words: &'a [&'a str]) -> (&'a [&'a str], Option<Choice>) {
    let rest = match words {
        [word, "ਜੀ" | "ji" | "جی" | "जी", ",", tail @ ..]
            if no(word) || matches!(*word, "ਨਾ" | "na" | "نہ" | "ना") =>
        {
            tail
        }
        [word, ",", tail @ ..] | [word, tail @ ..] if no(word) => tail,
        _ => words,
    };
    if let ["ਉਹ" | "ਓਹ" | "ਇਹ" | "oh" | "eh" | "اوہ" | "ओह", neg, ",", tail @ ..] = rest
    {
        if no(neg) {
            return (tail, None);
        }
    }
    if let Some((excluded, [neg, ",", tail @ ..])) = selector(rest) {
        if no(neg) {
            return (tail, Some(excluded));
        }
    }
    (rest, None)
}

pub(super) struct Selection {
    pub target: Choice,
    pub corrected: bool,
    pub excluded_number: Option<usize>,
}

pub(super) fn parse(line: &str, allow_bare: bool) -> Option<Selection> {
    if line
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return None;
    }
    // Protect the quoted key from case folding, comma splitting and trimming.
    // A quoted imperative belongs to the ordinary named-request parser.
    let line = line.trim();
    let (prefix, name) = match line.split_once('"') {
        Some((prefix, rest)) if allow_bare => {
            let name = rest.strip_suffix('"')?;
            if name.contains('"')
                || name.trim().is_empty()
                || (!prefix.is_empty() && !prefix.ends_with(char::is_whitespace))
            {
                return None;
            }
            (prefix, Some(name))
        }
        Some(_) => return None,
        None => (line, None),
    };
    let text = prefix.to_ascii_lowercase().replace([',', '،'], " , ");
    let tokens: Vec<_> = text.split_whitespace().collect();
    let (words, excluded) = correction(&tokens);
    let corrected = words.len() != tokens.len();
    if let Some(name) = name {
        return (words.is_empty() && excluded.is_none()).then(|| Selection {
            target: Choice::Named(name.to_owned()),
            corrected,
            excluded_number: None,
        });
    }
    let (choice, tail) = selector(words)?;
    // A name or “last” may still point to the rejected number. Without
    // catalogue access only two distinct numeric positions are unambiguous.
    let excluded_number = match (excluded, &choice) {
        (None, _) => None,
        (Some(Choice::Number(a)), Choice::Number(b)) if a != *b => Some(a),
        _ => return None,
    };
    let selection = Selection {
        target: choice,
        corrected,
        excluded_number,
    };
    if tail.is_empty() {
        return allow_bare.then_some(selection);
    }
    if corrected {
        return None;
    }
    let verb = match tail {
        ["ਨੂੰ" | "nu" | "ਨੂ" | "نوں" | "नूं", rest @ ..] => rest,
        _ => tail,
    };
    files::imperative(verb).then_some(selection)
}

#[cfg(test)]
mod tests {
    use super::Choice::*;
    fn parse(line: &str, bare: bool) -> Option<super::Choice> {
        super::parse(line, bare).map(|s| s.target)
    }

    #[test]
    fn direct_ordinal_imperatives_are_choices_in_either_state() {
        for (line, expected) in [
            ("ਦੂਜੀ ਵਾਲੀ ਵਿਖਾ", Number(1)),
            ("ਆਖ਼ਰੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ", Last),
            ("file number 2 open kar de", Number(1)),
            ("ਫ਼ਾਈਲ ਨੰਬਰ ੩ ਨੂੰ ਪੜ੍ਹੋ", Number(2)),
            ("ਪੰਜਵੀਂ ਵਾਲੀ ਫਾਈਲ ਪੜ੍ਹ ਕੇ ਵਿਖਾ", Number(4)),
            ("دوجی والی کھول دے", Number(1)),
            ("दूजी वाली विखा", Number(1)),
            ("फाइल नंबर २ खोल दे", Number(1)),
            ("LAST ਵਾਲੀ ਵਿਖਾ", Last),
        ] {
            for allow_bare in [false, true] {
                assert_eq!(parse(line, allow_bare).as_ref(), Some(&expected), "{line}");
            }
        }
    }

    #[test]
    fn bare_choices_and_corrections_require_context() {
        for (line, expected) in [
            ("ਪਹਿਲੀ", Number(0)),
            ("ਦੂਜੀ ਵਾਲੀ", Number(1)),
            ("ਸੋਲ੍ਹਵੀਂ", Number(15)),
            ("last ਵਾਲੀ", Last),
            ("آخری والی", Last),
            ("ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ", Number(0)),
            ("ਨਾ ਜੀ, ਦੂਜੀ ਵਾਲੀ", Number(1)),
            ("ਦੂਜੀ ਨਹੀਂ, ਤੀਜੀ ਵਾਲੀ", Number(2)),
            ("duji wali nahi, teeji wali", Number(2)),
            ("نہیں، پہلی والی", Number(0)),
            ("नहीं, दूजी वाली", Number(1)),
            ("\"A  B\"", Named("A  B".into())),
            ("ਨਹੀਂ \"A\"", Named("A".into())),
            ("NAHI, \"ਫ਼, A  ਫ਼\"", Named("ਫ਼, A  ਫ਼".into())),
        ] {
            assert_eq!(parse(line, false), None, "{line}");
            assert_eq!(parse(line, true), Some(expected), "{line}");
        }
    }

    #[test]
    fn numbers_use_one_script_and_exactly_the_displayed_range() {
        for script in [
            "0123456789",
            "੦੧੨੩੪੫੬੭੮੯",
            "۰۱۲۳۴۵۶۷۸۹",
            "٠١٢٣٤٥٦٧٨٩",
            "०१२३४५६७८९",
        ] {
            for i in 1..=16 {
                let text: String = i
                    .to_string()
                    .bytes()
                    .map(|b| script.chars().nth((b - b'0') as usize).unwrap())
                    .collect();
                assert_eq!(parse(&text, true), Some(Number(i - 1)), "{text}");
                assert_eq!(parse(&text, false), None, "{text}");
            }
        }
        for bad in [
            "", "0", "੦੧", "001", "+1", "१੬", "1۲", "۱٢", "১", "17", "੧੭", "100", "1.2", "1e1",
        ] {
            assert_eq!(parse(bad, true), None, "{bad}");
        }
    }

    #[test]
    fn rejects_competing_targets_actions_and_negated_requests() {
        for line in [
            "ਪਹਿਲੀ ਤੇ ਦੂਜੀ",
            "last 2",
            "1 ਜਾਂ 2",
            "ਦੂਜੀ ਨਹੀਂ, ੨",
            "ਦੂਜੀ ਨਹੀਂ, last",
            "ਦੂਜੀ ਨਹੀਂ, \"A\"",
            "ਦੂਜੀ ਨਹੀਂ, ਤੀਜੀ ਤੇ ਪਹਿਲੀ",
            "ਦੂਜੀ ਨਹੀਂ",
            "ਦੂਜੀ ਵਾਲੀ ਨਹੀਂ ਵਿਖਾ",
            "ਨਹੀਂ, ਦੂਜੀ ਵਿਖਾ",
            "ਨਾ ਦੂਜੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ",
            "੧ ਖੋਲ੍ਹ ਦੇ ਤੇ ੨ ਖੋਲ੍ਹ ਦੇ",
            "੨ ਓਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
            "੨ ਨਾ ਮਿਟਾਈਂ",
            "ਦੂਜੀ ਵਾਲੀ ਵਿਖਾ?",
            "ਦੂਜੀ ਵਾਲੀ ਦੇ ਅੰਦਰ ਕੀ ਆ",
            "੨ ਪੜ੍ਹਨੀਂ ਆ",
            "੨ ਵਿਖਾਈ",
            "file number 2 file khol de",
            "ਪਹਿਲੀ\nਵਾਲੀ",
            "ਦੂਜੀ\u{2028}ਵਿਖਾ",
            "੨\0",
            "\"\"",
            "\"A\" \"B\"",
            "\"A\" ਵਿਖਾ",
            "file \"A\" ਖੋਲ੍ਹੋ",
            "ਨਹੀਂ, \"A\" ਵਿਖਾ",
            "ਨਹੀਂ\"A\"",
            "ਉਹ ਕਹਿੰਦਾ \"A\"",
        ] {
            for allow_bare in [true, false] {
                assert_eq!(parse(line, allow_bare), None, "{line}");
            }
        }
    }
}
