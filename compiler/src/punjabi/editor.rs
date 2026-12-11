// SPDX-License-Identifier: Apache-2.0
//! A single-speaker session on an isolated, writable K5 test copy.
//! Parsing and preview never submit a mutation to the guest.
use super::reader::{answer, clean, path_ok, unsafe_text, ReadReply, ReadSession};
use std::io;

mod grammar;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Edit {
    Create { path: String },
    Folder { path: String },
    Write { path: String, text: String },
    Copy { path: String, to: String },
    Move { path: String, to: String },
}

#[derive(Debug, Eq, PartialEq)]
pub enum EditError {
    BadPath,
    BadText,
    MissingFile,
    MissingParent,
    AlreadyExists,
    Full,
    NeedName,
    Refused,
}

#[derive(Debug, Eq, PartialEq)]
pub enum EditReply {
    Read(ReadReply),
    Preview(Edit),
    Applied(Edit),
    Cancelled,
    Rejected(EditError),
}

/// All methods must address the same private guest, with no other writer.
/// An I/O error ends this session. Discard the snapshot in that case.
pub trait EditBackend {
    fn read(&mut self, slot: usize) -> io::Result<String>;
    /// Read a catalogue entry without recording a visit.
    fn scan(&mut self, slot: usize) -> io::Result<String>;
    fn apply(&mut self, change: &Edit) -> io::Result<bool>;
    fn list(&mut self) -> io::Result<Vec<(String, bool)>>;
}

impl Edit {
    pub fn target(&self) -> &str {
        match self {
            Self::Create { path } | Self::Folder { path } | Self::Write { path, .. } => path,
            Self::Copy { to, .. } | Self::Move { to, .. } => to,
        }
    }

    fn source(&self) -> Option<&str> {
        match self {
            Self::Create { .. } | Self::Folder { .. } => None,
            Self::Write { path, .. } | Self::Copy { path, .. } | Self::Move { path, .. } => {
                Some(path)
            }
        }
    }

    fn check(&self, entries: &[(String, bool)]) -> Result<(), EditError> {
        use EditError::*;
        if let Some(path) = self.source() {
            if !path_ok(path) {
                return Err(BadPath);
            }
            if !entries.iter().any(|(p, d)| p == path && !d) {
                return Err(MissingFile);
            }
        }
        if let Self::Write { text, .. } = self {
            if text.len() > 128 || unsafe_text(text) {
                return Err(BadText);
            }
            return Ok(());
        }
        let target = self.target();
        if !path_ok(target) {
            return Err(BadPath);
        }
        if entries.iter().any(|(p, _)| p == target) {
            return Err(AlreadyExists);
        }
        if let Some((parent, _)) = target.rsplit_once('/') {
            if !entries.iter().any(|(p, d)| p == parent && *d) {
                return Err(MissingParent);
            }
        }
        if entries.len() >= 16 && !matches!(self, Self::Move { .. }) {
            return Err(Full);
        }
        Ok(())
    }

    // A correction changes just the value which was about to be written,
    // or the proposed new name. It always needs another explicit approval.
    fn corrected(&self, line: &str) -> Option<Self> {
        let (prefix, tail) = line.split_once('"')?;
        let value = tail.strip_suffix('"')?;
        if value.contains('"') || !prefix.ends_with(char::is_whitespace) {
            return None;
        }
        let lower = prefix.trim().to_ascii_lowercase();
        let words: Vec<_> = lower.split_whitespace().collect();
        let [neg, rest @ ..] = words.as_slice() else {
            return None;
        };
        if !matches!(*neg, "ਨਹੀਂ," | "ਨਹੀਂ" | "nahi," | "nahin," | "नहीं," | "نہیں،")
        {
            return None;
        }
        let mut next = self.clone();
        let field = match &mut next {
            Self::Write { text, .. }
                if matches!(rest, [] | ["ਲਿਖਤ" | "text" | "لکھت" | "लिखत"]) =>
            {
                text
            }
            Self::Create { path }
            | Self::Folder { path }
            | Self::Copy { to: path, .. }
            | Self::Move { to: path, .. }
                if matches!(rest, [] | ["ਨਾਂ" | "ਨਾਮ" | "naam" | "name" | "نام" | "नाम"]) =>
            {
                path
            }
            _ => return None,
        };
        if field == value {
            return None;
        }
        *field = value.into();
        Some(next)
    }
}

pub struct EditSession {
    reader: ReadSession,
    pending: Option<Edit>,
}

impl EditSession {
    pub fn new(entries: Vec<(String, bool)>) -> io::Result<Self> {
        Ok(Self {
            reader: ReadSession::new(entries)?,
            pending: None,
        })
    }

    pub fn reader(&self) -> &ReadSession {
        &self.reader
    }

    fn propose(&mut self, edit: Edit) -> EditReply {
        self.reader.clear_question();
        if let Err(e) = edit.check(self.reader.entries()) {
            return EditReply::Rejected(e);
        }
        self.pending = Some(edit.clone());
        EditReply::Preview(edit)
    }

    fn commit(&mut self, edit: Edit, store: &mut impl EditBackend) -> io::Result<EditReply> {
        if !store.apply(&edit)? {
            return Ok(EditReply::Rejected(EditError::Refused));
        }
        // A new entry may reuse a hole before an old ordinal. Validate the
        // full visible set, then adopt the order actually returned by LIST.
        if !matches!(edit, Edit::Write { .. }) {
            let mut expected = self.reader.entries().to_vec();
            if let Edit::Move { path, .. } = &edit {
                expected.retain(|(p, _)| p != path);
            }
            expected.push((
                edit.target().to_owned(),
                matches!(edit, Edit::Folder { .. }),
            ));
            let updated = ReadSession::new(store.list()?)?;
            if expected.len() != updated.entries().len()
                || !expected.iter().all(|x| updated.entries().contains(x))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unexpected catalogue after edit",
                ));
            }
            self.reader = updated;
        }
        self.reader.mark_edited(edit.target());
        Ok(EditReply::Applied(edit))
    }

    /// Only the immediately following complete answer may approve an edit.
    /// Input is never sent to the guest shell. Quoted data stays opaque.
    pub fn turn(&mut self, input: &str, store: &mut impl EditBackend) -> io::Result<EditReply> {
        let pending = self.pending.take();
        let Some(line) = clean(input) else {
            self.reader.clear_question();
            return Ok(EditReply::Read(ReadReply::Unsupported));
        };
        if let Some(proposed) = pending.as_ref() {
            match answer(line) {
                Some(true) => return self.commit(proposed.clone(), store),
                Some(false) => return Ok(EditReply::Cancelled),
                None => {}
            }
            if let Some(next) = proposed.corrected(line) {
                return Ok(self.propose(next));
            }
        }
        // A proposed new file doesn't exist yet. Do not silently substitute
        // the last file read if the user tries to edit it before approval.
        let focus = match &pending {
            Some(proposed) => proposed.source(),
            None => self.reader.edit_focus(),
        };
        // Quoted names must be nonempty. The empty source is reserved for
        // a well-formed proximal reference without an established target.
        if let Some(edit) = grammar::parse(line, Some(focus.unwrap_or_default())) {
            if edit.source() == Some("") {
                self.reader.clear_question();
                return Ok(EditReply::Rejected(EditError::NeedName));
            }
            return Ok(self.propose(edit));
        }
        let reply = match self.reader.search(input, |i| store.scan(i))? {
            Some(reply) => reply,
            None => self.reader.turn(input, |i| store.read(i))?,
        };
        Ok(EditReply::Read(reply))
    }
}
