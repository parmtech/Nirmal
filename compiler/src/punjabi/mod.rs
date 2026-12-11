// SPDX-License-Identifier: Apache-2.0
//! Small offline Punjabi dialogue interpreter. Hosts supply the entity IDs.
//! Dialogue is descriptive. ReadSession gates a caller-supplied read callback.
mod claims;
mod editor;
mod files;
mod reader;
mod session;

pub use editor::{Edit, EditBackend, EditError, EditReply, EditSession};
pub use reader::{ReadReply, ReadSession};
pub use session::{Clarification, Dialogue};
pub const MAX_INPUT: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Open,
    ProhibitDelete,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claimant {
    Speaker(String),
    Group(String),
    Other(String),
}

/// Latest remembered statement about one claimant, attributed to its speaker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub speaker: String,
    pub object: String,
    pub claimant: Claimant,
    pub positive: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Resolved(Intent, String),
    Claim {
        object: String,
        claimant: Claimant,
    },
    Denial {
        object: String,
        claimant: Claimant,
    },
    Question {
        object: String,
        claimant: Option<Claimant>,
        reports: Vec<Report>,
    },
    Clarify,
    Unsupported,
    Reset,
}

/// Trusted host view for one speaker. IDs are opaque and byte-exact.
/// Bind nouns to catalog IDs explicitly. Never infer a type from an ID.
#[derive(Debug, Clone, Default)]
pub struct Context {
    pub files: Vec<String>,
    pub objects: Vec<String>,
    pub focused_file: Option<String>,
    pub previous_file: Option<String>,
    pub focused_object: Option<String>,
    pub cup: Option<String>,
    pub tea: Option<String>,
    pub speaker: Option<String>,
    pub group: Option<String>,
    pub das_is_self: bool,
    pub other_das: Option<String>,
    pub own_refers_to_group: Option<bool>,
    pub our_refers_to_speaker: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Cup,
    Tea,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    Personal,
    Group,
    Own,
    Das,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Assert,
    Deny,
    Ask,
    AskWho,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Clause {
    topic: Option<Topic>,
    owner: Option<Owner>,
    mode: Mode,
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum FileRef {
    Current,
    Previous,
    Unspecified,
    Named(String),
}

fn valid(id: &str) -> bool {
    !id.trim().is_empty() && !id.chars().any(char::is_control)
}

fn unique(catalog: &[String], selected: Option<&str>) -> Option<String> {
    match selected {
        Some(id) if valid(id) && catalog.iter().filter(|v| v.as_str() == id).count() == 1 => {
            Some(id.to_owned())
        }
        None => match catalog {
            [id] if valid(id) => Some(id.clone()),
            _ => None,
        },
        _ => None,
    }
}

impl Context {
    fn file(&self, reference: &FileRef) -> Option<String> {
        let id = match reference {
            FileRef::Current => self.focused_file.as_deref(),
            FileRef::Previous => Some(self.previous_file.as_deref()?),
            FileRef::Unspecified => None,
            FileRef::Named(name) => Some(name.as_str()),
        };
        unique(&self.files, id)
    }

    fn object(&self, topic: Option<Topic>) -> Option<String> {
        let id = match topic {
            Some(_) if self.cup == self.tea => return None,
            Some(Topic::Cup) => Some(self.cup.as_deref()?),
            Some(Topic::Tea) => Some(self.tea.as_deref()?),
            None => self.focused_object.as_deref(),
        };
        unique(&self.objects, id)
    }

    fn claimant(&self, word: Owner) -> Option<Claimant> {
        let speaker = self.speaker.as_ref().filter(|s| valid(s))?;
        let group = || {
            self.group
                .as_ref()
                .filter(|s| valid(s))
                .cloned()
                .map(Claimant::Group)
        };
        match word {
            Owner::Personal => Some(Claimant::Speaker(speaker.clone())),
            Owner::Group if self.our_refers_to_speaker => Some(Claimant::Speaker(speaker.clone())),
            Owner::Group => group(),
            Owner::Own => match self.own_refers_to_group? {
                true => group(),
                false => Some(Claimant::Speaker(speaker.clone())),
            },
            Owner::Das => match (self.das_is_self, &self.other_das) {
                (true, None) => Some(Claimant::Speaker(speaker.clone())),
                (false, Some(id)) if valid(id) && id != speaker => {
                    Some(Claimant::Other(id.clone()))
                }
                _ => None,
            },
        }
    }
}

/// Interpret one utterance without carrying any changes back to the caller.
pub fn interpret(input: &str, context: &Context) -> Outcome {
    Dialogue::new(context.clone()).turn(input)
}
