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
