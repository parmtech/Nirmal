// SPDX-License-Identifier: Apache-2.0
//! Deterministic formatter slice 1 (Phase E): whitespace
//! normalization only. CRLF/CR become LF, trailing
//! whitespace is removed, leading tabs expand to four
//! spaces, runs of blank lines collapse to at most two,
//! and the file ends with exactly one newline. Comments
//! and literal contents are preserved byte-for-byte apart
//! from trailing whitespace; no re-indentation or token
//! spacing is attempted yet. Idempotent by construction.
pub fn format_source(source: &str) -> String {
    if source.is_empty() {
        return String::new();
    }
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = String::with_capacity(normalized.len());
    let mut blank_run = 0usize;
    for line in normalized.split('\n') {
        let trimmed_end = line.trim_end_matches([' ', '\t']);
        if trimmed_end.is_empty() {
            blank_run += 1;
            if blank_run > 2 {
                continue;
            }
            out.push('\n');
            continue;
        }
        blank_run = 0;
        let mut rest = trimmed_end;
        while let Some(stripped) = rest.strip_prefix('\t') {
            out.push_str("    ");
            rest = stripped;
        }
        out.push_str(rest);
        out.push('\n');
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::format_source;

    #[test]
    fn normalizes_whitespace_idempotently() {
        let input = "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\r\n\tਵਾਪਸ 42;   \r\n}\r\n\r\n\r\n\r\n// ਅੰਤ";
        let once = format_source(input);
        assert_eq!(
            once,
            "ਕੰਮ ਮੁੱਖ() -> ਪੂਰਨ੩੨ {\n    ਵਾਪਸ 42;\n}\n\n\n// ਅੰਤ\n"
        );
        assert_eq!(format_source(&once), once);
    }

    #[test]
    fn preserves_literals_and_comments() {
        let input = "ਰੱਖ s = \"a  b\"; // ਟਿੱਪਣੀ  \n";
        assert_eq!(format_source(input), "ਰੱਖ s = \"a  b\"; // ਟਿੱਪਣੀ\n");
        assert_eq!(format_source(""), "");
        assert_eq!(format_source("\n\n\n"), "\n");
    }
}
