#!/usr/bin/env python3
"""NPUD v0.3 editorial expansion and attested-form review; never authorizes actions."""
import argparse
from collections import Counter
import copy
import hashlib
import json
from pathlib import Path
import re

import npud

ROOT = npud.ROOT
SOURCE = "npud_expansion_v03"
REVIEW_SOURCE = "npud_corpus_form_review_v03"
PINS = {"expansion.tsv":"019d48f6ce21c3c0981367d45f2ffe2c8c90e049e9f3e3912bafc1effce9e52f","form_review.tsv":"3415b398ac855824bff4903a6305f1fbc3bdf333368f9fe8ba727ca78b25dca3"}
CORPUS_PIN = "504807e1f16ba2475abd7a5f7d9c0919e85ed93c2681e51dbfd0aacfbb181507"
COUNT = 62
REVIEW_COUNT = 96
HELD_COUNT = 14


def pinned_rows(root, name, width):
    data = (root / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != PINS[name]:
        raise ValueError("unreviewed expansion input: " + name)
    for line in data.decode("utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        fields = line.split("|")
        if len(fields) != width:
            raise ValueError("invalid expansion row width: " + name)
        yield fields


def load(root=ROOT):
    root = Path(root)
    manifest = json.loads((root / "expansion_sources.json").read_text(encoding="utf-8"))
    if (manifest["schema_version"] != 1 or manifest["production_approved"] is not False
            or manifest["source_id"] != SOURCE or manifest["source_kind"] != "original_editorial"
            or manifest["review_source_id"] != REVIEW_SOURCE or manifest["external_records"] != 0
            or manifest["corpus"]["sha256"] != CORPUS_PIN
            or {k: v["sha256"] for k, v in manifest["files"].items()} != PINS):
        raise ValueError("expansion source/policy mismatch")
    # Keep the previous seed API and sense identities unchanged.
    seed = npud.load_entries(root)
    entries = copy.deepcopy(seed)
    by_locator = {e["locator"]: e for e in entries}
    identities = {e["id"] for e in entries}
    senses = {(e["headword"], e["pos"], e["gloss_en"]) for e in entries}
    for key, head, roman, shah, pos, domain, en, pa in pinned_rows(root, "expansion.tsv", 8):
        locator = "ext:" + key
        if (not re.fullmatch(r"[a-z0-9][a-z0-9-]*", key)
                or locator in by_locator or not all((head, pos, domain, en, pa))
                or npud.script(head) != "Guru" or (head, pos, en) in senses):
            raise ValueError("invalid or duplicate sense: " + locator)
        # Stable source key, not the file's current row order.
        sense_id = "npud-" + hashlib.sha256((SOURCE + ":" + key).encode()).hexdigest()[:24]
        if sense_id in identities:
            raise ValueError("sense identity collision")
        forms = [{"text": head, "script": "Guru", "kind": "headword"}]
        for value, scr in [(roman, "Latn"), (shah, "Arab")]:
            for form in value.split(",") if value else []:
                if not form or npud.script(form) != scr:
                    raise ValueError("invalid alias script: " + locator)
                forms.append({"text": form, "script": scr, "kind": "editorial_candidate"})
        entry = dict(id=sense_id, headword=head, lemma=head, pos=pos,
                     gloss_en=en, gloss_pa=pa, domain=domain, language_code="pa",
                     regional_labels=[], source_id=SOURCE, locator=locator,
                     review_status="editorial_draft", executable=False, forms=forms)
        entries.append(entry)
        by_locator[locator] = entry
        identities.add(sense_id)
        senses.add((head, pos, en))
    if len(entries) != len(seed) + COUNT:
        raise ValueError("extension count mismatch")
    review = {}
    for surface, decision, target_text, kind, note in pinned_rows(root, "form_review.tsv", 5):
        normalized = npud.normalize(surface)
        targets = target_text.split(",") if target_text else []
        if (not normalized or normalized in review or not kind or not note
                or decision not in {"candidate_link", "needs_review"}
                or len(set(targets)) != len(targets)
                or any(t not in by_locator for t in targets)
                or (decision == "candidate_link" and not targets)):
            raise ValueError("invalid form review: " + surface)
        record = dict(surface=surface, normalized=normalized, decision=decision,
                      form_kind=kind, candidate_locators=targets,
                      candidate_ids=[by_locator[t]["id"] for t in targets],
                      note=note, source_id=REVIEW_SOURCE,
                      corpus_sha256=CORPUS_PIN, regional_labels=[], executable=False,
                      review_status="editorial_draft" if decision == "candidate_link" else "needs_linguistic_review")
        review[normalized] = record
        if decision == "candidate_link":
            for locator in targets:
                entry = by_locator[locator]
                # A review may cover a headword already present in the new
                # source. Keep its provenance in the review record without
                # duplicating identical form bytes in the lexical index.
                if not any(f["text"] == surface for f in entry["forms"]):
                    entry["forms"].append(dict(text=surface, script=npud.script(surface),
                        kind=kind, source_id=REVIEW_SOURCE, review_key=normalized,
                        review_status="editorial_draft", executable=False))
    if (len(review) != REVIEW_COUNT
            or sum(r["decision"] == "needs_review" for r in review.values()) != HELD_COUNT):
        raise ValueError("form review count mismatch")
    lexicon = npud.Lexicon(entries)
    for key, record in review.items():
        matches = lexicon.lookup(key)
        if record["decision"] == "needs_review":
            if matches:
                raise ValueError("held form accidentally indexed: " + key)
        else:
            if not set(record["candidate_ids"]).issubset({r["entry"]["id"] for r in matches}):
                raise ValueError("candidate link missing: " + key)
    return entries, review, lexicon


def lookup(lexicon, review, text):
    return {"query": text, "matches": lexicon.lookup(text),
            "form_review": review.get(npud.normalize(text)),
            "execution_authority": False}


def summary(entries, review, lexicon):
    result = lexicon.summary()
    result.update(revision="0.3.0", seed_senses=279, new_senses=COUNT,
                  reviewed_form_keys=len(review),
                  candidate_link_keys=sum(r["decision"] == "candidate_link" for r in review.values()),
                  held_form_keys=HELD_COUNT, production_approved=False)
    return result


def audit(lexicon, review, corpus=npud.CORPUS, root=ROOT):
    corpus = Path(corpus)
    actual_hash = hashlib.sha256(corpus.read_bytes()).hexdigest()
    original = npud.corpus_audit(npud.Lexicon(npud.load_entries(root)), corpus)
    expanded = npud.corpus_audit(lexicon, corpus)
    observed = {}
    for gap in original["gaps"]:
        key = gap["normalized"]
        observed.setdefault(key, []).append(gap)
    if actual_hash == CORPUS_PIN and set(observed) != set(review):
        raise ValueError("pinned corpus review does not cover exact seed gaps")
    return {"status": "editorial_review_only", "corpus_sha256": actual_hash,
            "reviewed_baseline": actual_hash == CORPUS_PIN,
            "counts": expanded["counts"],
            "seed_exact_token_occurrences": original["matched_exact_token_occurrences"],
            "expanded_exact_token_occurrences": expanded["matched_exact_token_occurrences"],
            "remaining_unmatched_keys": expanded["unmatched_key_count_by_field"],
            "remaining_gaps": expanded["gaps"],
            "unreviewed_seed_gap_keys": sorted(set(observed) - set(review)),
            "review_evidence": [
                dict(record, observations=observed.get(key, []))
                for key, record in sorted(review.items())],
            "execution_authority": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("summary")
    query = sub.add_parser("lookup")
    query.add_argument("text")
    sub.add_parser("export-jsonl")
    audit_cmd = sub.add_parser("audit-corpus")
    audit_cmd.add_argument("--corpus", type=Path, default=npud.CORPUS)
    args = parser.parse_args()
    entries, review, lexicon = load()
    if args.command == "summary":
        npud.emit_json(summary(entries, review, lexicon))
    elif args.command == "lookup":
        npud.emit_json(lookup(lexicon, review, args.text))
    elif args.command == "audit-corpus":
        npud.emit_json(audit(lexicon, review, args.corpus))
    else:
        for entry in entries:
            print(json.dumps(entry, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
