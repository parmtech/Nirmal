#!/usr/bin/env python3
"""NPUD v0.4 bilingual editorial view and offline SQLite snapshot."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import tempfile

import npud
import npud_expansion as ex

ROOT = npud.ROOT
SOURCE = "npud_pa_gloss_completion_v04"
PIN = "97d170db2accdd8100f215395a113a9eb9937e021dd202cc3474d9c7a22285bf"
REVISION = "0.4.0"


def compact(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def load(root=ROOT):
    root = Path(root)
    manifest = json.loads((root / "completion_sources.json").read_text(encoding="utf-8"))
    raw = (root / "seed_pa_gloss_completion.tsv").read_bytes()
    if (manifest["schema_version"] != 1 or manifest["revision"] != REVISION
            or manifest["source_id"] != SOURCE or manifest["source_kind"] != "original_editorial"
            or manifest["production_approved"] is not False or manifest["external_records"] != 0
            or manifest["files"]["seed_pa_gloss_completion.tsv"]["sha256"] != PIN
            or hashlib.sha256(raw).hexdigest() != PIN):
        raise ValueError("unreviewed completion source or policy")
    previous, review, _ = ex.load(root)
    entries = copy.deepcopy(previous)
    by_locator = {e["locator"]: e for e in entries}
    missing = {e["locator"] for e in entries if not e["gloss_pa"]}
    seen = set()
    for line in raw.decode("utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        fields = line.split("|")
        if len(fields) != 5:
            raise ValueError("invalid completion row")
        locator, head, pos, en, pa = fields
        entry = by_locator.get(locator)
        if (locator not in missing or locator in seen or not locator.startswith("seed:")
                or entry is None or (head, pos, en) != (entry["headword"], entry["pos"], entry["gloss_en"])
                or not pa.strip() or "Guru" not in npud.script(pa).split("+")):
            raise ValueError("invalid or duplicate gloss target: " + locator)
        entry["gloss_pa"] = pa
        entry["gloss_pa_provenance"] = dict(source_id=SOURCE, locator=locator,
            source_sha256=PIN, review_status="editorial_draft")
        seen.add(locator)
    if seen != missing or len(seen) != 201 or len(entries) != 341:
        raise ValueError("incomplete gloss overlay")
    # Preserve prior IDs, source records and every spelling. The overlay
    # supplies a definition, never a new executable or certified sense.
    for old, new in zip(previous, entries):
        if new["executable"] is not False or new["regional_labels"] or new["review_status"] != "editorial_draft":
            raise ValueError("unexpected entry authority")
        if {k: v for k, v in old.items() if k != "gloss_pa"} != {
                k: v for k, v in new.items() if k not in {"gloss_pa", "gloss_pa_provenance"}}:
            raise ValueError("prior entry changed")
        if old["gloss_pa"] is not None and new["gloss_pa"] != old["gloss_pa"]:
            raise ValueError("prior definition changed")
    return entries, review, npud.Lexicon(entries)


def summary(entries, review, lexicon):
    result = ex.summary(entries, review, lexicon)
    result.update(revision=REVISION, added_punjabi_glosses=201,
                  bilingual_senses=sum(bool(e["gloss_pa"] and e["gloss_en"]) for e in entries),
                  production_approved=False)
    return result


SCHEMA = """
PRAGMA foreign_keys = ON;
CREATE TABLE metadata(key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE senses(
 id TEXT PRIMARY KEY, ordinal INTEGER NOT NULL UNIQUE,
 headword TEXT NOT NULL, lemma TEXT NOT NULL, pos TEXT NOT NULL,
 gloss_en TEXT NOT NULL CHECK(length(gloss_en)>0),
 gloss_pa TEXT NOT NULL CHECK(length(gloss_pa)>0),
 source_id TEXT NOT NULL, locator TEXT NOT NULL,
 review_status TEXT NOT NULL CHECK(review_status='editorial_draft'),
 executable INTEGER NOT NULL CHECK(executable=0), record_json TEXT NOT NULL,
 UNIQUE(source_id, locator)
);
CREATE TABLE forms(
 sense_id TEXT NOT NULL REFERENCES senses(id), ordinal INTEGER NOT NULL,
 normalized TEXT NOT NULL CHECK(length(normalized)>0),
 surface TEXT NOT NULL, script TEXT NOT NULL, kind TEXT NOT NULL,
 form_json TEXT NOT NULL, PRIMARY KEY(sense_id,ordinal)
);
CREATE INDEX forms_lookup ON forms(normalized,sense_id,ordinal);
CREATE TABLE form_review(
 normalized TEXT PRIMARY KEY, decision TEXT NOT NULL
 CHECK(decision IN ('candidate_link','needs_review')), record_json TEXT NOT NULL
);
"""


def build_database(path, entries, review, lexicon):
    # Publish a fresh snapshot only. No overwrite, no symlink following at
    # the output path; link atomically on the same filesystem after checks.
    path = Path(path)
    if path.exists() or path.is_symlink():
        raise FileExistsError(path)
    fd, temp = tempfile.mkstemp(prefix=".npud-", suffix=".sqlite3", dir=path.parent)
    os.close(fd)
    try:
        db = sqlite3.connect(temp)
        try:
            db.executescript(SCHEMA)
            with db:
                metadata = {"revision": REVISION, "schema_version": 1,
                            "source_sha256": PIN, "execution_authority": False,
                            "production_approved": False,
                            "summary": summary(entries, review, lexicon)}
                db.executemany("INSERT INTO metadata VALUES (?,?)",
                               [(k, compact(v)) for k,v in sorted(metadata.items())])
                for ordinal, e in enumerate(entries):
                    if e["executable"] is not False:
                        raise ValueError("executable entry refused")
                    db.execute("INSERT INTO senses VALUES (?,?,?,?,?,?,?,?,?,?,?,?)",
                               (e["id"], ordinal, e["headword"], e["lemma"], e["pos"],
                                e["gloss_en"], e["gloss_pa"], e["source_id"], e["locator"],
                                e["review_status"], 0, compact(e)))
                    for n, f in enumerate(e["forms"]):
                        if f.get("executable", False):
                            raise ValueError("executable form refused")
                        db.execute("INSERT INTO forms VALUES (?,?,?,?,?,?,?)",
                                   (e["id"], n, npud.normalize(f["text"]), f["text"],
                                    f["script"], f["kind"], compact(f)))
                db.executemany("INSERT INTO form_review VALUES (?,?,?)",
                               [(k, v["decision"], compact(v)) for k,v in sorted(review.items())])
            if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)] or db.execute("PRAGMA foreign_key_check").fetchall():
                raise ValueError("SQLite integrity check failed")
            if db.execute("SELECT count(*) FROM form_review r JOIN forms f USING(normalized) WHERE r.decision='needs_review'").fetchone()[0]:
                raise ValueError("held form indexed")
        finally:
            db.close()
        os.link(temp, path)
    finally:
        Path(temp).unlink(missing_ok=True)
    return path


def sqlite_lookup(path, text):
    # A trusted generated local snapshot, opened read-only. Lexical query
    # text is parameterized; no SQL fragments are constructed from it.
    uri = Path(path).resolve().as_uri() + "?mode=ro"
    db = sqlite3.connect(uri, uri=True)
    try:
        db.execute("PRAGMA query_only=ON")
        meta = {k: json.loads(v) for k,v in db.execute("SELECT key,value FROM metadata")}
        if (meta.get("revision") != REVISION or meta.get("schema_version") != 1
                or meta.get("production_approved") is not False or meta.get("execution_authority") is not False):
            raise ValueError("unexpected snapshot policy")
        key = npud.normalize(text)
        matches = {}
        for sid, record, form in db.execute(
                "SELECT s.id,s.record_json,f.form_json FROM forms f JOIN senses s ON s.id=f.sense_id "
                "WHERE f.normalized=? ORDER BY s.ordinal,f.ordinal", (key,)):
            entry, matched = json.loads(record), json.loads(form)
            if entry["executable"] is not False or matched.get("executable", False):
                raise ValueError("unexpected snapshot authority")
            matches.setdefault(sid, {"entry": entry, "matched_forms": []})["matched_forms"].append(matched)
        result = db.execute("SELECT record_json FROM form_review WHERE normalized=?", (key,)).fetchone()
        review = json.loads(result[0]) if result else None
        if review and review["decision"] == "needs_review" and matches:
            raise ValueError("held form indexed")
        return {"query": text, "matches": list(matches.values()), "form_review": review,
                "execution_authority": False}
    finally:
        db.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("summary")
    sub.add_parser("export-jsonl")
    lookup = sub.add_parser("lookup")
    lookup.add_argument("text")
    export = sub.add_parser("build-sqlite")
    export.add_argument("path", type=Path)
    sql = sub.add_parser("sqlite-lookup")
    sql.add_argument("path", type=Path)
    sql.add_argument("text")
    args = parser.parse_args()
    if args.command == "sqlite-lookup":
        npud.emit_json(sqlite_lookup(args.path,args.text))
        return
    entries, review, lexicon = load()
    if args.command == "summary":
        npud.emit_json(summary(entries, review, lexicon))
    elif args.command == "lookup":
        npud.emit_json(ex.lookup(lexicon, review, args.text))
    elif args.command == "build-sqlite":
        build_database(args.path, entries, review, lexicon)
        npud.emit_json({"path": str(args.path), "sha256": hashlib.sha256(args.path.read_bytes()).hexdigest(),
                        "execution_authority": False})
    else:
        for e in entries:
            print(compact(e))


if __name__ == "__main__":
    main()
