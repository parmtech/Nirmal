// SPDX-License-Identifier: Apache-2.0
//! Explicit content search, with byte-exact quoted data and a closed grammar.
use super::MAX_INPUT;
mod dictionary;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Search<'a> {
    Exact(&'a str),
    Related(&'a str),
}

impl Search<'_> {
    pub(super) fn matches(self, text: &str) -> bool {
        match self {
            Self::Exact(query) => text.contains(query),
            Self::Related(query) => dictionary::related(query, text),
        }
    }
}

pub(super) fn request(line: &str) -> Option<Search<'_>> {
    if line.len() > MAX_INPUT
        || line.chars().any(|c| {
            c.is_control()
                || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' |
            '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
    {
        return None;
    }
    let line = line
        .trim()
        .trim_end_matches(['.', '।', '۔', '!'])
        .trim_end();
    let mut parts = line.split('"');
    let before = parts.next()?;
    let value = parts.next()?;
    let after = parts.next()?;
    if parts.next().is_some()
        || value.trim().is_empty()
        || value.len() > 128
        || !before.ends_with(char::is_whitespace)
        || !after.starts_with(char::is_whitespace)
    {
        return None;
    }
    let b = before.to_ascii_lowercase();
    let a = after.to_ascii_lowercase();
    let b: Vec<_> = b.split_whitespace().collect();
    let a: Vec<_> = a.split_whitespace().collect();
    let b = match b.as_slice() {
        ["ਜ਼ਰਾ" | "ਜਰਾ" | "zara" | "ذرا" | "जरा" | "please", rest @ ..] => {
            rest
        }
        rest => rest,
    };
    let a = match a.as_slice() {
        [rest @ .., "ਜੀ" | "ji" | "جی" | "जी"] => rest,
        rest => rest,
    };
    match (b, a) {
        (
            ["ਲਿਖਤ" | "ਫਾਈਲਾਂ" | "ਫ਼ਾਈਲਾਂ" | "ਫਾਇਲਾਂ" | "ਫ਼ਾਇਲਾਂ" | "files" | "فائلاں" | "फाइलां" | "लिखत", "ਵਿੱਚ" | "ਵਿਚ" | "ਚ" | "vich" | "وچ" | "विच"],
            ["ਲੱਭੋ" | "ਲੱਭ" | "ਲਭੋ" | "labho" | "لبھو" | "लब्भो"]
            | ["ਲੱਭ" | "labh" | "لبھ" | "लब्भ", "ਦੇ" | "ਦਿਓ" | "ਦੇਵੋ" | "de" | "deo" | "دے" | "दे"],
        )
        | (["find" | "search"], ["in", "files"])
        | (
            ["ਲੱਭੋ" | "ਲੱਭ" | "labho" | "لبھو" | "लब्भो"],
            ["ਲਿਖਤ" | "files" | "ਫ਼ਾਈਲਾਂ" | "ਫਾਈਲਾਂ", "ਵਿੱਚ" | "ਵਿਚ" | "ਚ" | "vich"],
        ) => Some(Search::Exact(value)),
        (["ਅਰਥ" | "ਅਰਥਾਂ" | "meaning" | "arth" | "معنی" | "अर्थ", "ਤੋਂ" | "ਨਾਲ" | "ton" | "nal" | "توں" | "नाल"],
         ["ਲੱਭੋ" | "ਲੱਭ" | "labho" | "لبھو" | "लब्भो"] |
         ["ਲੱਭ" | "labh" | "لبھ" | "लब्भ", "ਦੇ" | "ਦਿਓ" | "de" | "deo" | "دے" | "दे"]) |
        (["find" | "search", "related"], ["in", "files"]) => Some(Search::Related(value)),
        _ => None,
    }
}

#[cfg(test)]
fn query(line: &str) -> Option<&str> {
    match request(line)? {
        Search::Exact(value) => Some(value),
        Search::Related(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_data_and_complete_requests() {
        for line in [
            "ਲਿਖਤ ਵਿੱਚ \"A  B\" ਲੱਭੋ",
            "ਜ਼ਰਾ ਫ਼ਾਈਲਾਂ ਚ \"A  B\" ਲੱਭ ਦੇ ਜੀ",
            "FIND \"A  B\" IN FILES",
            "فائلاں وچ \"A  B\" لبھ دے",
            "फाइलां विच \"A  B\" लब्भ दे",
            "ਲੱਭੋ \"A  B\" files vich",
        ] {
            assert_eq!(query(line), Some("A  B"), "{line}");
        }
        assert_eq!(query("ਲਿਖਤ ਵਿੱਚ \"ਮਿਟਾ ਦੇ\" ਲੱਭੋ"), Some("ਮਿਟਾ ਦੇ"));
        assert_eq!(query("find \" A \" in files"), Some(" A "));
    }
    #[test]
    fn related_search_is_explicit_and_whole_clause() {
        for line in [
            "ਅਰਥ ਤੋਂ \"ਚਿੱਠੀ\" ਲੱਭੋ", "ਜ਼ਰਾ ਅਰਥ ਨਾਲ \"ਚਿੱਠੀ\" ਲੱਭ ਦੇ ਜੀ",
            "arth ton \"ਚਿੱਠੀ\" labh de", "معنی توں \"ਚਿੱਠੀ\" لبھ دے",
            "अर्थ नाल \"ਚਿੱਠੀ\" लब्भ दे", "FIND RELATED \"ਚਿੱਠੀ\" IN FILES",
        ] {
            assert_eq!(request(line), Some(Search::Related("ਚਿੱਠੀ")), "{line}");
        }
        for line in [
            "ਅਰਥ ਤੋਂ \"ਚਿੱਠੀ\" ਨਾ ਲੱਭੋ", "find related \"x\" in files?",
            "find related \"x\" in files ਤੇ ਮਿਟਾ ਦੇ",
            "ਉਹ ਕਹਿੰਦਾ find related \"x\" in files",
            "find related \"x\" \"y\" in files", "find related \" \" in files",
        ] {
            assert_eq!(request(line), None, "{line}");
        }
    }

    #[test]
    fn refuses_negation_questions_quotes_and_invalid_data() {
        for line in [
            "ਲਿਖਤ ਵਿੱਚ \"A\" ਨਾ ਲੱਭੋ",
            "find \"A\" in files?",
            "ਉਹ ਕਹਿੰਦਾ find \"A\" in files",
            "find \"A\" in files ਤੇ ਮਿਟਾ ਦੇ",
            "find \"\" in files",
            "find \" \" in files",
            "find\"A\" in files",
            "find \"A\"in files",
            "find \"A\" \"B\" in files",
            "find \"A\nB\" in files",
            "find \"A\u{202e}B\" in files",
            "\"find A in files\"",
            "find \"A\" in files\n",
        ] {
            assert_eq!(query(line), None, "{line:?}");
        }
        assert!(query(&format!("find \"{}\" in files", "x".repeat(128))).is_some());
        assert!(query(&format!("find \"{}\" in files", "x".repeat(129))).is_none());
    }
}
