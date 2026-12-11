// SPDX-License-Identifier: Apache-2.0
//! Recognize one proposed edit. Only quoted data can supply names and text.
use super::super::files;
use super::Edit;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Data(&'a str),
    File,
    Folder,
    NewFile,
    NewFolder,
    Name,
    CopyWord,
    EnglishCopy,
    This,
    Da,
    Di,
    De,
    Inside,
    Make,
    Write,
    Keep,
    Change,
    Do,
    Rename,
    Please,
    Ji,
}
use Token::*;

// A light verb can follow a stem but never an already inflected imperative.
fn stem(word: &str) -> Option<Token<'static>> {
    Some(match word {
        "ਬਣਾ" | "bna" | "bana" | "بنا" | "बणा" | "बना" => Make,
        "ਲਿਖ" | "likh" | "لکھ" | "लिख" => Write,
        "ਰੱਖ" | "ਰਖ" | "rakh" | "رکھ" | "रख" | "रक्ख" => Keep,
        "ਬਦਲ" | "badal" | "بدل" | "बदल" => Change,
        "ਕਰ" | "kar" | "کر" | "कर" => Do,
        _ => return None,
    })
}

fn ending(word: &str) -> bool {
    matches!(
        word,
        "ਦੇ" | "ਦਿਓ"
            | "ਦਿਉ"
            | "ਦੇਵੋ"
            | "ਦੇਈਂ"
            | "de"
            | "deo"
            | "deyo"
            | "diyo"
            | "دے"
            | "دیو"
            | "दे"
            | "दिओ"
            | "दियो"
    )
}

fn word(w: &str) -> Option<Token<'static>> {
    Some(match w {
        _ if files::file_noun(w) => File,
        "ਫੋਲਡਰ" | "ਫ਼ੋਲਡਰ" | "ਫ਼ੋਲਡਰ" | "folder" | "فولڈر" | "फोल्डर" | "फ़ोल्डर" => {
            Folder
        }
        "ਨਵੀਂ" | "navi" | "navin" | "نویں" | "नवीं" => NewFile,
        "ਨਵਾਂ" | "nava" | "nawan" | "نواں" | "नवां" => NewFolder,
        "ਨਾਂ" | "ਨਾਮ" | "naa" | "naam" | "ناں" | "نام" | "नां" | "नाम" => {
            Name
        }
        "copy" => EnglishCopy,
        "ਕਾਪੀ" | "ਨਕਲ" | "کاپی" | "نقل" | "कॉपी" | "कापी" => {
            CopyWord
        }
        "ਇਸ" | "ਇਹ" | "ਏਹ" | "is" | "eh" | "ایس" | "ایہ" | "इस" | "एह" => {
            This
        }
        "ਦਾ" | "da" | "دا" | "दा" => Da,
        "ਦੀ" | "di" | "دی" | "दी" => Di,
        "ਦੇ" | "de" | "دے" | "दे" => De,
        "ਵਿੱਚ" | "ਵਿਚ" | "ਅੰਦਰ" | "ਚ" | "'ਚ" | "’ਚ" | "vich" | "wich" | "andar" | "ch" | "وچ"
        | "اندر" | "विच" | "अंदर" => Inside,
        "ਬਣਾਓ" | "ਬਣਾਉ" | "ਬਣਾਈਂ" | "bnao" | "banao" | "بناؤ" | "बणाओ" | "बनाओ" | "create" => {
            Make
        }
        "ਲਿਖੋ" | "ਲਿਖੀਂ" | "likho" | "لکھو" | "लिखो" | "write" => {
            Write
        }
        "ਰੱਖੋ" | "ਰੱਖੀਂ" | "ਰਖੋ" | "rakho" | "رکھو" | "रखो" => {
            Keep
        }
        "ਬਦਲੋ" | "ਬਦਲੀਂ" | "badlo" | "بدلو" | "बदलो" => Change,
        "ਕਰੋ" | "ਕਰੀਂ" | "karo" | "کرو" | "करो" => Do,
        "rename" | "ਰੀਨੇਮ" | "रीनेम" => Rename,
        "ਜ਼ਰਾ" | "ਜਰਾ" | "ਜ਼ਰਾ" | "ਰਤਾ" | "zara" | "please" | "ذرا" | "ज़रा" => {
            Please
        }
        "ਜੀ" | "ji" | "جی" | "जी" => Ji,
        _ => return None,
    })
}

fn split(s: &str) -> (&str, &str) {
    let (head, rest) = s.split_at(s.find(char::is_whitespace).unwrap_or(s.len()));
    (head, rest.trim_start())
}

fn tokens(line: &str) -> Option<Vec<Token<'_>>> {
    if line
        .chars()
        .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
    {
        return None;
    }
    let mut rest = line.trim();
    let mut result = Vec::new();
    while !rest.is_empty() {
        if let Some(start) = rest.strip_prefix('"') {
            let (data, after) = start.split_once('"')?;
            if !after.is_empty() && !after.starts_with(char::is_whitespace) {
                return None;
            }
            result.push(Data(data));
            rest = after.trim_start();
            continue;
        }
        let (raw, after) = split(rest);
        rest = after;
        let w = raw.to_ascii_lowercase();
        if let Some(verb) = stem(&w) {
            let (aux, tail) = split(rest);
            if ending(&aux.to_ascii_lowercase()) {
                rest = tail;
            }
            result.push(verb);
            continue;
        }
        // Fused possessives have the same grammar as ਇਸ ਦਾ, ਇਸ ਦੀ, ਇਸ ਦੇ.
        match w.as_str() {
            "ਇਹਦਾ" | "ਏਹਦਾ" | "ਇਸਦਾ" | "ehda" | "ایہدا" | "एहदा" => {
                result.extend([This, Da])
            }
            "ਇਹਦੀ" | "ਏਹਦੀ" | "ਇਸਦੀ" | "ehdi" | "ایہدی" | "एहदी" => {
                result.extend([This, Di])
            }
            "ਇਹਦੇ" | "ਏਹਦੇ" | "ਇਸਦੇ" | "ehde" | "ihde" | "ایہدے" | "एहदे" => {
                result.extend([This, De])
            }
            "ਕਿਰਪਾ" | "किरपा" => {
                let (aux, tail) = split(rest);
                if !matches!(aux, "ਕਰਕੇ" | "करके") {
                    return None;
                }
                rest = tail;
                result.push(Please);
            }
            _ => result.push(word(&w)?),
        }
    }
    Some(result)
}

fn key(path: &str) -> Option<String> {
    (!path.trim().is_empty()).then(|| path.to_owned())
}

pub(super) fn parse(line: &str, focus: Option<&str>) -> Option<Edit> {
    let tokens = tokens(line)?;
    let words = tokens.strip_prefix(&[Please]).unwrap_or(&tokens);
    let words = words.strip_suffix(&[Ji]).unwrap_or(words);
    // Command-first forms always name the source. Only the explicit
    // proximal construction below may refer to the current item.
    Some(match words {
        [Make, Data(path)]
        | [File, Make, Data(path)]
        | [Make, File, Data(path)]
        | [File, Data(path), Make]
        | [NewFile, File, Data(path), Make]
        | [Data(path), Name, Di, File, Make]
        | [Data(path), Name, Di, NewFile, File, Make]
        | [Data(path), File, Make] => Edit::Create { path: key(path)? },
        [Folder, Make, Data(path)]
        | [Make, Folder, Data(path)]
        | [Folder, Data(path), Make]
        | [NewFolder, Folder, Data(path), Make]
        | [Data(path), Name, Da, Folder, Make]
        | [Data(path), Name, Da, NewFolder, Folder, Make]
        | [Data(path), Folder, Make] => Edit::Folder { path: key(path)? },
        [Write, Data(path), Data(text)] => Edit::Write {
            path: key(path)?,
            text: (*text).to_owned(),
        },
        [CopyWord | EnglishCopy, Do, Data(path), Data(to)]
        | [EnglishCopy, Data(path), Data(to)] => Edit::Copy {
            path: key(path)?,
            to: key(to)?,
        },
        [Name, Change, Data(path), Data(to)] | [Rename, Data(path), Data(to)] => Edit::Move {
            path: key(path)?,
            to: key(to)?,
        },
        _ => {
            let (path, action) = match words {
                [Data(path), tail @ ..] | [File, Data(path), tail @ ..] => (key(path)?, tail),
                [This, File, tail @ ..] | [This, tail @ ..] => (focus?.to_owned(), tail),
                _ => return None,
            };
            match action {
                [Inside, Data(text), Write]
                | [De, Inside, Data(text), Write]
                | [Inside, Write, Data(text)] => Edit::Write {
                    path,
                    text: (*text).to_owned(),
                },
                [Di, CopyWord | EnglishCopy, Data(to), Make]
                | [Di, Data(to), Name, Di, CopyWord | EnglishCopy, Make] => {
                    Edit::Copy { path, to: key(to)? }
                }
                [Da, Name, Data(to), Keep] | [Da, Name, Change, Data(to)] => {
                    Edit::Move { path, to: key(to)? }
                }
                _ => return None,
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{parse, Edit};

    fn check(lines: &[&str], focus: Option<&str>, expected: Edit) {
        for line in lines {
            assert_eq!(parse(line, focus).as_ref(), Some(&expected), "{line}");
        }
    }

    #[test]
    fn creation_preserves_name_and_distinguishes_folder_from_file() {
        check(
            &[
                r#"ਫੋਲਡਰ "ਘਰ" ਬਣਾਓ"#,
                r#""ਘਰ" ਨਾਂ ਦਾ ਫੋਲਡਰ ਬਣਾ ਦੇ"#,
                r#"ਫੋਲਡਰ ਬਣਾਓ "ਘਰ""#,
                r#"किरपा करके फोल्डर "ਘਰ" बणा दे जी"#,
                r#"فولڈر "ਘਰ" بنا دے"#,
            ],
            None,
            Edit::Folder {
                path: "ਘਰ".into()
            },
        );
        check(
            &[r#""ਘਰ/ਚਿੱਠੀ" ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਬਣਾ ਦੇ"#, r#"ਬਣਾਓ "ਘਰ/ਚਿੱਠੀ""#],
            None,
            Edit::Create {
                path: "ਘਰ/ਚਿੱਠੀ".into(),
            },
        );
        check(
            &[r#"ਫਾਈਲ ਬਣਾਓ "ਨਵੀਂ""#, r#"ਫ਼ਾਈਲ "ਨਵੀਂ" ਬਣਾਓ"#],
            None,
            Edit::Create {
                path: "ਨਵੀਂ".into()
            },
        );
        check(
            &[r#"file "A" bna de"#, r#"ZARA FILE "A" BANA DE JI"#],
            Some("B"),
            Edit::Create { path: "A".into() },
        );
    }

    #[test]
    fn writing_preserves_data_and_ignores_unrelated_focus() {
        check(
            &[
                r#""ਅ" ਵਿੱਚ "x" ਲਿਖੋ"#,
                r#"ਲਿਖੋ "ਅ" "x""#,
                r#"ਫਾਈਲ "ਅ" 'ਚ "x" ਲਿਖੀਂ"#,
            ],
            Some("other"),
            Edit::Write {
                path: "ਅ".into(),
                text: "x".into(),
            },
        );
        check(
            &[
                r#"ਇਸ ਵਿੱਚ "x" ਲਿਖੋ"#,
                r#"ehde vich "x" likh de"#,
                r#"ایہدے وچ "x" لکھ دے"#,
                r#"एहदे विच "x" लिख दे"#,
            ],
            Some("A  B"),
            Edit::Write {
                path: "A  B".into(),
                text: "x".into(),
            },
        );
        for text in [
            "ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ",
            "",
            "   ",
            "  De  ਫ਼ ਫ਼  ",
            "ਮਿਟਾ ਦੇ? copy ਤੇ ਲਿਖੋ!",
        ] {
            let line = format!("ਇਹਦੇ ਵਿੱਚ \"{text}\" ਲਿਖ ਦੇ");
            check(
                &[&line],
                Some("ਅ"),
                Edit::Write {
                    path: "ਅ".into(),
                    text: text.into(),
                },
            );
        }
    }

    #[test]
    fn destination_never_defaults_to_focus() {
        check(
            &[
                r#""ਅ" ਦੀ ਕਾਪੀ "ਬ" ਬਣਾ ਦੇ"#,
                r#"ਇਹਦੀ ਕਾਪੀ "ਬ" ਬਣਾ ਦੇ"#,
                r#"ਕਾਪੀ ਕਰੋ "ਅ" "ਬ""#,
                r#"copy "ਅ" "ਬ""#,
                r#"is di copy "ਬ" bana de"#,
            ],
            Some("ਅ"),
            Edit::Copy {
                path: "ਅ".into(),
                to: "ਬ".into(),
            },
        );
        check(
            &[
                r#""ਅ" ਦਾ ਨਾਂ "ਬ" ਰੱਖ ਦੇ"#,
                r#"ਇਹਦਾ ਨਾਂ "ਬ" ਰੱਖ ਦੇ"#,
                r#"ਨਾਂ ਬਦਲੋ "ਅ" "ਬ""#,
                r#"ehda naam "ਬ" rakh de"#,
            ],
            Some("ਅ"),
            Edit::Move {
                path: "ਅ".into(),
                to: "ਬ".into(),
            },
        );
    }

    #[test]
    fn requires_explicit_source_and_a_complete_positive_clause() {
        for line in [
            r#"ਇਹਦਾ ਨਾਂ "ਬ" ਰੱਖ ਦੇ"#,
            r#"ਇਹਦੀ ਕਾਪੀ "ਬ" ਬਣਾ ਦੇ"#,
            r#"ਇਸ ਵਿੱਚ "x" ਲਿਖੋ"#,
        ] {
            assert_eq!(parse(line, None), None, "{line}");
        }
        for line in [
            r#"ਉਹਦਾ ਨਾਂ "ਬ" ਰੱਖ ਦੇ"#,
            r#"ਉਹਦੇ ਵਿੱਚ "x" ਲਿਖੋ"#,
            r#"ਵਿੱਚ "x" ਲਿਖ ਦੇ"#,
            r#"ਫਾਈਲ "ਅ" ਨਾ ਬਣਾਓ"#,
            r#"ਫਾਈਲ "ਅ" ਬਣਾਓ?"#,
            r#"فائل "ਅ" بناؤ؟"#,
            r#"ਕਹਿੰਦਾ ਫਾਈਲ "ਅ" ਬਣਾਓ"#,
            r#"ਫਾਈਲ "ਅ" ਬਣਾਉਣੀ ਹੈ"#,
            r#"ਫਾਈਲ "ਅ" ਬਣਾਈ"#,
            r#"ਬਣਾਓ "ਅ" ਤੇ ਬਣਾਓ "ਬ""#,
            r#"ਲਿਖੋ "ਅ" "x" ਮਿਟਾ ਦੇ"#,
            r#"ਬਣਾਓ "ਅ" "ਬ""#,
            r#"ਲਿਖੋ ਅ "x""#,
            r#"ਲਿਖੋ "ਅ" x"#,
            r#"ਲਿਖੋ "ਅ""x""#,
            r#"ਲਿਖੋ"ਅ" "x""#,
            r#"ਫ਼ਾਈਲ "ਅ"ਬਣਾਓ"#,
            r#"ਬਣਾਓ "ਅ"#,
            r#"ਬਣਾਓ """#,
            r#"copy "ਅ" """#,
            r#""ਫਾਈਲ ਬਣਾਓ""#,
            r#"copy "ਅ""#,
            r#"ਕਾਪੀ "ਅ" "ਬ""#,
            r#"ਨਾਂ ਬਦਲੋ "ਅ""#,
            "ਬਣਾਓ \"a\nb\"",
            "ਲਿਖੋ \"ਅ\" \"x\u{2028}y\"",
            "ਲਿਖੋ\t\"ਅ\" \"x\"",
        ] {
            assert_eq!(parse(line, Some("A")), None, "{line}");
        }
    }
}
