// SPDX-License-Identifier: Apache-2.0
//! Explicit content search, with byte-exact quoted data and a closed grammar.
use super::MAX_INPUT;
mod dictionary;
mod followup;
pub(super) use followup::{parse as followup, Followup};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Search<'a> {
    Exact(&'a str),
    Related(&'a str),
    Both(&'a str, &'a str),
    Either(&'a str, &'a str),
}

impl<'a> Search<'a> {
    pub(super) fn matches(self, text: &str) -> bool {
        match self {
            Self::Exact(query) => text.contains(query),
            Self::Related(query) => dictionary::related(query, text),
            Self::Both(a, b) => dictionary::related(a, text) && dictionary::related(b, text),
            Self::Either(a, b) => dictionary::related(a, text) || dictionary::related(b, text),
        }
    }
    // Even in OR searches, a known ambiguity must be resolved first.
    pub(super) fn ambiguity(self) -> Option<(&'a str, &'static [&'static str])> {
        let one = |term: &'a str| dictionary::ambiguity(term).map(|options| (term, options));
        match self {
            Self::Exact(_) => None,
            Self::Related(term) => one(term),
            Self::Both(a,b) | Self::Either(a,b) => one(a).or_else(|| one(b)),
        }
    }
}

/// Store only the bounded terms and operator, never a file or approval.
pub(super) struct Deferred {
    exact: bool,
    first: String,
    second: Option<(bool, String)>,
}

impl Deferred {
    pub(super) fn new(query: Search<'_>) -> Self {
        let exact = matches!(query, Search::Exact(_));
        let (first, second) = match query {
            Search::Exact(a) | Search::Related(a) => (a, None),
            Search::Both(a, b) => (a, Some((true, b.to_owned()))),
            Search::Either(a, b) => (a, Some((false, b.to_owned()))),
        };
        Self { exact, first: first.to_owned(), second }
    }

    pub(super) fn view(&self) -> Search<'_> {
        match &self.second {
            None if self.exact => Search::Exact(&self.first),
            None => Search::Related(&self.first),
            Some((true, b)) => Search::Both(&self.first, b),
            Some((false, b)) => Search::Either(&self.first, b),
        }
    }

    /// Change one uniquely identified term. Keep the mode and other term.
    /// Unquoted shorthand is only for related searches, not exact data.
    pub(super) fn replace(mut self, old: &str, new: &str, quoted: bool) -> Option<Self> {
        if self.exact && !quoted { return None; }
        let same = |value: &str| if self.exact { value == old } else { dictionary::same_concept(value, old) };
        let first = same(&self.first);
        let second = self.second.as_ref().is_some_and(|(_, b)| same(b));
        match (first, second) {
            (true, false) => self.first = new.to_owned(),
            (false, true) => self.second.as_mut()?.1 = new.to_owned(),
            _ => return None,
        }
        Some(self)
    }

    /// One immediate reply, selecting only a sense of the current term.
    /// An unrelated turn expires this question; it is not a new command.
    pub(super) fn resolve(mut self, line: &str) -> Option<Self> {
        let line = super::clean(line)?;
        let (_, options) = self.view().ambiguity()?;
        let sense = dictionary::choose_sense(line, options)?;
        if dictionary::ambiguity(&self.first).is_some() {
            self.first = sense.to_owned();
        } else {
            self.second.as_mut()?.1 = sense.to_owned();
        }
        Some(self)
    }
}

fn valid_term(s: &str) -> bool {
    !s.trim().is_empty() && s.len() <= 128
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
    let middle = parts.next()?;
    let (after, pair) = match parts.next() {
        None => (middle, None),
        Some(second) => {
            if !valid_term(second) || !middle.starts_with(char::is_whitespace)
                || !middle.ends_with(char::is_whitespace) {
                return None;
            }
            let both = match middle.trim().to_ascii_lowercase().as_str() {
                "ਅਤੇ" | "ਤੇ" | "ਅਰ" | "and" | "ate" | "te" | "تے" | "اور" | "अते" | "ते" | "और" => true,
                "ਜਾਂ" | "ਜਾ" | "or" | "jaan" | "یا" | "ਜਾਂ ਕਿ" | "या" => false,
                _ => return None,
            };
            (parts.next()?, Some((both, second)))
        }
    };
    if parts.next().is_some()
        || !valid_term(value)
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
    let single = match (b, a) {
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
    }?;
    match (single, pair) {
        (Search::Related(first), Some((true, second))) => Some(Search::Both(first, second)),
        (Search::Related(first), Some((false, second))) => Some(Search::Either(first, second)),
        (_, Some(_)) => None,
        (single, None) => Some(single),
    }
}

#[cfg(test)]
fn query(line: &str) -> Option<&str> {
    match request(line)? {
        Search::Exact(value) => Some(value),
        _ => None,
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
    fn two_concepts_require_an_explicit_complete_related_request() {
        for (line, expected) in [
            (r#"ਅਰਥ ਤੋਂ "ਚਾਹ" ਤੇ "ਕੱਪ" ਲੱਭੋ"#, Search::Both("ਚਾਹ","ਕੱਪ")),
            (r#"FIND RELATED "tea" AND "cup" IN FILES"#, Search::Both("tea","cup")),
            (r#"معنی توں "چائے" یا "پانی" لبھ دے"#, Search::Either("چائے","پانی")),
            (r#"अर्थ नाल "चाय" और "कप" लब्भ दे"#, Search::Both("चाय","कप")),
            (r#"arth ton "tea" or "water" labh de"#, Search::Either("tea","water")),
        ] { assert_eq!(request(line), Some(expected), "{line}"); }
        for line in [
            r#"find "tea" and "cup" in files"#,
            r#"find related "tea" "cup" in files"#,
            r#"find related "tea"and "cup" in files"#,
            r#"find related "tea" and"cup" in files"#,
            r#"find related "tea" and "" in files"#,
            r#"find related "tea" and "cup" or "water" in files"#,
            r#"find related "tea" not "cup" in files"#,
            r#"find related "tea" and "cup" in files ਤੇ ਮਿਟਾ ਦੇ"#,
            r#"find related "tea" and "cup" in files?"#,
        ] { assert_eq!(request(line), None, "{line}"); }
        assert!(Search::Both("tea","cup").matches("ਚਾਹ ਦਾ ਕੱਪ"));
        assert!(!Search::Both("tea","cup").matches("ਚਾਹ"));
        assert!(Search::Either("tea","cup").matches("ਚਾਹ"));
        assert!(!Search::Either("tea","cup").matches("ਪਾਣੀ"));
        assert_eq!(Search::Both("tea","ਹਾਰ").ambiguity().map(|x|x.0), Some("ਹਾਰ"));
        assert!(Search::Exact("ਹਾਰ").ambiguity().is_none());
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
