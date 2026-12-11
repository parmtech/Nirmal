// SPDX-License-Identifier: Apache-2.0
//! Preserve the original single-turn cases against the public API.
use nirmal::punjabi::*;

fn context() -> Context {
    Context {
        files: vec!["file-1".into()],
        objects: vec!["cup-1".into()],
        speaker: Some("speaker-1".into()),
        ..Context::default()
    }
}
#[test]
fn compositional_paraphrases() {
    for subject in ["ਇਹਨੂੰ", "ਇਸਨੂੰ", "ਉਹਨੂੰ", "ਓਹਨੂੰ"] {
        for verb in ["ਖੋਲ੍ਹ", "ਖੋਲ"] {
            for ending in ["ਦੇ", "ਦਿਓ", "ਦਿਉ"] {
                for prefix in ["", "ਜ਼ਰਾ "] {
                    assert_eq!(
                        interpret(&format!("{prefix}{subject} {verb} {ending}"), &context()),
                        Outcome::Resolved(Intent::Open, "file-1".into())
                    );
                }
            }
        }
    }
}
#[test]
fn scripts_and_mixed_language() {
    for phrase in [
        "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
        "ਇਹਨੂੰ ਓਪਨ ਕਰ ਦੇ",
        "EHNU  KHOL DE",
        "ایہنوں کھول دے۔",
        "ਖੋਲ੍ਹੀਂ ਭਲਾ",
        "zara ohnu open kar de",
        "ਓਹ ਵਾਲੀ ਫ਼ਾਈਲ ਵਿਖਾ",
    ] {
        assert_eq!(
            interpret(phrase, &context()),
            Outcome::Resolved(Intent::Open, "file-1".into())
        );
    }
}
#[test]
fn ownership_is_only_a_claim() {
    for phrase in ["ਮੇਰਾ ਏ", "ਇਹ ਮੇਰਾ ਹੈ", "mera ae", "میرا اے", "ਮੇਰੀ ਆ"]
    {
        assert_eq!(
            interpret(phrase, &context()),
            Outcome::Claim {
                object: "cup-1".into(),
                claimant: Claimant::Speaker("speaker-1".into())
            }
        );
    }
}
#[test]
fn unresolved_references() {
    assert_eq!(interpret("ਮੇਰਾ ਏ", &Context::default()), Outcome::Clarify);
    let mut c = context();
    c.files.push("file-2".into());
    assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
}
#[test]
fn focused_and_previous_references() {
    let mut c = Context {
        files: vec!["a".into(), "b".into()],
        focused_file: Some("b".into()),
        previous_file: Some("a".into()),
        ..Context::default()
    };
    assert_eq!(
        interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c),
        Outcome::Resolved(Intent::Open, "b".into())
    );
    assert_eq!(
        interpret("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", &c),
        Outcome::Resolved(Intent::Open, "a".into())
    );
    assert_eq!(interpret("ਓਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
    c.files.remove(1);
    assert_eq!(interpret("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
    c.previous_file = None;
    assert_eq!(interpret("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ", &c), Outcome::Clarify);
}
#[test]
fn speaker_and_group_claims() {
    let mut c = context();
    assert_eq!(interpret("ਇਹ ਆਪਣੀ ਆ", &c), Outcome::Clarify);
    assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Clarify);
    assert_eq!(interpret("ਸਾਡਾ ਏ", &c), Outcome::Clarify);
    c.group = Some("group-1".into());
    c.own_refers_to_group = Some(true);
    for phrase in ["ਸਾਡਾ ਏ", "ਇਹ ਆਪਣੀ ਆ", "ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ"]
    {
        assert_eq!(
            interpret(phrase, &c),
            Outcome::Claim {
                object: "cup-1".into(),
                claimant: Claimant::Group("group-1".into())
            }
        );
    }
    c.das_is_self = true;
    assert_eq!(
        interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c),
        Outcome::Claim {
            object: "cup-1".into(),
            claimant: Claimant::Speaker("speaker-1".into())
        }
    );
    c.other_das = Some("person-2".into());
    assert_eq!(interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c), Outcome::Clarify);
    c.das_is_self = false;
    assert_eq!(
        interpret("ਇਹ ਦਾਸ ਦਾ ਹੈ", &c),
        Outcome::Claim {
            object: "cup-1".into(),
            claimant: Claimant::Other("person-2".into())
        }
    );
    c.objects.push("tea-1".into());
    assert_eq!(interpret("ਮੇਰਾ ਏ", &c), Outcome::Clarify);
    c.focused_object = Some("tea-1".into());
    assert_eq!(
        interpret("ਮੇਰਾ ਏ", &c),
        Outcome::Claim {
            object: "tea-1".into(),
            claimant: Claimant::Speaker("speaker-1".into())
        }
    );
    c.objects.pop();
    assert_eq!(interpret("ਮੇਰਾ ਏ", &c), Outcome::Clarify);
}
#[test]
fn prohibition() {
    assert_eq!(
        interpret("delete ਨਾ ਕਰੀਂ", &context()),
        Outcome::Resolved(Intent::ProhibitDelete, "file-1".into())
    );
}
#[test]
fn unsupported_is_not_execution() {
    for s in [
        "ਉਹ ਕਹਿੰਦਾ ਮੇਰਾ ਏ",
        "ਮਿਟਾ ਦੇ",
        "ਉਹ ਕਹਿੰਦਾ ਸੀ ਮਿਟਾ ਦੇ",
        "ਚੱਲ ਇਹਦਾ ਭੋਗ ਪਾ ਦੇ",
        "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ ਤੇ ਮਿਟਾ ਦੇ",
        "ਇਹਨੂੰ ਨਾ ਖੋਲ੍ਹ ਦੇ",
        "ਖੋਲ੍ਹ ਦੇ?",
        "ਉਹ ਕਹਿੰਦਾ ਖੋਲ੍ਹ ਦੇ",
        "",
    ] {
        assert_eq!(interpret(s, &context()), Outcome::Unsupported);
    }
}

#[test]
fn questions_and_negatives_are_never_positive_claims() {
    let c = context();
    let who = Claimant::Speaker("speaker-1".into());
    assert_eq!(
        interpret("ਮੇਰਾ ਏ?", &c),
        Outcome::Question {
            object: "cup-1".into(),
            claimant: Some(who.clone()),
            reports: vec![]
        }
    );
    assert_eq!(
        interpret("ਇਹ ਮੇਰਾ ਨਹੀਂ", &c),
        Outcome::Denial {
            object: "cup-1".into(),
            claimant: who
        }
    );
}

fn scene() -> Context {
    Context {
        speaker: Some("p1".into()),
        objects: vec!["cup".into(), "tea".into()],
        cup: Some("cup".into()),
        tea: Some("tea".into()),
        files: vec!["ਨੋਟ".into(), "ਚਿੱਠੀ".into()],
        ..Context::default()
    }
}

#[test]
fn dialogue_corpus() {
    let mut data = include_str!("fixtures/dialogue.tsv").lines();
    assert_eq!(data.next(), Some("scene\tutterance\tresult"));
    let mut seen = std::collections::HashSet::new();
    let mut previous = "";
    let mut session = Dialogue::new(scene());
    let mut total = 0;
    let mut errors = Vec::new();
    for line in data {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, speech, want] = fields[..] else {
            panic!("invalid fixture {line}")
        };
        if name != previous {
            assert!(seen.insert(name));
            previous = name;
            session = Dialogue::new(scene());
        }
        total += 1;
        let got = match session.turn(speech) {
            Outcome::Claim {
                object,
                claimant: Claimant::Speaker(s),
            } if s == "p1" => format!("claim:{object}"),
            Outcome::Denial {
                object,
                claimant: Claimant::Speaker(s),
            } if s == "p1" => format!("deny:{object}"),
            Outcome::Question { object, .. } => format!("ask:{object}"),
            Outcome::Resolved(Intent::Open, id) => format!("open:{id}"),
            Outcome::Resolved(Intent::ProhibitDelete, id) => format!("prohibit:{id}"),
            Outcome::Clarify => "clarify".into(),
            Outcome::Unsupported => "unsupported".into(),
            Outcome::Reset => "reset".into(),
            other => panic!("{line}: unexpected {other:?}"),
        };
        if got != want {
            errors.push(format!("{name} {speech:?} expected {want}, got {got}"));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert_eq!((seen.len(), total), (11, 63));
    println!(
        "Punjabi dialogues passed: {total} turns across {} scenes",
        seen.len()
    );
}

fn reports(session: &mut Dialogue, question: &str) -> Vec<Report> {
    match session.turn(question) {
        Outcome::Question { reports, .. } => reports,
        other => panic!("expected question for {question:?}, received {other:?}"),
    }
}

#[test]
fn remember_denials_separately_and_keep_questions_read_only() {
    let mut d = Dialogue::new(scene());
    d.turn("ਇਹ ਕੱਪ ਮੇਰਾ ਹੈ");
    d.turn("ਚਾਹ ਮੇਰੀ ਆ");
    let r = reports(&mut d, "ਇਹ ਕੱਪ ਕਿਸ ਦਾ ਹੈ?");
    assert_eq!(
        r,
        vec![Report {
            object: "cup".into(),
            speaker: "p1".into(),
            claimant: Claimant::Speaker("p1".into()),
            positive: true
        }]
    );
    assert_eq!(d.context().focused_object.as_deref(), Some("tea"));
    d.turn("ਇਹ ਮੇਰੀ ਨਹੀਂ");
    let neg = reports(&mut d, "ਕੀ ਇਹ ਮੇਰੀ ਆ?");
    assert_eq!(neg.len(), 1);
    assert_eq!(neg[0].object, "tea");
    assert!(!neg[0].positive);
    assert_eq!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?"), r);
    d.reset();
    assert!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?").is_empty());
    assert!(d.context().focused_object.is_none());
    d.reset(); // Also expires the unanswered “whose cup?” prompt.
    assert_eq!(d.turn("ਮੇਰਾ ਏ"), Outcome::Clarify);
}

#[test]
fn correction_only_replaces_the_immediately_preceding_statement() {
    let mut d = Dialogue::new(scene());
    d.turn("ਕੱਪ ਮੇਰਾ ਏ");
    assert!(matches!(d.turn("ਨਹੀਂ, ਚਾਹ"),Outcome::Claim{object,..} if object=="tea"));
    assert!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?").is_empty());
    assert!(reports(&mut d, "ਚਾਹ ਕਿਹਦੀ ਆ?")[0].positive);
    assert_eq!(d.turn("ਨਹੀਂ, ਕੱਪ"), Outcome::Unsupported);
    d.turn("ਕੱਪ ਮੇਰਾ ਏ");
    assert_eq!(d.turn("ਨਹੀਂ, ਚਾਹ ਤੇ ਕੱਪ"), Outcome::Unsupported);
    assert!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?")[0].positive);
    d.turn("ਕੱਪ ਮੇਰਾ ਏ");
    d.turn("ਨਹੀਂ, ਚਾਹ ਮੇਰੀ ਨਹੀਂ");
    assert!(!reports(&mut d, "ਚਾਹ ਕਿਹਦੀ ਆ?")[0].positive);
    assert!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?")[0].positive);
}

#[test]
fn clarification_cannot_escape_its_turn_or_change_the_original_mode() {
    let mut d = Dialogue::new(scene());
    assert_eq!(d.turn("ਮੇਰਾ ਏ?"), Outcome::Clarify);
    assert_eq!(d.clarification(), Some(Clarification::Object));
    assert!(reports(&mut d, "ਕੱਪ").is_empty());
    assert_eq!(d.context().focused_object, None);
    d.turn("ਮੇਰਾ ਏ");
    assert_eq!(d.turn("ਕੱਪ ਤੇ ਚਾਹ"), Outcome::Unsupported);
    assert_eq!(d.turn("ਕੱਪ"), Outcome::Unsupported);
    d.turn("ਇਹ ਆਪਣੀ ਆ");
    assert_eq!(d.turn("ਚਾਹ"), Outcome::Clarify);
    assert_eq!(d.clarification(), Some(Clarification::Claimant));
    assert!(
        matches!(d.turn("ਮੇਰੀ"),Outcome::Claim{object,claimant:Claimant::Speaker(s)} if object=="tea" && s=="p1")
    );
    d.turn("ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ");
    assert_eq!(d.clarification(), Some(Clarification::File));
    assert_eq!(
        d.turn("\"ਚਿੱਠੀ\""),
        Outcome::Resolved(Intent::Open, "ਚਿੱਠੀ".into())
    );
    assert_eq!(d.turn("ਸੰਦਰਭ ਭੁੱਲ ਜਾਓ"), Outcome::Reset);
    assert_eq!(d.turn("ਪਿਛਲੀ ਵਾਲੀ ਵਿਖਾ"), Outcome::Clarify);
}

#[test]
fn multiple_claimants_keep_attribution_and_do_not_confer_access() {
    let mut c = scene();
    c.group = Some("g".into());
    c.other_das = Some("p2".into());
    let mut d = Dialogue::new(c);
    d.turn("ਇਹ ਕੱਪ ਮੇਰਾ ਏ");
    d.turn("ਮਹਾਰਾਜ, ਇਹ ਸਾਡਾ ਹੈ");
    d.turn("ਇਹ ਦਾਸ ਦਾ ਹੈ");
    d.turn("ਇਹ ਮੇਰਾ ਨਹੀਂ");
    let r = reports(&mut d, "ਇਹ ਕਿਹਦਾ ਏ?");
    assert_eq!(r.len(), 3);
    assert!(r.iter().all(|e| e.speaker == "p1"));
    assert!(!r[0].positive);
    assert_eq!(r[1].claimant, Claimant::Other("p2".into()));
    assert_eq!(r[2].claimant, Claimant::Group("g".into()));
    assert_eq!(reports(&mut d, "ਮੇਰਾ ਏ?"), r[..1]);
    assert_eq!(d.context().files, scene().files);
    assert_eq!(d.context().focused_file, None);
    assert_eq!(d.turn("ਮਿਟਾ ਦੇ"), Outcome::Unsupported);
}

#[test]
fn reject_stale_mixed_duplicate_and_unknown_references() {
    let mut c = scene();
    c.cup = Some("old".into());
    c.focused_object = Some("old".into());
    c.objects.remove(0);
    c.files = vec!["Case  ਫ਼".into(), "Case  ਫ਼".into()];
    c.focused_file = Some("gone".into());
    for s in [
        "ਮੇਰਾ ਏ",
        "ਇਹ ਕੱਪ ਮੇਰਾ ਏ",
        "ਇਹਨੂੰ ਖੋਲ੍ਹ ਦੇ",
        "ਇਹ ਨਾ ਮਿਟਾਈਂ",
        "file \"case  ਫ਼\" ਖੋਲ੍ਹ ਦੇ",
    ] {
        assert_eq!(interpret(s, &c), Outcome::Clarify, "{s}");
    }
    assert_eq!(
        interpret("file \"Case  ਫ਼\" ਖੋਲ੍ਹ ਦੇ", &c),
        Outcome::Resolved(Intent::Open, "Case  ਫ਼".into())
    );
    c.files.push("Case  ਫ਼".into());
    assert_eq!(interpret("file \"Case  ਫ਼\" ਖੋਲ੍ਹ ਦੇ", &c), Outcome::Clarify);
    c.cup = c.tea.clone();
    assert_eq!(interpret("ਇਹ ਚਾਹ ਮੇਰੀ ਆ", &c), Outcome::Clarify);
}

#[test]
fn independent_speakers_and_bounded_memory() {
    let mut a = Dialogue::new(scene());
    let mut other = scene();
    other.speaker = Some("p2".into());
    other.our_refers_to_speaker = true;
    let mut b = Dialogue::new(other);
    a.turn("ਕੱਪ ਮੇਰਾ ਏ");
    assert!(reports(&mut b, "ਕੱਪ ਕਿਹਦਾ ਏ?").is_empty());
    assert!(
        matches!(b.turn("ਕੱਪ ਸਾਡਾ ਏ"),Outcome::Claim{claimant:Claimant::Speaker(id),..} if id=="p2")
    );
    for _ in 0..16 {
        a.turn("ਚਾਹ ਮੇਰੀ ਆ");
    }
    assert!(reports(&mut a, "ਕੱਪ ਕਿਹਦਾ ਏ?").is_empty());
    assert_eq!(reports(&mut b, "ਕੱਪ ਕਿਹਦਾ ਏ?")[0].speaker, "p2");
    for bad in [
        "ਮੇਰਾ ਏ\nਖੋਲ੍ਹ ਦੇ",
        "ਮੇਰਾ\0 ਏ",
        "ਖੋਲ੍ਹ ਦੇ؟",
        "ਮੇਰਾ ਏ\u{2028}",
        "ਉਹ ਕਹਿੰਦਾ ਮੇਰਾ ਏ",
        &"x".repeat(4097),
    ] {
        assert_eq!(a.turn(bad), Outcome::Unsupported);
    }
    assert_eq!(a.context().focused_object.as_deref(), Some("tea"));
}

#[test]
fn a_named_question_can_seed_one_answer_without_inventing_a_claim() {
    let mut d = Dialogue::new(scene());
    assert!(reports(&mut d, "ਕੱਪ ਕਿਹਦਾ ਏ?").is_empty());
    assert!(d.context().focused_object.is_none());
    assert!(matches!(d.turn("ਮੇਰਾ ਏ"), Outcome::Claim{object,..} if object=="cup"));
    d.reset();
    assert!(reports(&mut d, "ਚਾਹ ਕਿਹਦੀ ਏ?").is_empty());
    assert_eq!(d.turn("ਪਤਾ ਨਹੀਂ"), Outcome::Unsupported);
    assert_eq!(d.turn("ਮੇਰੀ ਏ"), Outcome::Clarify);
    d.reset();
    assert_eq!(d.turn("ਚਾਹ ਆਪਣੀ ਆ"), Outcome::Clarify);
    assert!(matches!(d.turn("ਮੇਰੀ ਆ"),Outcome::Claim{object,..} if object=="tea"));
}
