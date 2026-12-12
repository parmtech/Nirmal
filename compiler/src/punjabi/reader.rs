// SPDX-License-Identifier: Apache-2.0
//! One speaker, one immutable directory listing. No ambient filesystem access.
use super::{files, valid, FileRef, Intent, MAX_INPUT};
use std::io;
mod choice;
mod recall;
mod search;
use choice::Choice;
use recall::Recall;

#[derive(Debug, Eq, PartialEq)]
pub enum ReadReply {
    Listed,
    History,
    SearchResults(Vec<String>),
    RelatedResults(Vec<String>),
    SearchClarify { term: String, options: Vec<String> },
    NoEarlier,
    Content { path: String, text: String },
    Which,
    Confirm(String),
    Cancelled,
    NotFound,
    Prohibited,
    Unsupported,
    Reset,
}

#[derive(Clone, Copy)]
enum View {
    Catalog,
    Recent,
    Search,
}

#[derive(Clone, Copy)]
enum Pending {
    Select(View),
    Confirm {
        slot: usize,
        view: View,
        // A particular visit, not just its name. A, B, A has two visits to A.
        visit: Option<usize>,
    },
}

/// The caller supplies an immutable snapshot. Replace the whole session if
/// either the speaker or volume changes. Ordinals never refer to host paths.
pub struct ReadSession {
    entries: Vec<(String, bool)>,
    catalog: Vec<usize>,
    focus: Option<usize>,
    recent: Vec<usize>,
    matches: Vec<usize>,
    pending: Option<Pending>,
    deferred_search: Option<search::Deferred>,
    last_search: Option<search::Deferred>,
}

pub(super) fn answer(line: &str) -> Option<bool> {
    match line.to_ascii_lowercase().as_str() {
        "ਹਾਂ" | "ਹਾਂ ਜੀ" | "हाँ" | "हाँ जी" | "हां" | "हां जी" | "ਹਾਂਜੀ" | "haan" | "han" | "haan ji"
        | "ہاں" | "ہاں جی" | "yes" => Some(true),
        "ਨਹੀਂ"
        | "ਨਹੀਂ ਜੀ"
        | "नहीं"
        | "नहीं जी"
        | "ਨਾ"
        | "ਰਹਿਣ ਦਿਓ"
        | "ਰਹਿਣ ਦੇ"
        | "nahi"
        | "nahin"
        | "نہیں"
        | "no" => Some(false),
        _ => None,
    }
}

pub(super) fn unsafe_text(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
}

pub(super) fn path_ok(path: &str) -> bool {
    valid(path)
        && path.len() <= 64
        && !path.contains('"')
        && !unsafe_text(path)
        && path
            .split('/')
            .all(|s| !matches!(s, "" | "." | "..") && s.trim_matches(' ') == s)
}

pub(super) fn clean(line: &str) -> Option<&str> {
    if line.len() > MAX_INPUT || unsafe_text(line) {
        return None;
    }
    Some(
        line.trim()
            .trim_end_matches(['.', '।', '۔', '!'])
            .trim_end(),
    )
}

fn active_view(pending: Option<Pending>) -> View {
    match pending {
        Some(Pending::Select(view) | Pending::Confirm { view, .. }) => view,
        None => View::Catalog,
    }
}

impl ReadSession {
    /// Each item is a path and a directory flag, in guest LIST order.
    pub fn new(entries: Vec<(String, bool)>) -> io::Result<Self> {
        let mut catalog = Vec::new();
        if entries.len() > 16 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "too many entries",
            ));
        }
        for (i, (path, directory)) in entries.iter().enumerate() {
            if !path_ok(path)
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
                catalog.push(i);
            }
        }
        Ok(Self {
            entries,
            catalog,
            focus: None,
            recent: Vec::with_capacity(16),
            matches: Vec::new(),
            pending: None,
            deferred_search: None,
            last_search: None,
        })
    }

    pub fn entries(&self) -> &[(String, bool)] {
        &self.entries
    }

    // An edit may refer to the most recently confirmed file or a specific
    // file just offered for reading. A list alone never selects a target.
    pub(super) fn edit_focus(&self) -> Option<&str> {
        let index = match self.pending {
            Some(Pending::Confirm { slot, .. }) => slot,
            Some(Pending::Select(_)) => return None,
            None => self.focus?,
        };
        Some(&self.entries[index].0)
    }

    pub(super) fn clear_question(&mut self) {
        self.pending = None;
        self.deferred_search = None;
        self.last_search = None;
    }

    pub(super) fn mark_edited(&mut self, path: &str) {
        self.focus = self.index(path);
        self.matches.clear();
        self.last_search = None;
    }

    fn index(&self, path: &str) -> Option<usize> {
        self.entries.iter().position(|(p, d)| !d && p == path)
    }

    /// Most recent first. These are zero-based LIST slots, including the
    /// gaps for folders. No file text is retained in dialogue memory.
    pub fn history(&self) -> &[usize] {
        &self.recent
    }

    /// Recognize one explicit content-search request, scanning only the
    /// immutable visible file catalogue. The caller must provide a scan
    /// operation that does not update native read history. No file bodies
    /// are retained or returned. None means pass the line to turn().
    pub fn search(
        &mut self,
        line: &str,
        mut scan: impl FnMut(usize) -> io::Result<String>,
    ) -> io::Result<Option<ReadReply>> {
        let previous = self.deferred_search.take();
        let recipe = if let Some(query) = search::request(line) {
            search::Deferred::new(query)
        } else if let Some(previous) = previous {
            let Some(next) = previous.resolve(line) else { return Ok(None); };
            next
        } else if let Some(followup) = search::followup(line) {
            let next = self.last_search.take().and_then(|old| match followup {
                search::Followup::Repeat => Some(old),
                search::Followup::Replace { old: term, new, quoted } => old.replace(term, new, quoted),
            });
            let Some(next) = next else {
                self.clear_question();
                self.focus = None;
                self.matches.clear();
                return Ok(Some(ReadReply::Unsupported));
            };
            next
        } else {
            return Ok(None);
        };
        self.last_search = None;
        let query = recipe.view();
        self.pending = None;
        // A search never chooses a file for writing, even with one match.
        // Keep the visit history separate from the next edit target.
        self.focus = None;
        self.matches.clear();
        if let Some((term, options)) = query.ambiguity() {
            let reply = ReadReply::SearchClarify {
                term: term.to_owned(),
                options: options.iter().map(|s| (*s).to_owned()).collect(),
            };
            self.deferred_search = Some(recipe);
            return Ok(Some(reply));
        }
        let mut matches = Vec::new();
        for &slot in &self.catalog {
            let text = scan(slot)?;
            if text.len() > 128 || unsafe_text(&text) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid search text",
                ));
            }
            if query.matches(&text) {
                matches.push(slot);
            }
        }
        let names = matches
            .iter()
            .map(|&slot| self.entries[slot].0.clone())
            .collect();
        self.matches = matches;
        if !self.matches.is_empty() {
            self.pending = Some(Pending::Select(View::Search));
        }
        let reply = match query {
            search::Search::Exact(_) => ReadReply::SearchResults(names),
            _ => ReadReply::RelatedResults(names),
        };
        self.last_search = Some(recipe);
        Ok(Some(reply))
    }

    fn confirm(&mut self, slot: usize, view: View, visit: Option<usize>) -> ReadReply {
        self.pending = Some(Pending::Confirm { slot, view, visit });
        ReadReply::Confirm(self.entries[slot].0.clone())
    }

    fn choose(&mut self, choice: choice::Selection, pending: Option<Pending>) -> ReadReply {
        let view = active_view(pending);
        let items = match view {
            View::Catalog => &self.catalog,
            View::Recent => &self.recent,
            View::Search => &self.matches,
        };
        let named = matches!(choice.target, Choice::Named(_));
        let pos = match choice.target {
            Choice::Number(n) => Some(n),
            Choice::Last => items.len().checked_sub(1),
            Choice::Named(name) => self
                .index(&name)
                .and_then(|i| items.iter().position(|&s| s == i)),
        };
        let Some((pos, &slot)) = pos.and_then(|n| items.get(n).map(|s| (n, s))) else {
            return ReadReply::NotFound;
        };
        // Two different positions can refer to the very same file. A
        // correction cannot silently offer the rejected file again.
        if choice.corrected
            && (matches!(pending, Some(Pending::Confirm {slot: old, ..}) if old==slot)
                || choice
                    .excluded_number
                    .is_some_and(|n| items.get(n).is_none_or(|&s| s == slot)))
        {
            return ReadReply::Unsupported;
        }
        let unique_visit = !named || !items[pos + 1..].contains(&slot);
        let visit = (matches!(view, View::Recent) && unique_visit).then_some(pos);
        self.confirm(slot, view, visit)
    }

    fn recall(&mut self, request: Recall, pending: Option<Pending>) -> ReadReply {
        let visit = match request {
            Recall::List => {
                if !self.recent.is_empty() {
                    self.pending = Some(Pending::Select(View::Recent));
                }
                return ReadReply::History;
            }
            Recall::Again => 0,
            Recall::TwoBack => 2,
            Recall::Before => match pending {
                Some(Pending::Confirm { visit: Some(n), .. }) => n + 1,
                // A catalogue proposal has no unique point in time.
                Some(Pending::Confirm { visit: None, .. }) => return self.ask(),
                _ => 1,
            },
        };
        match self.recent.get(visit) {
            Some(&slot) => self.confirm(slot, active_view(pending), Some(visit)),
            None => ReadReply::NoEarlier,
        }
    }

    fn ask(&mut self) -> ReadReply {
        if self.catalog.is_empty() {
            return ReadReply::NotFound;
        }
        self.pending = Some(Pending::Select(View::Catalog));
        ReadReply::Which
    }

    fn fetch(
        &mut self,
        i: usize,
        read: impl FnOnce(usize) -> io::Result<String>,
    ) -> io::Result<ReadReply> {
        let text = read(i)?;
        if text.len() > 128 || unsafe_text(&text) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid file text",
            ));
        }
        self.focus = Some(i);
        let path = self.entries[i].0.clone();
        if self.recent.first() != Some(&i) {
            self.recent.truncate(15);
            self.recent.insert(0, i);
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
        self.deferred_search = None;
        let pending = self.pending.take();
        let Some(line) = clean(line) else {
            return Ok(Unsupported);
        };
        match line.to_ascii_lowercase().as_str() {
            "ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ"
            | "ਸਭ ਭੁੱਲ ਜਾ"
            | "ਸਾਰਾ ਕੁਝ ਭੁੱਲ ਜਾਓ"
            | "sab bhull ja"
            | "سب بھل جا"
            | "सब भुल जा"
            | "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਜਾ"
            | "/reset" => {
                self.focus = None;
                self.last_search = None;
                self.recent.clear();
                self.matches.clear();
                return Ok(Reset);
            }
            _ => {}
        }
        if let Some(yes) = answer(line) {
            return match (pending, yes) {
                (Some(Pending::Confirm { slot, .. }), true) => self.fetch(slot, read),
                (Some(_), false) => Ok(Cancelled),
                _ => Ok(Unsupported),
            };
        }
        if files::list_request(line) {
            if !self.catalog.is_empty() {
                self.pending = Some(Pending::Select(View::Catalog));
            }
            return Ok(Listed);
        }
        if let Some(request) = recall::parse(line, matches!(pending, Some(Pending::Confirm { .. })))
        {
            return Ok(self.recall(request, pending));
        }
        if let Some(choice) = choice::parse(line, pending.is_some()) {
            return Ok(self.choose(choice, pending));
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
        // "This one" can point to the path just displayed for approval.
        // Re-ask about it. A demonstrative is never itself consent.
        if let (FileRef::Current, Some(Pending::Confirm { slot, view, visit })) =
            (&reference, pending)
        {
            return Ok(self.confirm(slot, view, visit));
        }
        match reference {
            FileRef::Named(name) => match self.index(&name) {
                Some(i) if !indirect => self.fetch(i, read),
                Some(i) => Ok(self.confirm(i, View::Catalog, None)),
                None => Ok(NotFound),
            },
            FileRef::Current
                if self.focus.is_some() && self.focus != self.recent.first().copied() =>
            {
                Ok(self.confirm(self.focus.unwrap(), View::Catalog, None))
            }
            FileRef::Current if !self.recent.is_empty() => {
                Ok(self.confirm(self.recent[0], active_view(pending), Some(0)))
            }
            FileRef::Previous if self.recent.len() >= 2 => {
                Ok(self.confirm(self.recent[1], active_view(pending), Some(1)))
            }
            FileRef::Unspecified | FileRef::Current if self.catalog.len() == 1 => {
                Ok(self.confirm(self.catalog[0], View::Catalog, None))
            }
            _ => Ok(self.ask()),
        }
    }
}
