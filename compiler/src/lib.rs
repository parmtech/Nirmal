// SPDX-License-Identifier: Apache-2.0
//! Gurmukhi-first lexer. All byte offsets refer to the original UTF-8 input.
#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Word(String),
    Number(i128),
    /// IEEE-754 binary64 bit pattern of a float literal. The checker
    /// narrows it to ਦਸ਼ਮਲਵ੩੨ in context when the value is representable.
    Float(u64),
    Char(char),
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

// A float literal is digits '.' digits with an optional exponent, in one
// numeral script (ASCII or Gurmukhi). `raw` is the whole literal text.
fn float_literal(raw: &str, start: usize) -> Result<u64, String> {
    let local = !raw.as_bytes()[0].is_ascii();
    let mut ascii = String::with_capacity(raw.len());
    for c in raw.chars() {
        match digit(c) {
            Some((d, script)) => {
                if script != local {
                    return Err(format!(
                        "mixed numeral scripts at byte {start}। ਇੱਕੋ ਗਿਣਤੀ ਵਿੱਚ 0–9 ਤੇ ੦–੯ ਨਾ ਰਲਾਓ।"
                    ));
                }
                ascii.push(char::from_digit(d, 10).unwrap());
            }
            None => ascii.push(c),
        }
    }
    let value: f64 = ascii
        .parse()
        .map_err(|_| format!("invalid float literal at byte {start}"))?;
    if !value.is_finite() {
        return Err(format!("float literal out of range at byte {start}"));
    }
    Ok(value.to_bits())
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
        let kind = if c == '\'' {
            // ਅੱਖਰ literal: exactly one Unicode scalar. Surrogates and
            // values above U+10FFFF are rejected here (v0.3-14), including
            // in \u{...} escapes; a grapheme of several scalars is not
            // one ਅੱਖਰ.
            let scalar = match it.next() {
                Some((j, '\\')) => match it.next() {
                    Some((_, '\\')) => '\\',
                    Some((_, '\'')) => '\'',
                    Some((_, 'n')) => '\n',
                    Some((_, 'r')) => '\r',
                    Some((_, 't')) => '\t',
                    Some((_, '0')) => '\0',
                    Some((_, 'u')) => {
                        if !matches!(it.next(), Some((_, '{'))) {
                            return Err(format!("invalid char escape at byte {j}"));
                        }
                        let mut value = 0_u32;
                        let mut digits = 0;
                        loop {
                            match it.next() {
                                Some((_, '}')) if digits > 0 => break,
                                Some((_, h)) if h.is_ascii_hexdigit() && digits < 6 => {
                                    value = value * 16 + h.to_digit(16).unwrap();
                                    digits += 1;
                                }
                                _ => return Err(format!("invalid char escape at byte {j}")),
                            }
                        }
                        char::from_u32(value).ok_or_else(|| {
                            format!(
                                "U+{value:04X} is not a Unicode scalar (surrogates and values above U+10FFFF are rejected) at byte {j}"
                            )
                        })?
                    }
                    _ => return Err(format!("invalid char escape at byte {j}")),
                },
                Some((j, x)) if x.is_control() => {
                    return Err(format!("unescaped control in char literal at byte {j}"))
                }
                Some((_, '\'')) => return Err(format!("empty char literal at byte {i}")),
                Some((_, x)) => x,
                None => return Err(format!("unterminated char literal at byte {i}")),
            };
            match it.next() {
                Some((j, '\'')) => end = j + 1,
                _ => {
                    return Err(format!(
                        "char literal must hold exactly one Unicode scalar at byte {i}"
                    ))
                }
            }
            Kind::Char(scalar)
        } else if c == '"' {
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
                // Float literal: '.' must be followed by a digit of the
                // same script, then an optional exponent. A '.' not
                // followed by a digit is not part of the number.
                let fraction = raw.bytes().all(|b| b.is_ascii_digit() || b == b'_')
                    || raw.chars().all(|x| digit(x).is_some() || x == '_');
                let mut float_end = None;
                if fraction && !raw.starts_with("0x") && !raw.starts_with("0b") {
                    let mut look = it.clone();
                    if matches!(look.next(), Some((_, '.')))
                        && look.peek().is_some_and(|&(_, x)| digit(x).is_some())
                    {
                        let mut last = end;
                        it.next(); // '.'
                        while let Some(&(j, x)) = it.peek() {
                            if digit(x).is_none() && x != '_' {
                                break;
                            }
                            it.next();
                            last = j + x.len_utf8();
                        }
                        if matches!(it.peek(), Some(&(_, 'e' | 'E'))) {
                            let mut exp = it.clone();
                            exp.next();
                            if matches!(exp.peek(), Some(&(_, '+' | '-'))) {
                                exp.next();
                            }
                            if exp.peek().is_some_and(|&(_, x)| digit(x).is_some()) {
                                it.next(); // e/E
                                if matches!(it.peek(), Some(&(_, '+' | '-'))) {
                                    let (j, _) = it.next().unwrap();
                                    last = j + 1;
                                }
                                while let Some(&(j, x)) = it.peek() {
                                    if digit(x).is_none() {
                                        break;
                                    }
                                    it.next();
                                    last = j + x.len_utf8();
                                }
                            }
                        }
                        float_end = Some(last);
                    }
                }
                if let Some(last) = float_end {
                    end = last;
                    let text: String = s[i..end].chars().filter(|x| *x != '_').collect();
                    Kind::Float(float_literal(&text, i)?)
                } else {
                    Kind::Number(number(raw, i)?)
                }
            } else {
                if raw.chars().any(|x| x.is_ascii_alphabetic())
                    && raw.chars().any(|x| !x.is_ascii() && digit(x).is_none())
                {
                    return Err(format!("mixed identifier scripts at byte {i}"));
                }
                Kind::Word(normalize_name(raw))
            }
        } else if "(){}[]:;,+-*/%=!<>|&.^~ ".contains(c) && c != ' ' {
            if let Some(&(j, x)) = it.peek() {
                if matches!(
                    (c, x),
                    ('-', '>')
                        | ('=', '=')
                        | ('!', '=')
                        | ('<', '=')
                        | ('>', '=')
                        | ('<', '<')
                        | ('>', '>')
                        | ('&', '&')
                        | ('|', '|')
                        | (':', ':')
                        | ('=', '>')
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
    fn float_and_char_literals() {
        assert_eq!(lex("1.5").unwrap()[0].kind, Kind::Float(1.5_f64.to_bits()));
        assert_eq!(lex("੧.੫").unwrap()[0].kind, Kind::Float(1.5_f64.to_bits()));
        assert_eq!(
            lex("2.5e2").unwrap()[0].kind,
            Kind::Float(250.0_f64.to_bits())
        );
        assert_eq!(
            lex("1_000.25").unwrap()[0].kind,
            Kind::Float(1000.25_f64.to_bits())
        );
        for bad in ["1.੫", "੧.5", "1e400", "1.5e999"] {
            assert!(lex(bad).is_err(), "{bad}");
        }
        assert_eq!(lex("'ਅ'").unwrap()[0].kind, Kind::Char('ਅ'));
        assert_eq!(lex(r"'\u{0A05}'").unwrap()[0].kind, Kind::Char('ਅ'));
        assert_eq!(lex(r"'\n'").unwrap()[0].kind, Kind::Char('\n'));
        // v0.3-14: surrogates are not Unicode scalars.
        for bad in [
            r"'\u{D800}'",
            r"'\u{DFFF}'",
            r"'\u{110000}'",
            "''",
            "'ਅਬ'",
            "'ਅ",
            r"'\q'",
        ] {
            assert!(lex(bad).is_err(), "{bad}");
        }
        assert!(lex(r"'\u{D800}'")
            .unwrap_err()
            .contains("not a Unicode scalar"));
    }

    #[test]
    fn comments() {
        assert_eq!(lex("// ignored\n42").unwrap().len(), 1);
    }
}

pub mod check;
pub mod diagnostic;
pub mod fmt;
pub mod intent;
pub mod lint;
pub mod llvm;
pub mod lsp;
pub mod pkg;
pub mod modules;
pub mod parser;
