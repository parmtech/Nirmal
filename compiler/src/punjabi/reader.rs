// SPDX-License-Identifier: Apache-2.0
//! One speaker, one immutable directory listing. No ambient filesystem access.
use super::{files, valid, Context, FileRef, Intent, MAX_INPUT};
use std::io;

#[derive(Debug, Eq, PartialEq)]
pub enum ReadReply {
    Listed,
    Content { path: String, text: String },
    Which,
    Confirm(String),
    Cancelled,
    NotFound,
    Prohibited,
    Unsupported,
    Reset,
}

enum Pending {
    Select,
    Confirm(usize),
}

/// The caller supplies an immutable snapshot. Replace the whole session if
/// either the speaker or volume changes. Ordinals never refer to host paths.
pub struct ReadSession {
    entries: Vec<(String, bool)>,
    context: Context,
    pending: Option<Pending>,
}

// Number the files only, starting at 1, in their displayed order.
fn ordinal(answer: &str) -> Option<usize> {
    let number = match answer {
        "ਪਹਿਲੀ" | "ਪਹਿਲੀ ਵਾਲੀ" | "pehli wali" | "پہلی والی" => {
            1
        }
        "ਦੂਜੀ" | "ਦੂਜੀ ਵਾਲੀ" | "duji wali" | "دوجی والی" => 2,
        "ਤੀਜੀ" | "ਤੀਜੀ ਵਾਲੀ" | "teeji wali" | "تیجی والی" => 3,
        _ => {
            let digits = ["0123456789", "੦੧੨੩੪੫੬੭੮੯", "۰۱۲۳۴۵۶۷۸۹"]
                .into_iter()
                .find(|d| answer.chars().all(|c| d.contains(c)))?;
            if answer.starts_with(digits.chars().next()?) || answer.chars().count() > 2 {
                return None;
            }
            answer.chars().try_fold(0, |n, c| {
                Some(10 * n + digits.chars().position(|x| x == c)?)
            })?
        }
    };
    number.checked_sub(1)
}

impl ReadSession {
    /// Each item is a path and a directory flag, in guest LIST order.
    pub fn new(entries: Vec<(String, bool)>) -> io::Result<Self> {
        let mut context = Context::default();
        if entries.len() > 16 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "too many entries",
            ));
        }
        for (i, (path, directory)) in entries.iter().enumerate() {
            if !valid(path)
                || path.len() > 64
                || path.contains(['"', '\u{2028}', '\u{2029}'])
                || path
                    .split('/')
                    .any(|s| matches!(s, "" | "." | "..") || s.trim_matches(' ') != s)
                || entries[..i].iter().any(|(p, _)| p == path)
                || path
                    .rsplit_once('/')
                    .is_some_and(|(parent, _)| !entries.iter().any(|(p, d)| *d && p == parent))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid catalogue",
                ));
            }
            if !directory {
                context.files.push(path.clone());
            }
        }
        Ok(Self {
            entries,
            context,
            pending: None,
        })
    }

    pub fn entries(&self) -> &[(String, bool)] {
        &self.entries
    }

    fn index(&self, path: &str) -> Option<usize> {
        self.entries.iter().position(|(p, d)| !d && p == path)
    }

    fn confirm(&mut self, i: usize) -> ReadReply {
        self.pending = Some(Pending::Confirm(i));
        ReadReply::Confirm(self.entries[i].0.clone())
    }

    fn fetch(
        &mut self,
        i: usize,
        read: impl FnOnce(usize) -> io::Result<String>,
    ) -> io::Result<ReadReply> {
        let text = read(i)?;
        if text.len() > 128 || text.chars().any(char::is_control) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid file text",
            ));
        }
        let path = self.entries[i].0.clone();
        if self.context.focused_file.as_ref() != Some(&path) {
            self.context.previous_file = self.context.focused_file.replace(path.clone());
        }
        Ok(ReadReply::Content { path, text })
    }

    /// Consume one complete line and call read at most once with the original
    /// zero-based guest index. A clarification can never authorize a read.
    pub fn turn(
        &mut self,
        line: &str,
        read: impl FnOnce(usize) -> io::Result<String>,
    ) -> io::Result<ReadReply> {
        use ReadReply::*;
        let pending = self.pending.take();
        if line.len() > MAX_INPUT
            || line
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        {
            return Ok(Unsupported);
        }
        let line = line
            .trim()
            .trim_end_matches(['.', '।', '۔', '!'])
            .trim_end();
        let answer = line.to_ascii_lowercase();
        match answer.as_str() {
            "ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ" | "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਜਾ" | "/reset" =>
            {
                self.context.focused_file = None;
                self.context.previous_file = None;
                return Ok(Reset);
            }
            "ਹਾਂ" | "ਹਾਂ ਜੀ" | "ਹਾਂਜੀ" | "haan" | "han" | "haan ji" | "ہاں" | "ہاں جی" | "yes" =>
            {
                return match pending {
                    Some(Pending::Confirm(i)) => self.fetch(i, read),
                    _ => Ok(Unsupported),
                };
            }
            "ਨਹੀਂ" | "ਨਹੀਂ ਜੀ" | "ਨਾ" | "ਰਹਿਣ ਦਿਓ" | "ਰਹਿਣ ਦੇ" | "nahi" | "nahin" | "نہیں" | "no"
                if pending.is_some() =>
            {
                return Ok(Cancelled)
            }
            _ => {}
        }
        if let Some(Pending::Select) = pending {
            let key = line
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .filter(|s| !s.contains('"'))
                .or_else(|| {
                    self.context
                        .files
                        .get(ordinal(&answer)?)
                        .map(String::as_str)
                });
            if let Some(path) = key {
                return Ok(match self.index(path) {
                    Some(i) => self.confirm(i),
                    None => NotFound,
                });
            }
        }
        if files::list_request(line) {
            return Ok(Listed);
        }
        let without_mark = line.strip_suffix(['?', '؟']);
        let clause = without_mark.unwrap_or(line).trim_end();
        let Some((intent, reference, indirect)) = files::reader_request(clause) else {
            return Ok(Unsupported);
        };
        if without_mark.is_some() && !indirect {
            return Ok(Unsupported);
        }
        if intent == Intent::ProhibitDelete {
            return Ok(Prohibited);
        }
        let named = matches!(reference, FileRef::Named(_));
        match self.context.file(&reference).and_then(|p| self.index(&p)) {
            Some(i) if named && !indirect => self.fetch(i, read),
            Some(i) => Ok(self.confirm(i)),
            None if named || self.context.files.is_empty() => Ok(NotFound),
            None => {
                self.pending = Some(Pending::Select);
                Ok(Which)
            }
        }
    }
}
