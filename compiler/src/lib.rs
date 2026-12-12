// SPDX-License-Identifier: Apache-2.0
//! Gurmukhi-first lexer. All byte offsets refer to the original UTF-8 input.
#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Word(String),
    Number(i128),
    Symbol(String),
    Text(String),
}
#[derive(Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    pub start: usize,
    pub end: usize,
}
fn digit(c: char) -> Option<(u32, bool)> {
    if c.is_ascii_digit() {
        Some((c as u32 - 48, false))
    } else if ('੦'..='੯').contains(&c) {
        Some((c as u32 - 0xA66, true))
    } else {
        None
    }
}
fn start(c: char) -> bool {
    c == '_'
        || c.is_ascii_alphabetic()
        || (('\u{0a05}'..='\u{0a39}').contains(&c)
            || ('\u{0a59}'..='\u{0a5e}').contains(&c)
            || ('\u{0a72}'..='\u{0a74}').contains(&c))
            && c.is_alphabetic()
}
fn cont(c: char) -> bool {
    start(c)
        || digit(c).is_some()
        || matches!(c,'\u{0a01}'..='\u{0a03}'|'\u{0a3c}'|'\u{0a3e}'..='\u{0a42}'|'\u{0a47}'..='\u{0a48}'|'\u{0a4b}'..='\u{0a4d}'|'\u{0a70}'..='\u{0a71}')
}
// Only these six characters decompose in the supported alphabet. They are
// composition exclusions. The only nonzero combining classes are 7 and 9.
pub fn normalize_name(raw: &str) -> String {
    let mut result = String::with_capacity(raw.len());
    let mut viramas = 0;
    for c in raw.chars() {
        if c == '\u{0a4d}' {
            viramas += 1;
            continue;
        }
        if c != '\u{0a3c}' {
            result.extend(std::iter::repeat_n('\u{0a4d}', viramas));
            viramas = 0;
        }
        match c {
            'ਲ਼' => result.push_str("ਲ਼"),
            'ਸ਼' => result.push_str("ਸ਼"),
            'ਖ਼' => result.push_str("ਖ਼"),
            'ਗ਼' => result.push_str("ਗ਼"),
            'ਜ਼' => result.push_str("ਜ਼"),
            'ਫ਼' => result.push_str("ਫ਼"),
            _ => result.push(c),
        }
    }
    result.extend(std::iter::repeat_n('\u{0a4d}', viramas));
    result
}

// The input is one maximal identifier-like run starting with a digit.
// Reject the entire malformed run so 0b102 cannot be lexed as two numbers.
fn number(raw: &str, start: usize) -> Result<i128, String> {
    let (radix, offset) = if raw.starts_with("0x") {
        (16, 2)
    } else if raw.starts_with("0b") {
        (2, 2)
    } else {
        (10, 0)
    };
    let local = !raw.as_bytes()[0].is_ascii();
    let mut last_digit = false;
    let mut n = 0_i128;
    for (i, c) in raw[offset..].char_indices() {
        let position = start + offset + i;
        if c == '_' && last_digit {
            last_digit = false;
            continue;
        }
        let d = match digit(c) {
            Some((_, script)) if script != local => {
                return Err(format!(
                    "mixed numeral scripts at byte {position}। ਇੱਕੋ ਗਿਣਤੀ ਵਿੱਚ 0–9 ਤੇ ੦–੯ ਨਾ ਰਲਾਓ।"
                ));
            }
            Some((d, _)) if d < radix => d,
            _ if radix == 16 && c.is_ascii_hexdigit() => c.to_digit(16).unwrap(),
            _ => return Err(format!("invalid base-{radix} literal at byte {position}")),
        };
        n = n
            .checked_mul(i128::from(radix))
            .and_then(|n| n.checked_add(i128::from(d)))
            // The widest integer type is 64-bit, so no literal magnitude
            // above u64::MAX can ever be in range.
            .filter(|n| *n <= i128::from(u64::MAX))
            .ok_or_else(|| format!("literal too large at byte {start}"))?;
        last_digit = true;
    }
    if !last_digit {
        return Err(format!("expected a digit at byte {}", start + raw.len()));
    }
    Ok(n)
}

pub fn lex(s: &str) -> Result<Vec<Token>, String> {
    let mut it = s.char_indices().peekable();
    let mut out = Vec::new();
    while let Some((i, c)) = it.next() {
        if c.is_ascii_whitespace() {
            continue;
        }
        let mut end = i + c.len_utf8();
        if c == '/' && it.peek().is_some_and(|&(_, x)| x == '/') {
            for (_, x) in it.by_ref() {
                if matches!(x, '\r' | '\n') {
                    break;
                }
            }
            continue;
        }
        if c == '/' && it.peek().is_some_and(|&(_, x)| x == '*') {
            it.next();
            loop {
                match it.next() {
                    Some((_, '*')) if it.peek().is_some_and(|&(_, x)| x == '/') => {
                        it.next();
                        break;
                    }
                    Some(_) => (),
                    None => return Err(format!("unterminated comment at byte {i}")),
                }
            }
            continue;
        }
        let kind = if c == '"' {
            // Literal data keeps its original spelling, including any
            // combining marks. Only identifiers use normalize_name.
            let mut text = String::new();
            loop {
                match it.next() {
                    Some((j, '"')) => {
                        end = j + 1;
                        break;
                    }
                    Some((j, '\\')) => text.push(match it.next() {
                        Some((_, '\\')) => '\\',
                        Some((_, '"')) => '"',
                        Some((_, 'n')) => '\n',
                        Some((_, 'r')) => '\r',
                        Some((_, 't')) => '\t',
                        _ => return Err(format!("invalid text escape at byte {j}")),
                    }),
                    Some((j, x)) if x.is_control() => {
                        return Err(format!("unescaped control in text at byte {j}"))
                    }
                    Some((_, x)) => text.push(x),
                    None => return Err(format!("unterminated text at byte {i}")),
                }
            }
            Kind::Text(text)
        } else if start(c) || digit(c).is_some() {
            while let Some(&(j, x)) = it.peek() {
                if !cont(x) {
                    break;
                }
                it.next();
                end = j + x.len_utf8();
            }
            let raw = &s[i..end];
            if digit(c).is_some() {
                Kind::Number(number(raw, i)?)
            } else {
                if raw.chars().any(|x| x.is_ascii_alphabetic())
                    && raw.chars().any(|x| !x.is_ascii() && digit(x).is_none())
                {
                    return Err(format!("mixed identifier scripts at byte {i}"));
                }
                Kind::Word(normalize_name(raw))
            }
        } else if "(){}[]:;,+-*/%=!<>|&".contains(c) {
            if let Some(&(j, x)) = it.peek() {
                if matches!(
                    (c, x),
                    ('-', '>')
                        | ('=', '=')
                        | ('!', '=')
                        | ('<', '=')
                        | ('>', '=')
                        | ('&', '&')
                        | ('|', '|')
                        | (':', ':')
                ) {
                    it.next();
                    end = j + x.len_utf8();
                }
            }
            Kind::Symbol(s[i..end].to_owned())
        } else {
            return Err(format!("unsupported character at byte {i}"));
        };
        out.push(Token {
            kind,
            start: i,
            end,
        });
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_escapes_and_verbatim_spans() {
        let raw = r#""ਖ਼ ਖ਼ // /*\"\\\t\r\n"ਅ"#;
        let tokens = lex(raw).unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, Kind::Text("ਖ਼ ਖ਼ // /*\"\\\t\r\n".into()));
        assert_eq!(tokens[0].start, 0);
        assert_eq!(tokens[0].end, raw.len() - 'ਅ'.len_utf8());
        assert_eq!(tokens[1].start, tokens[0].end);
        for bad in [
            "\"a",
            "\"a\\",
            r#""\q""#,
            "\"\n\"",
            "\"\r\"",
            "\"\t\"",
            "\"\0\"",
            "\"\u{85}\"",
        ] {
            assert!(lex(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            lex(r#""ਅ\q""#).unwrap_err(),
            "invalid text escape at byte 4"
        );
    }

    #[test]
    fn gurmukhi_regressions() {
        for word in ["ਜੋੜ", "ਨਹੀਂਤਾਂ", "ੳ", "ੲ", "ਅ", "ਕੁੱਲ", "ਸੁਰੱਖਿਅਤਵੰਡ", "ਪੂਰਨ੩੨"]
        {
            assert_eq!(
                lex(word).unwrap(),
                vec![Token {
                    kind: Kind::Word(word.into()),
                    start: 0,
                    end: word.len()
                }]
            );
        }
        for bad in ["ਂ", "ਿ", "aਕ", "ਕa", "ਕ\u{200d}ਮ", "ਕ\u{202e}"] {
            assert!(lex(bad).is_err(), "{bad:?}");
        }
    }
    #[test]
    fn canonical_spellings_keep_source_spans() {
        for (a, b) in [
            ("ਲ਼", "ਲ਼"),
            ("ਸ਼", "ਸ਼"),
            ("ਖ਼", "ਖ਼"),
            ("ਗ਼", "ਗ਼"),
            ("ਜ਼", "ਜ਼"),
            ("ਫ਼", "ਫ਼"),
            ("ਕ਼੍", "ਕ਼੍"),
        ] {
            let t = lex(a).unwrap();
            assert_eq!(t[0].kind, lex(b).unwrap()[0].kind);
            assert_eq!(t[0].end, a.len());
        }
    }
    #[test]
    fn numeral_formats() {
        for raw in ["0x2A", "0x2_a", "0b10_1010", "੪_੨", "4_2"] {
            assert_eq!(lex(raw).unwrap()[0].kind, Kind::Number(42));
        }
        for raw in [
            "0x", "0b", "0b2", "0x_2", "0x੪", "00_", "0__1", "੨_1", "1f", "0b01x",
        ] {
            assert!(lex(raw).is_err(), "{raw}");
        }
    }
    #[test]
    fn block_comments() {
        let raw = "/* ੧ */ /**/ ੨ // ਅ\r3";
        let t = lex(raw).unwrap();
        assert_eq!(t.len(), 2);
        assert_eq!(&raw[t[0].start..t[0].end], "੨");
        assert!(lex("/*/").is_err());
    }
    #[test]
    fn punjabi() {
        let t = lex("ਕੰਮ ਜੋੜ(ਅ: ਪੂਰਨ੩੨)").unwrap();
        assert_eq!(t[0].kind, Kind::Word("ਕੰਮ".into()));
        assert_eq!(t[6].kind, Kind::Symbol(")".into()));
    }
    #[test]
    fn digits() {
        assert_eq!(
            lex("42 ੪੨")
                .unwrap()
                .iter()
                .map(|t| &t.kind)
                .collect::<Vec<_>>(),
            vec![&Kind::Number(42), &Kind::Number(42)]
        );
    }
    #[test]
    fn mixed() {
        assert!(lex("4੨").is_err());
    }
    #[test]
    fn invisible() {
        assert!(lex("ਕੰਮ\u{200b}").is_err());
    }
    #[test]
    fn operators() {
        assert_eq!(lex("-> <= &&").unwrap().len(), 3);
    }
    #[test]
    fn overflow() {
        assert!(lex("999999999999999999999999").is_err());
    }
    #[test]
    fn spans() {
        let t = lex("ਕੰਮ 42").unwrap();
        assert_eq!(&"ਕੰਮ 42"[t[0].start..t[0].end], "ਕੰਮ");
    }
    #[test]
    fn comments() {
        assert_eq!(lex("// ignored\n42").unwrap().len(), 1);
    }
}

pub mod check;
pub mod llvm;
pub mod parser;
