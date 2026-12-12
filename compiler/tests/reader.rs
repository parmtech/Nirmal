// SPDX-License-Identifier: Apache-2.0
use nirmal::punjabi::{
    ReadReply::{self, *},
    ReadSession, MAX_INPUT,
};
use std::io;

fn reader() -> ReadSession {
    ReadSession::new(vec![
        ("A  B".into(), false),
        ("ਕੰਮ".into(), true),
        ("ਕੰਮ/ਚਿੱਠੀ".into(), false),
        ("ਨੋਟ".into(), false),
    ])
    .unwrap()
}

fn no_read(s: &mut ReadSession, utterance: &str) -> ReadReply {
    s.turn(utterance, |i| panic!("{utterance} unexpectedly read {i}"))
        .unwrap()
}

fn expect(s: &mut ReadSession, phrase: &str, idx: usize, name: &str, body: &str) {
    let actual = s
        .turn(phrase, |i| {
            assert_eq!(idx, i);
            Ok(body.into())
        })
        .unwrap();
    assert_eq!(
        actual,
        Content {
            path: name.into(),
            text: body.into()
        }
    );
}

#[test]
fn only_exact_names_can_trigger_an_immediate_read() {
    let mut s = reader();
    for line in [
        "ਫਾਈਲ \"A B\" ਪੜ੍ਹੋ",
        "file \"a  b\" padho",
        "\"ਕੰਮ\" ਵਿਖਾ",
        "\"ਚਿੱਠੀ\" ਖੋਲ੍ਹ ਦੇ",
    ] {
        assert_eq!(no_read(&mut s, line), NotFound);
    }
    expect(&mut s, "file \"A  B\" open kar de", 0, "A  B", "ਮਿਟਾ ਦੇ");
    expect(&mut s, "فائل \"ਨੋਟ\" پڑھو", 3, "ਨੋਟ", "");
    expect(
        &mut s,
        "ਜ਼ਰਾ ਫ਼ਾਈਲ \"ਕੰਮ/ਚਿੱਠੀ\" ਪੜ੍ਹ ਦਿਓ ਜੀ",
        2,
        "ਕੰਮ/ਚਿੱਠੀ",
        &"X".repeat(128),
    );
}

#[test]
fn listing_preserves_focus_and_never_fetches_text() {
    let mut s = reader();
    expect(&mut s, "\"ਨੋਟ\" ਪੜ੍ਹੋ", 3, "ਨੋਟ", "123");
    for line in [
        "ਮੈਨੂੰ ਸਾਰੀਆਂ ਫ਼ਾਈਲਾਂ ਵਿਖਾ ਦੇ",
        "ਫਾਇਲਾਂ ਵਿਖਾ",
        "files dikhao",
        "فائلاں وکھاؤ",
    ] {
        assert_eq!(no_read(&mut s, line), Listed);
    }
    assert_eq!(no_read(&mut s, "ਏਹਨੂੰ ਖੋਲ੍ਹ ਦੇ"), Confirm("ਨੋਟ".into()));
    expect(&mut s, "ਹਾਂ ਜੀ।", 3, "ਨੋਟ", "123");
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
}

#[test]
fn ordinal_counts_files_and_uses_guest_indices_including_folders() {
    for word in [
        "ਦੂਜੀ ਵਾਲੀ",
        "2",
        "੨",
        "۲",
        "duji wali",
        "دوجی والی",
        "\"ਕੰਮ/ਚਿੱਠੀ\"",
    ] {
        let mut s = reader();
        assert_eq!(no_read(&mut s, "ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?"), Which);
        assert_eq!(no_read(&mut s, word), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
        expect(&mut s, "ہاں", 2, "ਕੰਮ/ਚਿੱਠੀ", "ਪੰਜਾਬੀ");
    }
    for bad in [
        "0",
        "੦੧",
        "1੨",
        "১৭",
        "੧੭",
        "3.1",
        "੨ ਤੇ ੩",
        "ਹਾਂ",
        "\"ਕੰਮ\"",
        "\"ਨੋਟ\" ਤੇ \"A  B\"",
    ] {
        let mut s = reader();
        assert_eq!(no_read(&mut s, "ਓਹਨੂੰ ਖੋਲ੍ਹ ਦੇ"), Which);
        no_read(&mut s, bad);
        assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    }
}

#[test]
fn every_intervening_turn_consumes_the_confirmation() {
    let mut s = reader();
    for stop in [
        "ਨਹੀਂ",
        "ਨਹੀਂ ਜੀ",
        "ਨਹੀਂ, ਹਾਂ",
        "ਹਾਂ?",
        "ਹਾਂ ਪਰ ਨਹੀਂ",
        "ਨਾ ਮਿਟਾਈਂ",
        "ਫਾਈਲਾਂ ਵਿਖਾਓ",
        "ਹਾਂ\u{2028}",
        "ਹਾਂ\0",
        "ਹਾਂ\nਹਾਂ",
        "ਹਾਂ\t",
        "ਹਾਂ ਤੇ ਮਿਟਾ ਦੇ",
        "",
        "ਹਾਂ ਕਰ ਦੇ",
        "/reset",
        &"x".repeat(MAX_INPUT + 1),
    ] {
        assert_eq!(
            no_read(&mut s, "ਫਾਈਲ \"ਨੋਟ\" ਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?"),
            Confirm("ਨੋਟ".into())
        );
        let reply = no_read(&mut s, stop);
        if stop == "ਨਹੀਂ" {
            assert_eq!(reply, Cancelled);
        }
        assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    }
}

#[test]
fn distinct_successful_reads_alone_change_history() {
    let mut s = reader();
    expect(&mut s, "\"ਨੋਟ\" ਖੋਲ੍ਹੋ", 3, "ਨੋਟ", "1");
    expect(&mut s, "\"A  B\" ਪੜ੍ਹੋ", 0, "A  B", "2");
    expect(&mut s, "\"A  B\" ਪੜ੍ਹੋ", 0, "A  B", "2");
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Confirm("ਨੋਟ".into()));
    assert_eq!(no_read(&mut s, "ਰਹਿਣ ਦੇ"), Cancelled);
    assert_eq!(no_read(&mut s, "ਇਹਦੇ ਅੰਦਰ ਕੀ ਆ?"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਉਹਦੇ ਅੰਦਰ ਕੀ ਲਿਖਿਆ ਏ?"), Which);
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Confirm("ਨੋਟ".into()));
    expect(&mut s, "haan", 3, "ਨੋਟ", "1");
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ"), Reset);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Which);
    assert_eq!(no_read(&mut s, "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ"), Which);
}

#[test]
fn unsuccessful_io_cannot_move_focus_or_be_retried_by_yes() {
    let mut s = reader();
    expect(&mut s, "\"ਨੋਟ\" ਖੋਲ੍ਹੋ", 3, "ਨੋਟ", "1");
    for result in [
        Err(io::ErrorKind::UnexpectedEof.into()),
        Ok("x".repeat(129)),
        Ok("a\nb".into()),
    ] {
        assert_eq!(
            no_read(&mut s, "\"A  B\" ਅੰਦਰ ਕੀ ਆ?"),
            Confirm("A  B".into())
        );
        assert!(s
            .turn("ਹਾਂ", |i| {
                assert_eq!(i, 0);
                result
            })
            .is_err());
        assert_eq!(no_read(&mut s, "yes"), Unsupported);
        assert_eq!(no_read(&mut s, "ehnu khol de"), Confirm("ਨੋਟ".into()));
    }
}

#[test]
fn no_implicit_execution_of_mentions_or_negative_and_compound_requests() {
    let mut s = reader();
    for line in [
        "ਉਹ ਕਹਿੰਦਾ \"ਨੋਟ\" ਖੋਲ੍ਹ ਦੇ",
        "ਫਾਈਲ \"ਨੋਟ\" ਖੋਲ੍ਹਣੀ ਆ",
        "ਫਾਈਲ \"ਨੋਟ\" ਖੋਲ੍ਹ ਦੇ?",
        "\"ਨੋਟ\" ਖੋਲ੍ਹ ਦੇ ਤੇ ਮਿਟਾ ਦੇ",
        "ਮਿਟਾਓ \"ਨੋਟ\"",
        "R03",
        "\"ਫਾਈਲ ਖੋਲ੍ਹ ਦੇ\"",
        "\"ਨੋਟ\" ਨਾ ਖੋਲ੍ਹੀਂ",
        "ਫਾਈਲ \"ਨੋਟ\" ਖੋਲ੍ਹ\nਦੇ",
        "ਫਾਈਲ \"ਨੋਟ\"ਪੜ੍ਹੋ",
        "ਮੇਰਾ ਏ",
        "ਚਲਾਓ \"ਸਲਾਮ\"",
    ] {
        assert_eq!(no_read(&mut s, line), Unsupported, "{line}");
    }
    assert_eq!(no_read(&mut s, "\"ਨੋਟ\" ਨਾ ਮਿਟਾਈਂ"), Prohibited);
}

#[test]
fn only_one_file_still_needs_confirmation_and_previous_never_defaults_to_it() {
    let mut s = ReadSession::new(vec![("d".into(), true), ("d/a".into(), false)]).unwrap();
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Which);
    assert_eq!(
        no_read(&mut s, "ਜ਼ਰਾ ਅੰਦਰ ਕੀ ਆ, ਵਿਖਾਈਂ"),
        Confirm("d/a".into())
    );
    expect(&mut s, "ਹਾਂ", 1, "d/a", "X");
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Which);
    assert_eq!(
        no_read(&mut ReadSession::new(vec![]).unwrap(), "ਖੋਲ੍ਹੋ"),
        NotFound
    );
}

#[test]
fn reject_inconsistent_catalogues_and_handle_full_sixteen() {
    for bad in [
        "a/b",
        "",
        "a/",
        ".",
        "..",
        "a\n",
        "/a",
        "a\0",
        "a\"",
        "a\u{2029}",
        " x",
        &"x".repeat(65),
    ] {
        assert!(ReadSession::new(vec![(bad.into(), false)]).is_err());
    }
    assert!(ReadSession::new(vec![("X".into(), true), ("X".into(), false)]).is_err());
    let entries: Vec<_> = (1..=17).map(|i| (i.to_string(), false)).collect();
    assert!(ReadSession::new(entries.clone()).is_err());
    let mut s = ReadSession::new(entries[..16].to_vec()).unwrap();
    assert_eq!(no_read(&mut s, "ਖੋਲ੍ਹ ਦੇ"), Which);
    assert_eq!(no_read(&mut s, "੧੬"), Confirm("16".into()));
    expect(&mut s, "yes", 15, "16", "OK");
}

fn visited(names: &[&str]) -> ReadSession {
    let mut s = reader();
    for &name in names {
        let slot = s.entries().iter().position(|(p, _)| p == name).unwrap();
        expect(&mut s, &format!("\"{name}\" ਪੜ੍ਹੋ"), slot, name, "contents");
    }
    s
}

#[test]
fn repair_a_proposal_instead_of_replaying_the_original_read() {
    let mut s = reader();
    assert_eq!(no_read(&mut s, "ਫ਼ਾਈਲਾਂ ਵਿਖਾਓ"), Listed);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(
        no_read(&mut s, "ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ"),
        Confirm("A  B".into())
    );
    assert!(s.history().is_empty());
    expect(&mut s, "ਹਾਂ ਜੀ", 0, "A  B", "contents");
    assert_eq!(no_read(&mut s, "ਹਾਂ ਜੀ"), Unsupported);
    assert_eq!(s.history(), [0]);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਨਹੀਂ, ਤੀਜੀ ਵਾਲੀ"), Confirm("ਨੋਟ".into()));
    assert_eq!(no_read(&mut s, "ਨਹੀਂ \"A  B\""), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਨਹੀਂ"), Cancelled);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(s.history(), [0]);
}

#[test]
fn history_choice_uses_its_own_numbering_and_expires() {
    let mut s = visited(&["ਕੰਮ/ਚਿੱਠੀ", "A  B", "ਨੋਟ"]);
    assert_eq!(s.history(), [3, 0, 2]);
    assert_eq!(no_read(&mut s, "ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?"), History);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਨਾ ਜੀ, ਪਹਿਲੀ ਵਾਲੀ"), Confirm("ਨੋਟ".into()));
    assert_eq!(no_read(&mut s, "ਫਾਈਲਾਂ ਵਿਖਾਓ"), Listed);
    assert_eq!(no_read(&mut s, "੨"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "history vikha"), History);
    assert_eq!(no_read(&mut s, "ਆਖ਼ਰੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਠੀਕ ਹੈ, ਪਰ ਰੁਕੋ"), Unsupported);
    assert_eq!(no_read(&mut s, "੨"), Unsupported);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(s.history(), [3, 0, 2]);
}

#[test]
fn follow_a_particular_visit_back_through_repeated_paths() {
    let mut s = visited(&["ਨੋਟ", "A  B", "ਕੰਮ/ਚਿੱਠੀ", "A  B", "A  B"]);
    assert_eq!(s.history(), [0, 2, 0, 3]);
    assert_eq!(
        no_read(&mut s, "ਜਿਹੜੀ ਹੁਣੇ ਪੜ੍ਹੀ ਸੀ, ਉਹ ਫੇਰ ਵਿਖਾ"),
        Confirm("A  B".into())
    );
    assert_eq!(
        no_read(&mut s, "ਓਹਦੇ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ"),
        Confirm("ਕੰਮ/ਚਿੱਠੀ".into())
    );
    assert_eq!(
        no_read(&mut s, "ਨਹੀਂ, ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ"),
        Confirm("A  B".into())
    );
    assert_eq!(
        no_read(&mut s, "ohde ton vi pehlan wali"),
        Confirm("ਨੋਟ".into())
    );
    assert_eq!(no_read(&mut s, "ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ"), NoEarlier);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(s.history(), [0, 2, 0, 3]);
    assert_eq!(
        no_read(&mut s, "ਪਿਛਲੀ ਤੋਂ ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"),
        Confirm("A  B".into())
    );
    assert_eq!(
        no_read(&mut s, "ਉਸ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"),
        Confirm("ਨੋਟ".into())
    );
    expect(&mut s, "ਹਾਂ", 3, "ਨੋਟ", "contents");
    assert_eq!(s.history(), [3, 0, 2, 0, 3]);
}

#[test]
fn an_ordinal_on_its_own_has_no_temporal_meaning() {
    let mut s = visited(&["ਨੋਟ", "A  B", "ਕੰਮ/ਚਿੱਠੀ"]);
    assert_eq!(no_read(&mut s, "ਪਹਿਲੀ ਵਾਲੀ ਵਿਖਾ"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਓਹਦੇ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ"), Which);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(
        no_read(&mut s, "ਦੋ ਫ਼ਾਈਲਾਂ ਪਹਿਲਾਂ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"),
        Confirm("ਨੋਟ".into())
    );
    assert_eq!(no_read(&mut s, "ਸਭ ਭੁੱਲ ਜਾ"), Reset);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(no_read(&mut s, "ਫੇਰ ਵਿਖਾ"), NoEarlier);
    assert_eq!(
        no_read(&mut s, "ਪਹਿਲਾਂ ਮੈਂ ਕਿਹੜੀਆਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?"),
        History
    );
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ"), Unsupported);
    assert!(s.history().is_empty());
}

#[test]
fn recall_and_repairs_across_scripts() {
    let mut s = visited(&["ਨੋਟ", "ਕੰਮ/ਚਿੱਠੀ", "A  B"]);
    for line in [
        "پچھلی توں پچھلی والی وکھا",
        "pichli ton pichli wali dikha",
        "पिछली तों पिछली वाली विखा",
        "ਪਿਛਲੀ ਤੋਂ pichli ਵਾਲੀ ਦਿਖਾ",
    ] {
        assert_eq!(no_read(&mut s, line), Confirm("ਨੋਟ".into()), "{line}");
    }
    for line in ["फेर विखा", "ਫਿਰ ਵਿਖਾ ਜੀ", "ik vaar fer vikha", "دوبارہ وکھا"]
    {
        assert_eq!(no_read(&mut s, line), Confirm("A  B".into()), "{line}");
    }
    assert_eq!(no_read(&mut s, "मैनूं सारियां फाइलां विखा दे"), Listed);
    assert_eq!(no_read(&mut s, "२"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "नहीं, पहली वाली"), Confirm("A  B".into()));
    expect(&mut s, "हाँ जी", 0, "A  B", "contents");
    expect(&mut s, "फाइल \"ਨੋਟ\" पढ़ो", 3, "ਨੋਟ", "contents");
    for line in [
        "میں کیہڑیاں فائلاں پڑھیاں سی؟",
        "मैं केहड़ियां फाइलां पढ़ियां सी?",
        "main kehriyan files parhiyan si?",
        "ਮੈਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?",
    ] {
        assert_eq!(no_read(&mut s, line), History, "{line}");
    }
    assert_eq!(no_read(&mut s, "۳"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "نہیں، پہلی والی"), Confirm("ਨੋਟ".into()));
    expect(&mut s, "ہاں", 3, "ਨੋਟ", "contents");
}

#[test]
fn no_history_leaks_across_sessions_and_no_fallback_for_missing_visits() {
    let mut a = visited(&["ਨੋਟ", "A  B"]);
    let mut b = reader();
    assert_eq!(no_read(&mut a, "ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Confirm("ਨੋਟ".into()));
    assert_eq!(no_read(&mut b, "ਹਾਂ"), Unsupported);
    assert_eq!(no_read(&mut b, "ਫੇਰ ਵਿਖਾ"), NoEarlier);
    assert_eq!(no_read(&mut b, "ਹਿਸਟਰੀ ਵਿਖਾਓ"), History);
    assert!(b.history().is_empty());
    assert_eq!(no_read(&mut a, "ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ"), NoEarlier);
    assert_eq!(no_read(&mut a, "ਹਾਂ"), Unsupported);
    assert_eq!(a.history(), [0, 3]);
}

#[test]
fn malformed_correction_never_approves_an_old_candidate() {
    let mut s = visited(&["ਨੋਟ", "ਕੰਮ/ਚਿੱਠੀ", "A  B"]);
    for line in [
        "ਨਹੀਂ, ਦੂਜੀ ਵਾਲੀ ਤੇ ਤੀਜੀ ਵਾਲੀ",
        "ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ ਹਾਂ",
        "ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ ਮਿਟਾਓ",
        "ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ?",
        "ਹਾਂ ਜੀ, ਪਹਿਲੀ ਵਾਲੀ",
        "ਨਹੀਂ ਫੇਰ ਵਿਖਾ",
        "ਨਹੀਂ ਉਸ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ",
        "ਪਿਛਲੀ ਤੋਂ ਪਿਛਲੀ ਵਾਲੀ ਨਾ ਖੋਲ੍ਹੀਂ",
        "ਫੇਰ ਵਿਖਾ ਅਤੇ ਮਿਟਾ ਦੇ",
        "ਪਿਛਲੀ ਤੋਂ ਪਿਛਲੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ?",
        "ਫੇਰ ਖੋਲ੍ਹਣਾ ਹੈ",
        "ਉਹ ਕਹਿੰਦਾ ਹਿਸਟਰੀ ਵਿਖਾ",
        "H",
        "Z",
        "੨੩",
        "ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ? ਫੇਰ ਖੋਲ੍ਹ ਦੇ",
        "ਨਹੀਂ, 1੨",
        "ਨਹੀਂ, \"A  B\" ਤੇ \"ਨੋਟ\"",
    ] {
        assert_eq!(no_read(&mut s, "ਫੇਰ ਵਿਖਾ"), Confirm("A  B".into()));
        assert_eq!(no_read(&mut s, line), Unsupported, "{line}");
        assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported, "{line}");
    }
    assert_eq!(s.history(), [0, 2, 3]);
}

#[test]
fn last_sixteen_visits_match_a_chronological_reference() {
    let mut s = reader();
    let mut visits = Vec::new();
    let mut state = 7u32;
    for _ in 0..4096 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let i = [0, 2, 3][((state >> 16) % 3) as usize];
        let name = s.entries()[i].0.clone();
        expect(&mut s, &format!("\"{name}\" ਖੋਲ੍ਹੋ"), i, &name, "contents");
        if visits.last() != Some(&i) {
            visits.push(i);
        }
        assert!(s
            .history()
            .iter()
            .copied()
            .eq(visits.iter().copied().rev().take(16)));
    }
    assert_eq!(no_read(&mut s, "ਹਿਸਟਰੀ ਵਿਖਾ"), History);
    assert_eq!(
        no_read(&mut s, "ਸੋਲ੍ਹਵੀਂ"),
        Confirm(s.entries()[visits[visits.len() - 16]].0.clone())
    );
    assert_eq!(no_read(&mut s, "ਉਸ ਤੋਂ ਵੀ ਪਹਿਲਾਂ ਵਾਲੀ"), NoEarlier);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
}

#[test]
fn a_correction_cannot_reselect_a_rejected_file_by_its_other_visit() {
    let mut s = visited(&["ਨੋਟ", "A  B", "ਨੋਟ"]);
    for phrase in [
        "ਨਹੀਂ, ਉਹ ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ",
        "ਪਹਿਲੀ ਨਹੀਂ, ਤੀਜੀ ਵਾਲੀ",
        "ਨਹੀਂ, ਆਖ਼ਰੀ ਵਾਲੀ",
        "ਨਹੀਂ \"ਨੋਟ\"",
    ] {
        assert_eq!(no_read(&mut s, "ਮੈਂ ਪਹਿਲਾਂ ਕਿਹੜੀਆਂ ਫ਼ਾਈਲਾਂ ਪੜ੍ਹੀਆਂ ਸੀ?"), History);
        assert_eq!(no_read(&mut s, "੧"), Confirm("ਨੋਟ".into()));
        assert_eq!(no_read(&mut s, phrase), Unsupported);
        assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    }
    assert_eq!(no_read(&mut s, "ਆਪਾਂ ਹੁਣੇ ਕਿਹੜੀਆਂ ਫ਼ਾਇਲਾਂ ਖੋਲ੍ਹੀਆਂ ਨੇ?"), History);
    assert_eq!(no_read(&mut s, "\"ਨੋਟ\""), Confirm("ਨੋਟ".into()));
    assert_eq!(no_read(&mut s, "ਉਸਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ"), Which);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
}

#[test]
fn everyday_repeat_phrases_refer_to_the_last_successful_read() {
    let mut s = visited(&["ਨੋਟ", "A  B"]);
    for phrase in [
        "ਓਹੀ ਫੇਰ ਵਿਖਾ",
        "ਉਹੀ ਦੁਬਾਰਾ ਵਿਖਾਓ",
        "ਇੱਕ ਵਾਰੀ ਹੋਰ ਵਿਖਾ",
        "ਫੇਰ ਪੜ੍ਹ ਕੇ ਵਿਖਾ",
    ] {
        assert_eq!(no_read(&mut s, phrase), Confirm("A  B".into()));
        assert_eq!(no_read(&mut s, "ਨਹੀਂ, ਪਿਛਲੀ ਵਾਲੀ"), Confirm("ਨੋਟ".into()));
    }
    assert_eq!(no_read(&mut s, "ਪਿਛਲੀ ਵਾਲੀ"), NoEarlier);
}

#[test]
fn this_during_confirmation_points_to_the_proposed_file_without_accepting() {
    let mut s = visited(&["ਨੋਟ", "A  B"]);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਇਹਦੇ ਅੰਦਰ ਕੀ ਆ?"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਇਹਨੂੰ ਪੜ੍ਹ ਕੇ ਵਿਖਾ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(s.history(), [0, 3]);
    assert_eq!(no_read(&mut s, "ਨਹੀਂ"), Cancelled);
    assert_eq!(no_read(&mut s, "ਇਹਨੂੰ ਪੜ੍ਹ ਕੇ ਵਿਖਾ"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s, "ਨਹੀਂ ਉਸ ਤੋਂ ਪਹਿਲਾਂ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"), Unsupported);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
}

#[test]
fn content_search_is_exact_bounded_and_does_not_change_visit_history() {
    let mut s = visited(&["ਨੋਟ"]);
    let mut scanned = Vec::new();
    let result = s
        .search(
            "ਫ਼ਾਈਲਾਂ ਵਿੱਚ \"ਪੰਜਾਬੀ\" ਲੱਭੋ",
            |slot| {
                scanned.push(slot);
                Ok(match slot {
                    0 => "ਪੰਜਾਬੀ ੧੨੩",
                    2 => "ਪੰਜਾਬੀ",
                    3 => "ਹੋਰ",
                    _ => panic!("folder scan"),
                }
                .into())
            },
        )
        .unwrap();
    assert_eq!(
        result,
        Some(SearchResults(vec!["A  B".into(), "ਕੰਮ/ਚਿੱਠੀ".into()]))
    );
    assert_eq!(scanned, [0, 2, 3]);
    assert_eq!(s.history(), [3]);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ"), Confirm("A  B".into()));
    expect(&mut s, "ਹਾਂ", 0, "A  B", "ਪੰਜਾਬੀ ੧੨੩");
    assert_eq!(s.history(), [0, 3]);
}

#[test]
fn search_never_executes_its_data_or_reuses_an_old_confirmation() {
    let mut s = reader();
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(
        s.search("find \"ਮਿਟਾ ਦੇ\" in files", |_| Ok(
            "not here".into()
        ))
        .unwrap(),
        Some(SearchResults(vec![]))
    );
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(no_read(&mut s, "੨"), Unsupported);
    for phrase in [
        "find \"x\" in files?",
        "find \"x\" in files ਤੇ ਮਿਟਾ ਦੇ",
        "ਲਿਖਤ ਵਿੱਚ \"x\" ਨਾ ਲੱਭੋ",
    ] {
        assert_eq!(s.search(phrase, |_| panic!("invalid scan")).unwrap(), None);
        assert_eq!(no_read(&mut s, phrase), Unsupported);
    }
    assert!(s.history().is_empty());
}

#[test]
fn search_errors_leave_no_partial_results_or_pending_selection() {
    let mut s = visited(&["ਨੋਟ"]);
    let found = s.search("find \"x\" in files", |_| Ok("x".into())).unwrap();
    assert!(matches!(found, Some(SearchResults(_))));
    assert!(s
        .search("find \"x\" in files", |slot| {
            if slot == 2 {
                Err(io::ErrorKind::UnexpectedEof.into())
            } else {
                Ok("x".into())
            }
        })
        .is_err());
    assert_eq!(no_read(&mut s, "੨"), Unsupported);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(s.history(), [3]);
    for data in ["x\n", "x\u{202e}", &"x".repeat(129)] {
        assert!(s
            .search("find \"x\" in files", |_| Ok(data.into()))
            .is_err());
    }
}

#[test]
fn search_results_are_case_and_space_sensitive_and_resettable() {
    let mut s = reader();
    for phrase in [
        "FIND \"A  B\" IN FILES",
        "فائلاں وچ \"A  B\" لبھ دے",
        "फाइलां विच \"A  B\" लब्भ दे",
    ] {
        assert_eq!(
            s.search(phrase, |i| Ok(match i {
                0 => "A  B",
                2 => "a  b",
                3 => "A B",
                _ => panic!(),
            }
            .into()))
                .unwrap(),
            Some(SearchResults(vec!["A  B".into()]))
        );
    }
    assert_eq!(no_read(&mut s, "/reset"), Reset);
    assert_eq!(no_read(&mut s, "੧"), Unsupported);
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    let mut empty = ReadSession::new(vec![]).unwrap();
    assert_eq!(
        empty.search("find \"x\" in files", |_| panic!()).unwrap(),
        Some(SearchResults(vec![]))
    );
}


#[test]
fn lexical_related_search_is_opt_in_and_keeps_history_and_ordinals() {
    let mut s = visited(&["ਨੋਟ"]);
    let mut slots = Vec::new();
    assert_eq!(s.search("ਅਰਥ ਤੋਂ \"ਪੱਤਰ\" ਲੱਭੋ", |i| {
        slots.push(i);
        Ok(match i { 0 => "ਚਿੱਠੀ ਆਈ।", 2 => "خط", 3 => "letterhead", _ => panic!("directory scan") }.into())
    }).unwrap(), Some(RelatedResults(vec!["A  B".into(), "ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert_eq!(slots, [0, 2, 3]);
    assert_eq!(s.history(), [3]);
    assert_eq!(no_read(&mut s, "ਦੂਜੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    assert_eq!(no_read(&mut s, "ਨਹੀਂ, ਪਹਿਲੀ ਵਾਲੀ"), Confirm("A  B".into()));
    expect(&mut s, "ਹਾਂ", 0, "A  B", "ਚਿੱਠੀ ਆਈ।");
    assert_eq!(s.history(), [0, 3]);
    assert_eq!(s.search("find \"ਪੱਤਰ\" in files", |_| Ok("ਚਿੱਠੀ".into())).unwrap(),
        Some(SearchResults(vec![])));
    assert_eq!(s.search("find related \"ਪੱਤਰ\" in files", |_| Ok("ਚਿੱਠੀ".into())).unwrap(),
        Some(RelatedResults(vec!["A  B".into(), "ਕੰਮ/ਚਿੱਠੀ".into(), "ਨੋਟ".into()])));
}

#[test]
fn related_search_unknown_terms_and_errors_never_grant_a_read() {
    let mut s = reader();
    assert_eq!(s.search("find related \"cup\" in files", |_| Ok("ਚਾਹ".into())).unwrap(),
        Some(RelatedResults(vec![])));
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(s.search("find related \"brand\" in files", |_| Ok("rebranding".into())).unwrap(),
        Some(RelatedResults(vec![])));
    assert_eq!(s.search("find related \"brand\" in files", |i| Ok(if i == 2 {"BRAND."} else {"rebranding"}.into())).unwrap(),
        Some(RelatedResults(vec!["ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert!(s.search("find related \"brand\" in files", |i| if i==2 {Err(io::ErrorKind::UnexpectedEof.into())} else {Ok("brand".into())}).is_err());
    assert_eq!(no_read(&mut s, "ਹਾਂ"), Unsupported);
    assert_eq!(no_read(&mut s, "੧"), Unsupported);
    assert!(s.history().is_empty());
}


#[test]
fn compound_related_search_combines_concepts_in_each_file_not_across_files() {
    let mut s = visited(&["ਨੋਟ"]);
    let scan = |i| Ok(match i {
        0 => "ਪਿਆਲੀ ਅਤੇ ਚਾਹ ਦਾ ਕੱਪ",
        2 => "ਪਾਣੀ ਤੇ ਚਾਹ",
        3 => "cup",
        _ => panic!("folder scan"),
    }.into());
    assert_eq!(s.search(r#"ਅਰਥ ਤੋਂ "tea" ਤੇ "cup" ਲੱਭੋ"#, scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into()])));
    assert_eq!(s.history(), [3]);
    assert_eq!(no_read(&mut s,"ਪਹਿਲੀ ਵਾਲੀ"), Confirm("A  B".into()));
    assert_eq!(no_read(&mut s,"ਨਹੀਂ"), Cancelled);
    assert_eq!(s.search(r#"find related "water" or "cup" in files"#,scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into(),"ਕੰਮ/ਚਿੱਠੀ".into(),"ਨੋਟ".into()])));
    assert_eq!(no_read(&mut s,"ਦੂਜੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    expect(&mut s,"ਹਾਂ",2,"ਕੰਮ/ਚਿੱਠੀ","ਪਾਣੀ ਤੇ ਚਾਹ");
    assert_eq!(s.history(),[2,3]);
    assert_eq!(s.search(r#"find related "water" and "cup" in files"#,scan).unwrap(),
        Some(RelatedResults(vec![])));
    assert_eq!(no_read(&mut s,"ਹਾਂ"),Unsupported);
}

#[test]
fn ambiguity_abstains_without_scans_and_consumes_previous_approval() {
    let mut s = visited(&["ਨੋਟ"]);
    for (phrase,term,options) in [
        (r#"ਅਰਥ ਤੋਂ "ਹਾਰ" ਲੱਭੋ"#,"ਹਾਰ",["ਗਲ ਦਾ ਹਾਰ","ਹਾਰ ਜਾਣਾ"]),
        (r#"find related "cup" or "BANK" in files"#,"BANK",["ਵਿੱਤੀ ਬੈਂਕ","ਦਰਿਆ ਦਾ ਕੰਢਾ"]),
        (r#"find related "ਕੱਲ੍ਹ" and "tea" in files"#,"ਕੱਲ੍ਹ",["ਬੀਤਿਆ ਕੱਲ੍ਹ","ਆਉਣ ਵਾਲਾ ਕੱਲ੍ਹ"]),
    ] {
        assert_eq!(no_read(&mut s,"ਦੂਜੀ ਵਾਲੀ ਖੋਲ੍ਹ ਦੇ"),Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
        assert_eq!(s.search(phrase, |_| panic!("ambiguous search scanned a file")).unwrap(),
            Some(SearchClarify {term:term.into(),options:options.iter().map(|s|(*s).into()).collect()}));
        assert_eq!(no_read(&mut s,"ਹਾਂ"),Unsupported);
        assert_eq!(no_read(&mut s,"੧"),Unsupported);
        assert_eq!(s.history(),[3]);
    }
    assert_eq!(s.search(r#"ਅਰਥ ਤੋਂ "ਗਲ ਦਾ ਹਾਰ" ਲੱਭੋ"#, |i| Ok(match i {
        0 => "necklace", 2 => "ਹਾਰ ਗਿਆ", 3 => "ਹਾਰ", _=>panic!(),
    }.into())).unwrap(), Some(RelatedResults(vec!["A  B".into()])));
    assert_eq!(s.search(r#"ਲਿਖਤ ਵਿੱਚ "ਹਾਰ" ਲੱਭੋ"#, |i| Ok(if i==3 {"ਹਾਰ"} else {"necklace"}.into())).unwrap(),
        Some(SearchResults(vec!["ਨੋਟ".into()])));
}


#[test]
fn short_sense_answers_resume_the_original_search_and_keep_the_operator() {
    let mut s = visited(&["ਨੋਟ"]);
    let scan = |i| Ok(match i {
        0 => "necklace and bank account",
        2 => "defeat and river bank",
        3 => "necklace",
        _ => panic!("folder scan"),
    }.into());
    for reply in ["ਗਲ ਵਾਲਾ", "ਗਲ ਦਾ ਹਾਰ", "necklace", "گلے والا", "गले वाला", "gal wala"] {
        assert!(matches!(s.search(r#"ਅਰਥ ਤੋਂ "ਹਾਰ" ਲੱਭੋ"#, |_| panic!()).unwrap(),
            Some(SearchClarify { .. })));
        assert_eq!(s.search(reply, scan).unwrap(),
            Some(RelatedResults(vec!["A  B".into(), "ਨੋਟ".into()])));
        assert_eq!(s.history(), [3]);
    }
    assert!(matches!(s.search(r#"find related "ਹਾਰ" and "bank" in files"#, |_| panic!()).unwrap(),
        Some(SearchClarify { .. })));
    assert_eq!(s.search("ਗਲ ਵਾਲਾ", |_| panic!("second ambiguity unresolved")).unwrap(),
        Some(SearchClarify { term: "bank".into(), options: vec!["ਵਿੱਤੀ ਬੈਂਕ".into(), "ਦਰਿਆ ਦਾ ਕੰਢਾ".into()] }));
    assert_eq!(s.search("ਪੈਸਿਆਂ ਵਾਲਾ", scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into()])));
    assert_eq!(s.history(), [3]);
    assert_eq!(no_read(&mut s, "ਪਹਿਲੀ ਵਾਲੀ"), Confirm("A  B".into()));
    expect(&mut s, "ਹਾਂ", 0, "A  B", "necklace and bank account");
    assert_eq!(s.history(), [0,3]);
    assert!(matches!(s.search(r#"find related "ਹਾਰ" or "bank" in files"#, |_| panic!()).unwrap(), Some(SearchClarify { .. })));
    assert!(matches!(s.search("ਮੈਚ ਵਾਲੀ", |_| panic!()).unwrap(), Some(SearchClarify { .. })));
    assert_eq!(s.search("ਪੈਸੇ ਵਾਲਾ", scan).unwrap(), Some(RelatedResults(vec!["A  B".into(),"ਕੰਮ/ਚਿੱਠੀ".into()])));
}

#[test]
fn sense_questions_expire_on_invalid_or_unrelated_turns_and_reset() {
    let mut s = visited(&["ਨੋਟ"]);
    for reply in ["ਹਾਂ", "1", "ਨਹੀਂ ਗਲ ਵਾਲਾ", "necklace?", "ਗਲ ਵਾਲਾ ਤੇ ਮਿਟਾ ਦੇ", "ਗਲ ਵਾਲਾ\0", "ਦਰਿਆ ਵਾਲਾ", "ਗਲ ਵਾਲਾ ਜਾਂ ਮੈਚ ਵਾਲੀ"] {
        assert!(matches!(s.search(r#"find related "ਹਾਰ" in files"#, |_| panic!()).unwrap(), Some(SearchClarify { .. })));
        assert_eq!(s.search(reply, |_| panic!("invalid sense scanned")).unwrap(), None, "{reply}");
        assert_eq!(s.search("ਗਲ ਵਾਲਾ", |_| panic!("expired sense scanned")).unwrap(), None);
        assert_eq!(s.history(),[3]);
    }
    assert!(matches!(s.search(r#"find related "ਹਾਰ" in files"#, |_| panic!()).unwrap(), Some(SearchClarify { .. })));
    assert_eq!(no_read(&mut s,"/reset"),Reset);
    assert_eq!(s.search("ਗਲ ਵਾਲਾ", |_| panic!()).unwrap(),None);
    assert!(s.history().is_empty());
    assert!(matches!(s.search(r#"find related "ਹਾਰ" in files"#, |_| panic!()).unwrap(), Some(SearchClarify { .. })));
    assert_eq!(s.search(r#"find "literal" in files"#, |_| Ok("literal".into())).unwrap(),
        Some(SearchResults(vec!["A  B".into(),"ਕੰਮ/ਚਿੱਠੀ".into(),"ਨੋਟ".into()])));
    assert_eq!(s.search("ਗਲ ਵਾਲਾ", |_| panic!()).unwrap(),None);
}

#[test]
fn failed_scan_after_sense_resolution_does_not_resume_on_a_second_answer() {
    let mut s = reader();
    assert!(matches!(s.search(r#"find related "bank" in files"#, |_| panic!()).unwrap(), Some(SearchClarify { .. })));
    assert!(s.search("ਪੈਸੇ ਵਾਲਾ", |_| Err(io::ErrorKind::UnexpectedEof.into())).is_err());
    assert_eq!(s.search("ਪੈਸੇ ਵਾਲਾ", |_| panic!()).unwrap(), None);
    assert_eq!(no_read(&mut s,"ਹਾਂ"), Unsupported);
}


#[test]
fn repeat_rescans_and_replacement_keeps_other_term_and_mode() {
    let mut s = visited(&["ਨੋਟ"]);
    let scan = |i| Ok(match i {
        0 => "ਚਾਹ ਦਾ ਕੱਪ",
        2 => "ਪਾਣੀ ਦਾ ਕੱਪ",
        3 => "ਚਾਹ ਪਾਣੀ",
        _ => panic!("folder scan"),
    }.into());
    assert_eq!(s.search(r#"ਅਰਥ ਤੋਂ "tea" ਤੇ "cup" ਲੱਭੋ"#, scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into()])));
    assert_eq!(s.search("ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ", scan).unwrap(),
        Some(RelatedResults(vec!["ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert_eq!(no_read(&mut s,"ਪਹਿਲੀ ਵਾਲੀ"), Confirm("ਕੰਮ/ਚਿੱਠੀ".into()));
    expect(&mut s,"ਹਾਂ",2,"ਕੰਮ/ਚਿੱਠੀ","ਪਾਣੀ ਦਾ ਕੱਪ");
    let mut calls = Vec::new();
    assert_eq!(s.search("ਉਹੀ ਫੇਰ ਲੱਭੋ", |i| {
        calls.push(i);
        Ok(if i==3 {"water cup"} else {"water"}.into())
    }).unwrap(),Some(RelatedResults(vec!["ਨੋਟ".into()])));
    assert_eq!(calls,[0,2,3]);
    assert_eq!(s.history(),[2,3]);
    assert_eq!(s.search(r#"find related "tea" or "cup" in files"#,scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into(),"ਕੰਮ/ਚਿੱਠੀ".into(),"ਨੋਟ".into()])));
    assert_eq!(s.search(r#"replace search "cup" with "water""#,scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into(),"ਕੰਮ/ਚਿੱਠੀ".into(),"ਨੋਟ".into()])));
    assert_eq!(s.search(r#"replace search "water" with "book""#,scan).unwrap(),
        Some(RelatedResults(vec!["A  B".into(),"ਨੋਟ".into()])));
}

#[test]
fn replacement_preserves_exact_bytes_and_refuses_nonunique_terms() {
    let mut s = reader();
    let scan = |i| Ok(match i {0=>"A  B",2=>"a b",3=>"X",_=>panic!()}.into());
    assert_eq!(s.search(r#"find "A  B" in files"#,scan).unwrap(),Some(SearchResults(vec!["A  B".into()])));
    assert_eq!(s.search(r#"replace search "A  B" with "a b""#,scan).unwrap(),Some(SearchResults(vec!["ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert_eq!(s.search("repeat search",scan).unwrap(),Some(SearchResults(vec!["ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert_eq!(s.search("ਹੁਣ a ਦੀ ਥਾਂ X", |_|panic!()).unwrap(),Some(Unsupported));
    assert_eq!(s.search("repeat search", |_|panic!()).unwrap(),Some(Unsupported));
    assert!(matches!(s.search(r#"find related "tea" and "ਚਾਹ" in files"#,scan).unwrap(),Some(RelatedResults(_))));
    assert_eq!(s.search("ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਪਾਣੀ", |_|panic!("ambiguous replacement")).unwrap(),Some(Unsupported));
    assert_eq!(s.search("repeat search", |_|panic!()).unwrap(),Some(Unsupported));
    assert_eq!(no_read(&mut s,"ਹਾਂ"),Unsupported);
}

#[test]
fn followup_after_new_ambiguity_and_io_failure_cannot_replay_old_search() {
    let mut s=reader();
    assert!(matches!(s.search(r#"find related "tea" in files"#, |_|Ok("tea".into())).unwrap(),Some(RelatedResults(_))));
    assert!(matches!(s.search("ਹੁਣ ਚਾਹ ਦੀ ਥਾਂ ਹਾਰ", |_|panic!()).unwrap(),Some(SearchClarify {..})));
    assert_eq!(s.search("ਗਲ ਵਾਲਾ", |i|Ok(if i==2 {"necklace"} else {"defeat"}.into())).unwrap(),
        Some(RelatedResults(vec!["ਕੰਮ/ਚਿੱਠੀ".into()])));
    assert_eq!(s.search("repeat search", |_|Ok("defeat".into())).unwrap(),Some(RelatedResults(vec![])));
    assert!(s.search("repeat search", |_|Err(io::ErrorKind::UnexpectedEof.into())).is_err());
    assert_eq!(s.search("repeat search", |_|panic!()).unwrap(),Some(Unsupported));
    assert!(matches!(s.search(r#"find related "tea" in files"#, |_|Ok("tea".into())).unwrap(),Some(RelatedResults(_))));
    assert_eq!(no_read(&mut s,"/reset"),Reset);
    assert_eq!(s.search("repeat search", |_|panic!()).unwrap(),Some(Unsupported));
    assert!(s.history().is_empty());
}
