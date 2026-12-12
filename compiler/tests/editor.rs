// SPDX-License-Identifier: Apache-2.0
use nirmal::punjabi::{
    Edit, Edit::*, EditBackend, EditError::*, EditReply, EditReply::*, EditSession, ReadReply,
    ReadSession, MAX_INPUT,
};
use std::io;

#[derive(Default)]
struct Store {
    entries: Vec<(String, bool)>,
    calls: Vec<Edit>,
    reads: Vec<usize>,
    lists: usize,
    refuse: bool,
    bad_list: bool,
    fail: bool,
}
impl EditBackend for Store {
    fn read(&mut self, index: usize) -> io::Result<String> {
        assert!(!self.entries[index].1);
        self.reads.push(index);
        Ok("data".into())
    }
    fn scan(&mut self, index: usize) -> io::Result<String> {
        assert!(!self.entries[index].1);
        Ok("data".into())
    }
    fn apply(&mut self, edit: &Edit) -> io::Result<bool> {
        self.calls.push(edit.clone());
        if self.fail {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if self.refuse {
            return Ok(false);
        }
        if !matches!(edit, Write { .. }) {
            if let Move { path, .. } = edit {
                self.entries.retain(|(p, _)| p != path);
            }
            // Simulate a free slot before all old entries.
            self.entries
                .insert(0, (edit.target().into(), matches!(edit, Folder { .. })));
        }
        Ok(true)
    }
    fn list(&mut self) -> io::Result<Vec<(String, bool)>> {
        self.lists += 1;
        if self.bad_list {
            return Ok(vec![]);
        }
        Ok(self.entries.clone())
    }
}
struct Test(EditSession, Store);
impl Test {
    fn with(entries: Vec<(String, bool)>) -> Self {
        Self(
            EditSession::new(entries.clone()).unwrap(),
            Store {
                entries,
                ..Store::default()
            },
        )
    }
    fn new() -> Self {
        Self::with(vec![
            ("d".into(), true),
            ("d/a".into(), false),
            ("B".into(), false),
        ])
    }
    fn turn(&mut self, line: &str) -> EditReply {
        self.0.turn(line, &mut self.1).unwrap()
    }
    fn preview(&mut self, line: &str, edit: Edit) {
        let before = (self.1.calls.len(), self.1.reads.len(), self.1.lists);
        assert_eq!(self.turn(line), Preview(edit), "{line}");
        assert_eq!(
            (self.1.calls.len(), self.1.reads.len(), self.1.lists),
            before
        );
    }
    fn approve(&mut self, yes: &str, edit: Edit) {
        let n = self.1.calls.len();
        assert_eq!(self.turn(yes), Applied(edit.clone()));
        assert_eq!(self.1.calls[n..], [edit]);
        assert_eq!(self.turn(yes), Read(ReadReply::Unsupported));
        assert_eq!(self.1.calls.len(), n + 1);
    }
}
fn write(path: &str, body: &str) -> Edit {
    Write {
        path: path.into(),
        text: body.into(),
    }
}
fn make(path: &str) -> Edit {
    Create { path: path.into() }
}

#[test]
fn create_correct_write_copy_and_move_follow_the_target() {
    let mut s = Test::new();
    let folder = Folder {
        path: "ਘਰ".into()
    };
    s.preview("ਫੋਲਡਰ \"ਘਰ\" ਬਣਾਓ", folder.clone());
    s.approve("ਹਾਂ ਜੀ", folder);
    s.preview("\"ਘਰ/ਡਾਕ\" ਨਾਂ ਦੀ ਫ਼ਾਈਲ ਬਣਾ ਦੇ", make("ਘਰ/ਡਾਕ"));
    s.preview("ਨਹੀਂ, ਨਾਂ \"ਘਰ/ਚਿੱਠੀ\"", make("ਘਰ/ਚਿੱਠੀ"));
    s.approve("haan", make("ਘਰ/ਚਿੱਠੀ"));
    s.preview("ਇਹਦੇ ਵਿੱਚ \"ਇੱਕ\" ਲਿਖ ਦੇ", write("ਘਰ/ਚਿੱਠੀ", "ਇੱਕ"));
    s.preview(
        "ਨਹੀਂ, ਲਿਖਤ \"  ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ  \"",
        write("ਘਰ/ਚਿੱਠੀ", "  ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ  "),
    );
    s.approve("ਹਾਂ", write("ਘਰ/ਚਿੱਠੀ", "  ਸਤਿ ਸ੍ਰੀ ਅਕਾਲ  "));
    let copy = Copy {
        path: "ਘਰ/ਚਿੱਠੀ".into(),
        to: "ਨਕਲ".into(),
    };
    s.preview("ਇਹਦੀ ਕਾਪੀ \"ਨਕਲ\" ਬਣਾ ਦੇ", copy.clone());
    s.approve("ہاں", copy);
    let mv = Move {
        path: "ਨਕਲ".into(),
        to: "d/ਨਵੀਂ".into(),
    };
    s.preview("ਇਹਦਾ ਨਾਂ \"d/ਨਵੀਂ\" ਰੱਖ ਦੇ", mv.clone());
    s.approve("हाँ", mv);
    assert_eq!(
        s.turn("ਇਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?"),
        Read(ReadReply::Confirm("d/ਨਵੀਂ".into()))
    );
    assert_eq!(s.1.lists, 4);
    assert!(s.1.reads.is_empty());
}

#[test]
fn mixed_script_and_command_like_text_remain_data() {
    let mut s = Test::new();
    s.preview("file \"A  B\" bna de", make("A  B"));
    s.approve("ہاں", make("A  B"));
    for line in [
        "ehde vich \"ਮਿਟਾ ਦੇ\" likh de",
        "ایہدے وچ \"ਮਿਟਾ ਦੇ\" لکھ دے",
        "एहदे विच \"ਮਿਟਾ ਦੇ\" लिख दे",
    ] {
        s.preview(line, write("A  B", "ਮਿਟਾ ਦੇ"));
        s.approve("yes", write("A  B", "ਮਿਟਾ ਦੇ"));
    }
    for text in ["/quit", "ਹਾਂ", "Z", "N01x", "  A  B  ", ""] {
        s.preview(&format!("ਇਸ ਵਿੱਚ \"{text}\" ਲਿਖੋ"), write("A  B", text));
        s.approve("ਹਾਂ", write("A  B", text));
    }
    assert_eq!(s.1.lists, 1);
}

#[test]
fn no_stale_authority_after_interruption_or_malformed_answer() {
    for stop in [
        "ਨਹੀਂ",
        "ਰਹਿਣ ਦੇ",
        "ਹਾਂ?",
        "ਹਾਂ ਪਰ ਨਹੀਂ",
        "ਹਾਂ ਤੇ ਮਿਟਾ ਦੇ",
        "ਹਾਂ\0",
        "ਹਾਂ\nਹਾਂ",
        "ਹਾਂ\u{202e}",
        "ਨਹੀਂ, ਨਾਂ \"B\"",
        "ਨਹੀਂ, ਨਾਂ \"B\" ਬਣਾਓ",
        "ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ",
        "ਸਭ ਭੁੱਲ ਜਾ",
        "foo",
        "",
        "\"ਹਾਂ\"",
        &"x".repeat(MAX_INPUT + 1),
    ] {
        let mut s = Test::new();
        s.preview("ਲਿਖੋ \"B\" \"yes\"", write("B", "yes"));
        s.turn(stop);
        assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported), "{stop}");
        assert!(s.1.calls.is_empty());
    }
}

#[test]
fn invalid_targets_sizes_and_conflicts_never_reach_guest() {
    let mut s = Test::new();
    for (line, reason) in [
        ("ਬਣਾਓ \"B\"", AlreadyExists),
        ("ਬਣਾਓ \"d\"", AlreadyExists),
        ("ਬਣਾਓ \"missing/a\"", MissingParent),
        ("ਬਣਾਓ \"B/a\"", MissingParent),
        ("ਬਣਾਓ \"../a\"", BadPath),
        ("ਬਣਾਓ \"/etc\"", BadPath),
        ("ਬਣਾਓ \"d/ a\"", BadPath),
        ("ਲਿਖੋ \"d\" \"x\"", MissingFile),
        ("ਕਾਪੀ ਕਰੋ \"d\" \"new\"", MissingFile),
        ("ਕਾਪੀ ਕਰੋ \"B\" \"d/a\"", AlreadyExists),
        ("ਨਾਂ ਬਦਲੋ \"B\" \"B\"", AlreadyExists),
        ("ਨਾਂ ਬਦਲੋ \"B\" \"d//x\"", BadPath),
        ("ਲਿਖੋ \"b\" \"x\"", MissingFile),
        (&format!("ਬਣਾਓ \"{}\"", "ਕ".repeat(22)), BadPath),
        (&format!("ਲਿਖੋ \"B\" \"{}\"", "ਕ".repeat(43)), BadText),
    ] {
        assert_eq!(s.turn(line), Rejected(reason), "{line}");
        assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    }
    for invalid in [
        "ਬਣਾਓ \"a\u{202e}b\"",
        "ਮਿਟਾਓ \"B\"",
        "ਇਸ ਫੋਲਡਰ ਦਾ ਨਾਂ \"z\" ਰੱਖ ਦੇ",
        "ਫੋਲਡਰ \"B\" ਦਾ ਨਾਂ \"z\" ਰੱਖ ਦੇ",
        "ਉਹਦੇ ਵਿੱਚ \"x\" ਲਿਖ ਦਿਓ",
        "ਲਿਖੋ \"B\" \"x\" ਤੇ ਕਾਪੀ ਕਰੋ \"B\" \"C\"",
    ] {
        assert_eq!(s.turn(invalid), Read(ReadReply::Unsupported));
        assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    }
    assert!(s.1.calls.is_empty());
    let name = "x".repeat(64);
    s.preview(&format!("ਬਣਾਓ \"{name}\""), make(&name));
    s.approve("yes", make(&name));
    let data = "y".repeat(128);
    s.preview(&format!("ਲਿਖੋ \"{name}\" \"{data}\""), write(&name, &data));
    s.approve("yes", write(&name, &data));
}

#[test]
fn select_then_change_intent_requires_a_new_confirmation() {
    let mut s = Test::new();
    assert_eq!(s.turn("ਇਹਦੇ ਵਿੱਚ \"1\" ਲਿਖ ਦੇ"), Rejected(NeedName));
    assert_eq!(
        s.turn("ਦੂਜੀ ਵਾਲੀ ਵਿਖਾ"),
        Read(ReadReply::Confirm("B".into()))
    );
    s.preview("ਇਹਦੇ ਵਿੱਚ \"1\" ਲਿਖ ਦੇ", write("B", "1"));
    assert_eq!(s.turn("ਨਹੀਂ"), Cancelled);
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty() && s.1.reads.is_empty());
    s.preview("ਲਿਖੋ \"d/a\" \"1\"", write("d/a", "1"));
    assert_eq!(
        s.turn("ਪਹਿਲੀ ਵਾਲੀ ਵਿਖਾ"),
        Read(ReadReply::Confirm("d/a".into()))
    );
    assert!(matches!(s.turn("ਹਾਂ"), Read(ReadReply::Content { .. })));
    assert_eq!(s.1.reads, [1]);
    assert!(s.1.calls.is_empty());
}

#[test]
fn history_survives_writes_but_structural_changes_refresh_guest_order() {
    let mut s = Test::new();
    s.turn("\"B\" ਖੋਲ੍ਹੋ");
    s.preview("ਲਿਖੋ \"d/a\" \"1\"", write("d/a", "1"));
    s.approve("ਹਾਂ", write("d/a", "1"));
    assert_eq!(s.0.reader().history(), [2]);
    assert_eq!(s.turn("ਇਹਨੂੰ ਵਿਖਾ"), Read(ReadReply::Confirm("d/a".into())));
    s.preview("ਬਣਾਓ \"A\"", make("A"));
    s.approve("ਹਾਂ", make("A"));
    assert!(s.0.reader().history().is_empty());
    s.turn("\"B\" ਪੜ੍ਹੋ");
    assert_eq!(s.1.reads, [2, 3]);
    assert_eq!(s.turn("/reset"), Read(ReadReply::Reset));
    assert_eq!(s.turn("ਇਹਦਾ ਨਾਂ \"X\" ਰੱਖ ਦੇ"), Rejected(NeedName));
    assert_eq!(s.0.reader().entries().len(), 4);
}

#[test]
fn unknown_focus_cannot_change_an_unrelated_file() {
    let mut s = Test::new();
    s.turn("\"B\" ਪੜ੍ਹੋ");
    s.preview("ਬਣਾਓ \"another\"", make("another"));
    assert_eq!(s.turn("ਇਸ ਵਿੱਚ \"abc\" ਲਿਖੋ"), Rejected(NeedName));
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert_eq!(s.turn("ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ"), Read(ReadReply::Listed));
    assert_eq!(s.turn("ਇਹਦੀ ਕਾਪੀ \"new\" ਬਣਾ ਦੇ"), Rejected(NeedName));
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty());
}

#[test]
fn refused_or_interrupted_edits_do_not_replay() {
    let mut s = Test::new();
    s.1.refuse = true;
    s.preview("ਬਣਾਓ \"A\"", make("A"));
    assert_eq!(s.turn("ਹਾਂ"), Rejected(Refused));
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert_eq!(s.1.calls.len(), 1);
    for fail in [false, true] {
        let mut s = Test::new();
        s.1.fail = fail;
        s.1.bad_list = !fail;
        s.preview("ਬਣਾਓ \"A\"", make("A"));
        assert!(s.0.turn("ਹਾਂ", &mut s.1).is_err());
        assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
        assert_eq!(s.1.calls.len(), 1);
    }
}

#[test]
fn full_catalogue_allows_renaming_without_allocating() {
    let mut s = Test::with((0..16).map(|i| (i.to_string(), false)).collect());
    assert_eq!(s.turn("ਬਣਾਓ \"A\""), Rejected(Full));
    assert_eq!(s.turn("copy \"1\" \"A\""), Rejected(Full));
    let mv = Move {
        path: "1".into(),
        to: "A".into(),
    };
    s.preview("ਨਾਂ ਬਦਲੋ \"1\" \"A\"", mv.clone());
    s.approve("ਹਾਂ", mv);
    assert_eq!(s.0.reader().entries().len(), 16);
}

#[test]
fn reader_remains_read_only() {
    let mut s = ReadSession::new(vec![("B".into(), false)]).unwrap();
    for line in [
        "ਬਣਾਓ \"A\"",
        "ਹਾਂ",
        "ਲਿਖੋ \"B\" \"yes\"",
        "ਹਾਂ",
        "copy \"B\" \"A\"",
        "ਹਾਂ",
    ] {
        assert_eq!(
            s.turn(line, |_| panic!("unexpected read")).unwrap(),
            ReadReply::Unsupported
        );
    }
}

#[test]
fn search_cancels_edits_and_can_choose_a_different_file_without_a_visit() {
    let mut s = Test::new();
    assert!(matches!(
        s.turn(r#""d/a" ਪੜ੍ਹੋ"#),
        Read(ReadReply::Content { .. })
    ));
    s.preview(r#"ਇਹਦੇ ਵਿੱਚ "x" ਲਿਖ ਦੇ"#, write("d/a", "x"));
    let find = r#"ਲਿਖਤ ਵਿੱਚ "data" ਲੱਭੋ"#;
    assert_eq!(
        s.turn(find),
        Read(ReadReply::SearchResults(vec!["d/a".into(), "B".into()]))
    );
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert_eq!(s.turn(r#"ਇਹਦੇ ਵਿੱਚ "x" ਲਿਖ ਦੇ"#), Rejected(NeedName));
    s.turn(find);
    assert_eq!(s.turn("ਦੂਜੀ ਵਾਲੀ"), Read(ReadReply::Confirm("B".into())));
    s.preview(r#"ਇਹਦੇ ਵਿੱਚ "x" ਲਿਖ ਦੇ"#, write("B", "x"));
    assert_eq!(s.1.reads, vec![1]);
    assert_eq!(s.0.reader().history(), &[1]);
    assert!(s.1.calls.is_empty());
    s.approve("ਹਾਂ", write("B", "x"));
    assert_eq!(s.0.reader().history(), &[1]);
    assert_eq!(
        s.turn(r#"find "nil" in files"#),
        Read(ReadReply::SearchResults(vec![]))
    );
    assert_eq!(s.turn(r#"ਇਹਦੇ ਵਿੱਚ "x" ਲਿਖ ਦੇ"#), Rejected(NeedName));
}


#[test]
fn related_search_cancels_a_pending_edit_and_never_selects_an_edit_target() {
    let mut s = Test::new();
    s.turn("\"B\" ਪੜ੍ਹੋ");
    s.preview("ਇਹਦੇ ਵਿੱਚ \"new\" ਲਿਖ ਦੇ", write("B", "new"));
    assert_eq!(s.turn("find related \"data\" in files"),
        Read(ReadReply::RelatedResults(vec!["d/a".into(), "B".into()])));
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert_eq!(s.turn("ਇਹਦੇ ਵਿੱਚ \"new\" ਲਿਖ ਦੇ"), Rejected(NeedName));
    assert_eq!(s.turn("find related \"cup\" in files"), Read(ReadReply::RelatedResults(vec![])));
    assert_eq!(s.turn("ਇਹਦੇ ਵਿੱਚ \"new\" ਲਿਖ ਦੇ"), Rejected(NeedName));
    assert_eq!(s.0.reader().history(), &[2]);
    assert!(s.1.calls.is_empty());
    assert_eq!(s.1.reads, [2]);
}


#[test]
fn ambiguous_related_search_cancels_edit_approval_without_scanning_or_writing() {
    let mut s = Test::new();
    s.turn(r#""B" ਪੜ੍ਹੋ"#);
    s.preview(r#"ਇਹਦੇ ਵਿੱਚ "new" ਲਿਖ ਦੇ"#, write("B","new"));
    assert_eq!(s.turn(r#"find related "bank" in files"#),
        Read(ReadReply::SearchClarify {
            term:"bank".into(), options:vec!["ਵਿੱਤੀ ਬੈਂਕ".into(),"ਦਰਿਆ ਦਾ ਕੰਢਾ".into()]
        }));
    assert_eq!(s.turn("ਹਾਂ"),Read(ReadReply::Unsupported));
    assert_eq!(s.turn(r#"ਇਹਦੇ ਵਿੱਚ "new" ਲਿਖ ਦੇ"#),Rejected(NeedName));
    assert_eq!(s.0.reader().history(),[2]);
    assert!(s.1.calls.is_empty());
    assert_eq!(s.1.reads,[2]);
}


#[test]
fn a_sense_answer_cannot_restore_edit_approval_and_edits_expire_the_question() {
    let mut s = Test::new();
    s.turn(r#""B" ਪੜ੍ਹੋ"#);
    s.preview(r#"ਇਹਦੇ ਵਿੱਚ "new" ਲਿਖ ਦੇ"#, write("B","new"));
    assert!(matches!(s.turn(r#"find related "bank" in files"#), Read(ReadReply::SearchClarify { .. })));
    assert_eq!(s.turn("ਪੈਸੇ ਵਾਲਾ"), Read(ReadReply::RelatedResults(vec![])));
    assert_eq!(s.turn("ਹਾਂ"),Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty());
    assert!(matches!(s.turn(r#"find related "bank" in files"#), Read(ReadReply::SearchClarify { .. })));
    s.preview(r#"ਲਿਖੋ "B" "new""#,write("B","new"));
    assert_eq!(s.turn("ਪੈਸੇ ਵਾਲਾ"), Read(ReadReply::Unsupported));
    assert_eq!(s.turn("ਹਾਂ"), Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty());
}


#[test]
fn edit_proposal_and_invalid_input_expire_completed_search_context() {
    let mut s=Test::new();
    assert!(matches!(s.turn(r#"find related "data" in files"#),Read(ReadReply::RelatedResults(_))));
    assert!(matches!(s.turn("repeat search"),Read(ReadReply::RelatedResults(_))));
    s.preview(r#"ਲਿਖੋ "B" "new""#,write("B","new"));
    assert_eq!(s.turn("repeat search"),Read(ReadReply::Unsupported));
    assert_eq!(s.turn("ਹਾਂ"),Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty());
    assert!(matches!(s.turn(r#"find related "data" in files"#),Read(ReadReply::RelatedResults(_))));
    assert_eq!(s.turn("bad\0"),Read(ReadReply::Unsupported));
    assert_eq!(s.turn("repeat search"),Read(ReadReply::Unsupported));
    assert!(s.1.calls.is_empty() && s.1.reads.is_empty());
}
