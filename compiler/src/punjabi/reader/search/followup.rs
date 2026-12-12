// SPDX-License-Identifier: Apache-2.0
//! Explicit reference to a previous completed search, never a file edit.
use super::valid_term;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Followup<'a> {
    Repeat,
    Replace { old: &'a str, new: &'a str, quoted: bool },
}

fn connector(words: &[&str]) -> bool {
    matches!(words,
        ["ਦੀ" | "ਦੇ" | "di" | "de" | "دی" | "دے" | "दी" | "दे",
         "ਥਾਂ" | "ਜਗ੍ਹਾ" | "ਜਗਾ" | "than" | "thaan" | "jagah" | "تھاں" | "جگہ" | "थां" | "जगह"] |
        ["with"] | ["ਨਾਲ"])
}

pub(crate) fn parse(line: &str) -> Option<Followup<'_>> {
    let line = super::super::clean(line)?;
    let lower = line.to_ascii_lowercase();
    let words: Vec<_> = lower.split_whitespace().collect();
    if matches!(words.as_slice(),
        ["ਓਹੀ" | "ਉਹੀ" | "ਓਹੋ" | "ohi" | "اوہی" | "ओही", "ਫੇਰ" | "ਫਿਰ" | "ਦੁਬਾਰਾ" | "fer" | "dubara" | "فیر" | "फेर",
         "ਲੱਭੋ" | "ਲੱਭ" | "labho" | "لبھو" | "लब्भो"] |
        ["ਪਿਛਲੀ" | "ਪਿੱਛਲੀ" | "pichli" | "پچھلی" | "पिछली", "ਖੋਜ" | "search" | "khoj" | "کھوج" | "खोज",
         "ਦੁਬਾਰਾ" | "ਫੇਰ" | "ਫਿਰ" | "dubara" | "fer" | "دوبارہ" | "फेर", "ਕਰੋ" | "ਕਰ" | "karo" | "کرو" | "करो"] |
        ["repeat", "search"] | ["repeat", "last", "search"] | ["search", "again"]) {
        return Some(Followup::Repeat);
    }
    // For quoted terms preserve every byte. Only the framing is normalized.
    if line.contains('"') {
        let mut parts = line.split('"');
        let prefix = parts.next()?;
        let old = parts.next()?;
        let middle = parts.next()?;
        let new = parts.next()?;
        let tail = parts.next()?;
        if parts.next().is_some() || !tail.trim().is_empty()
            || !prefix.ends_with(char::is_whitespace)
            || !middle.starts_with(char::is_whitespace)
            || !middle.ends_with(char::is_whitespace)
            || !valid_term(old) || !valid_term(new) { return None; }
        let prefix = prefix.trim().to_ascii_lowercase();
        let mid = middle.to_ascii_lowercase();
        let mid: Vec<_> = mid.split_whitespace().collect();
        if (matches!(prefix.as_str(),"ਹੁਣ" | "hun" | "ہن" | "हुन") && connector(&mid))
            || (prefix == "replace search" && mid == ["with"]) {
            return Some(Followup::Replace { old, new, quoted:true });
        }
        return None;
    }
    // A deliberately small shorthand: a single token for each term.
    // Additional clauses, quoted speech and question marks do not match.
    let original: Vec<_> = line.split_whitespace().collect();
    if let [prefix, old, a, b, new] = original.as_slice() {
        if matches!(prefix.to_ascii_lowercase().as_str(), "ਹੁਣ" | "hun" | "ہن" | "हुन")
            && connector(&[&a.to_ascii_lowercase(), &b.to_ascii_lowercase()])
            && valid_term(old) && valid_term(new)
            && !old.contains(['?', '؟', ',', '،', ';', ':', '!'])
            && !new.contains(['?', '؟', ',', '،', ';', ':', '!']) {
            return Some(Followup::Replace { old, new, quoted:false });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framing_is_complete_and_quoted_data_is_unchanged() {
        for phrase in ["ਉਹੀ ਫੇਰ ਲੱਭੋ","ਪਿਛਲੀ ਖੋਜ ਦੁਬਾਰਾ ਕਰੋ","ohi fer labho","اوہی فیر لبھو","ओही फेर लब्भो","REPEAT LAST SEARCH"] {
            assert_eq!(parse(phrase),Some(Followup::Repeat),"{phrase}");
        }
        for (phrase, old, new) in [
            ("ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ", "ਚਾਹ", "ਪਾਣੀ"),
            ("hun chai di thaan paani", "chai", "paani"),
            ("ہن چائے دی تھاں پانی", "چائے", "پانی"),
            ("हुन चाय दी थां पानी", "चाय", "पानी"),
            ("ہن چਾਹ دی تھاں ਪਾਣੀ", "چਾਹ", "ਪਾਣੀ"),
        ] {
            assert_eq!(parse(phrase),Some(Followup::Replace{old,new,quoted:false}),"{phrase}");
        }
        assert_eq!(parse(r#"replace search "A  B" with "x Y""#),Some(Followup::Replace{old:"A  B",new:"x Y",quoted:true}));
        for phrase in ["ਓਹੀ ਫੇਰ ਵਿਖਾ","ਉਹੀ ਫੇਰ ਲੱਭੋ?","ਉਹ ਕਹਿੰਦਾ ਉਹੀ ਫੇਰ ਲੱਭੋ","ਉਹੀ ਫੇਰ ਲੱਭੋ ਤੇ ਮਿਟਾ ਦੇ","ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ?", "ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ ਤੇ ਕੱਪ","ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ","ਹੁਣ ਨਾ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ",r#"replace search "A" with "B" and "C""#,r#"replace search"A" with "B""#,"repeat search\n","repeat search\0"] {
            assert_eq!(parse(phrase),None,"{phrase:?}");
        }
    }
}
