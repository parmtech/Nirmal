// SPDX-License-Identifier: Apache-2.0
use super::*;
use std::collections::VecDeque;

/// A clarification applies to the very next turn only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clarification {
    Object,
    Claimant,
    File,
}

#[derive(Clone, Copy)]
enum Pending {
    Object(Clause),
    Claimant(Clause),
    File(Intent),
}

const HISTORY: usize = 16;

/// A caller owns one session per speaker. A new catalog or speaker starts
/// a fresh session, so old IDs can never silently acquire a new meaning.
pub struct Dialogue {
    context: Context,
    reports: VecDeque<Report>,
    pending: Option<Pending>,
    correctable: bool,
    asked_about: Option<Topic>,
}

impl Dialogue {
    pub fn new(context: Context) -> Self {
        Self {
            context,
            reports: VecDeque::new(),
            pending: None,
            correctable: false,
            asked_about: None,
        }
    }
    pub fn context(&self) -> &Context {
        &self.context
    }

    pub fn clarification(&self) -> Option<Clarification> {
        self.pending.map(|p| match p {
            Pending::Object(_) => Clarification::Object,
            Pending::Claimant(_) => Clarification::Claimant,
            Pending::File(_) => Clarification::File,
        })
    }

    pub fn reset(&mut self) {
        self.context.focused_file = None;
        self.context.previous_file = None;
        self.context.focused_object = None;
        self.reports.clear();
        self.pending = None;
        self.correctable = false;
        self.asked_about = None;
    }

    fn clarify(&mut self, p: Pending) -> Outcome {
        self.pending = Some(p);
        Outcome::Clarify
    }

    fn file(&mut self, intent: Intent, reference: FileRef) -> Outcome {
        let Some(id) = self.context.file(&reference) else {
            return self.clarify(Pending::File(intent));
        };
        // This tracks the last *mention* of a file, never an OS open result.
        if intent == Intent::Open && self.context.focused_file.as_ref() != Some(&id) {
            self.context.previous_file = self.context.focused_file.replace(id.clone());
        }
        Outcome::Resolved(intent, id)
    }

    fn record(&mut self, report: Report, correction: bool) -> Outcome {
        if correction {
            self.reports.pop_back();
        }
        if self.reports.len() == HISTORY {
            self.reports.pop_front();
        }
        self.reports.push_back(report.clone());
        self.correctable = true;
        let Report {
            object,
            claimant,
            positive,
            ..
        } = report;
        self.context.focused_object = Some(object.clone());
        if positive {
            Outcome::Claim { object, claimant }
        } else {
            Outcome::Denial { object, claimant }
        }
    }

    fn clause(&mut self, c: Clause, correction: bool) -> Outcome {
        let Some(object) = self.context.object(c.topic) else {
            if correction {
                return Outcome::Unsupported;
            }
            return self.clarify(Pending::Object(c));
        };
        let claimant = c.owner.and_then(|o| self.context.claimant(o));
        if c.mode != Mode::AskWho && claimant.is_none() {
            if correction {
                return Outcome::Unsupported;
            }
            return self.clarify(Pending::Claimant(c));
        }
        if matches!(c.mode, Mode::AskWho | Mode::Ask) {
            // Keep independent claims visible. A negative statement only
            // supersedes the corresponding claim, never another person's.
            let mut reports: Vec<Report> = Vec::new();
            for r in self.reports.iter().rev() {
                if r.object == object
                    && claimant.as_ref().is_none_or(|who| who == &r.claimant)
                    && !reports.iter().any(|newer| newer.claimant == r.claimant)
                {
                    reports.push(r.clone());
                }
            }
            // At the start of a conversation, “whose cup?” can be
            // answered by “mine”. The question asserts no ownership.
            if c.mode == Mode::AskWho && self.context.focused_object.is_none() {
                self.asked_about = c.topic;
            }
            return Outcome::Question {
                object,
                claimant,
                reports,
            };
        }
        let (Some(claimant), Some(speaker)) = (claimant, self.context.speaker.clone()) else {
            return Outcome::Unsupported;
        };
        self.record(
            Report {
                speaker,
                object,
                claimant,
                positive: c.mode == Mode::Assert,
            },
            correction,
        )
    }

    /// Handle a correction only immediately after a resolved statement.
    /// Fully resolve it before replacing anything in the history.
    fn correct(&mut self, words: &[&str]) -> Outcome {
        if let Some(topic) = claims::named_topic(words) {
            if let (Some(object), Some(mut latest)) = (
                self.context.object(Some(topic)),
                self.reports.back().cloned(),
            ) {
                latest.object = object;
                return self.record(latest, true);
            }
        } else if let Some(c) = claims::parse(words, false) {
            if matches!(c.mode, Mode::Assert | Mode::Deny) {
                return self.clause(c, true);
            }
        }
        Outcome::Unsupported
    }

    pub fn turn(&mut self, input: &str) -> Outcome {
        let pending = self.pending.take();
        let asked_about = self.asked_about.take();
        let correctable = std::mem::take(&mut self.correctable);
        if input.len() > MAX_INPUT
            || input
                .chars()
                .any(|c| (c.is_control() && c != '\t') || matches!(c, '\u{2028}' | '\u{2029}'))
        {
            return Outcome::Unsupported;
        }
        let line = input
            .trim()
            .trim_end_matches(['.', '।', '۔', '!'])
            .trim_end();
        let stem = line.strip_suffix(['?', '؟']);
        let question = stem.is_some();
        let text = stem.unwrap_or(line);
        if !question {
            if matches!(line, "ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ" | "ਪਿਛਲੀ ਗੱਲ ਭੁੱਲ ਜਾ" | "/reset")
            {
                self.reset();
                return Outcome::Reset;
            }
            if let Some(Pending::File(intent)) = pending {
                if let Some(name) = line.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
                    if !name.contains('"') && valid(name) {
                        return self.file(intent, FileRef::Named(name.to_owned()));
                    }
                }
            }
            if let Some((intent, reference)) = files::parse(line) {
                return self.file(intent, reference);
            }
        }
        // Only text outside quoted file data reaches this normalizer.
        let normalized = crate::normalize_name(text).to_ascii_lowercase();
        let words: Vec<_> = normalized.split_whitespace().collect();
        if !question {
            if let ["ਨਹੀਂ," | "ਨਹੀਂ" | "nahi," | "نہیں،", rest @ ..] = words.as_slice()
            {
                return if correctable {
                    self.correct(rest)
                } else {
                    Outcome::Unsupported
                };
            }
            match pending {
                Some(Pending::Object(mut c)) => {
                    if let Some(topic) = claims::named_topic(&words) {
                        c.topic = Some(topic);
                        return self.clause(c, false);
                    }
                }
                Some(Pending::Claimant(mut c)) => {
                    let owner = match words.as_slice() {
                        ["ਮੇਰਾ" | "ਮੇਰੀ" | "ਮੈਂ" | "mera" | "meri" | "میرا"] => {
                            Some(Owner::Personal)
                        }
                        ["ਸਾਡਾ" | "ਸਾਡੀ" | "ਅਸੀਂ" | "sada" | "ساڈا"] => {
                            Some(Owner::Group)
                        }
                        _ => match claims::parse(&words, false) {
                            Some(Clause {
                                topic: None,
                                owner: Some(o @ (Owner::Personal | Owner::Group)),
                                mode: Mode::Assert,
                            }) => Some(o),
                            _ => None,
                        },
                    };
                    if owner.is_some() {
                        c.owner = owner;
                        return self.clause(c, false);
                    }
                }
                _ => {}
            }
        }
        match claims::parse(&words, question) {
            Some(mut c) => {
                if c.topic.is_none() && matches!(c.mode, Mode::Assert | Mode::Deny) {
                    c.topic = asked_about;
                }
                self.clause(c, false)
            }
            None => Outcome::Unsupported,
        }
    }
}
