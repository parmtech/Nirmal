#!/usr/bin/env python3
"""NPUD v0.5: local source-separated dictionary staging, never execution."""
import argparse
from collections import Counter
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import sqlite3
import tempfile
from urllib.parse import urlsplit

import npud
import npud_complete as baseline
import npud_expansion as expanded

REVISION = "0.5.0"
REPO = npud.ROOT.parent.resolve()
MAX_LINE = 8 * 1024 * 1024
MAX_MANIFEST = 128 * 1024
LANGUAGES = {"pa", "pnb", "hno", "hnd", "skr"}
LICENSES = {"CC0-1.0", "CC-BY-4.0", "CC-BY-SA-4.0", "public-domain", "specific-permission"}
FIELDS = {"schema_version", "source_id", "edition", "title", "source_kind",
          "format", "origin_url", "retrieved_on", "license_id", "license_evidence",
          "attribution", "rights_review", "rights_review_ref", "allowed_languages",
          "gloss_language", "payload_sha256", "scope"}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def pairs(items):
    result = {}
    for k, v in items:
        if k in result:
            raise ValueError("duplicate JSON key: " + k)
        result[k] = v
    return result


def reject_constant(value):
    raise ValueError("invalid JSON constant: " + value)


def parse(raw):
    return json.loads(raw.decode("utf-8"), object_pairs_hook=pairs,
                      parse_constant=reject_constant)


def compact(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":"), allow_nan=False)


def string(value, label, limit=8192):
    if (not isinstance(value, str) or not value.strip() or len(value) > limit
            or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in value)):
        raise ValueError("invalid " + label)
    value.encode("utf-8")
    return value


def strings(value, label):
    if not isinstance(value, list):
        raise ValueError("invalid " + label)
    return [string(v, label) for v in value]


def url(value, label):
    value = string(value, label)
    p = urlsplit(value)
    if p.scheme not in {"https", "http"} or not p.hostname or p.username or p.password:
        raise ValueError("invalid " + label)
    return value


def code(value, label):
    value = string(value, label, 24)
    if not re.fullmatch(r"[a-z]{2,3}(?:-[A-Za-z0-9]{2,8})*", value):
        raise ValueError("invalid " + label)
    return value


def sha_file(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def manifest(path):
    with Path(path).open("rb") as f:
        raw = f.read(MAX_MANIFEST + 1)
    if len(raw) > MAX_MANIFEST:
        raise ValueError("manifest too large")
    m = parse(raw)
    if not isinstance(m, dict) or set(m) != FIELDS or type(m["schema_version"]) is not int or m["schema_version"] != 1:
        raise ValueError("unexpected manifest schema")
    if not re.fullmatch(r"[a-z0-9][a-z0-9._-]{0,79}", string(m["source_id"], "source ID", 80)):
        raise ValueError("invalid source ID")
    if m["source_id"].startswith("npud_"):
        raise ValueError("reserved internal source ID")
    for k in ("edition", "title", "attribution", "rights_review_ref"):
        string(m[k], k)
    url(m["origin_url"], "origin URL")
    url(m["license_evidence"], "license evidence URL")
    date = string(m["retrieved_on"], "retrieval date", 10)
    if datetime.date.fromisoformat(date).isoformat() != date:
        raise ValueError("invalid retrieval date")
    if not re.fullmatch(r"[a-f0-9]{64}", string(m["payload_sha256"], "payload SHA-256", 64)):
        raise ValueError("invalid payload SHA-256")
    if m["format"] not in {"npud-jsonl-v1", "wiktextract-jsonl", "wikidata-lexeme-jsonl", "wikidata-lexeme-dump-jsonl"}:
        raise ValueError("unsupported source format")
    if m["scope"] != "local_research_only":
        raise ValueError("only local research staging is supported")
    if m["source_kind"] not in {"external", "synthetic_test"}:
        raise ValueError("unsupported source kind")
    # Narrow documented CC0 route for the structured Wikidata lexeme
    # format only. This verifies the declared policy, not the authenticity
    # of arbitrary user-supplied bytes or a human/legal certification.
    if m["format"] == "wikidata-lexeme-jsonl":
        from npud_wikidata import validate_manifest
        validate_manifest(m)
    elif m["format"] == "wikidata-lexeme-dump-jsonl":
        from npud_wikidata_dump import validate_manifest
        validate_manifest(m)
    elif m["license_id"] not in LICENSES or m["rights_review"] != "reviewed_for_local_staging":
        raise ValueError("license evidence and local-use review required")
    langs = strings(m["allowed_languages"], "allowed languages")
    if not langs or len(set(langs)) != len(langs) or not set(langs) <= LANGUAGES:
        raise ValueError("unsupported or duplicate target language codes")
    code(m["gloss_language"], "gloss language")
    return m, raw


SCHEMA = """
PRAGMA foreign_keys=ON;
PRAGMA trusted_schema=OFF;
CREATE TABLE metadata(key TEXT PRIMARY KEY,value TEXT NOT NULL);
CREATE TABLE sources(
 id TEXT PRIMARY KEY, source_id TEXT NOT NULL, edition TEXT NOT NULL,
 payload_sha256 TEXT NOT NULL, manifest_sha256 TEXT NOT NULL,
 manifest_raw BLOB NOT NULL, manifest_json TEXT NOT NULL,
 UNIQUE(source_id,edition)
);
CREATE TABLE entries(
 id TEXT PRIMARY KEY, source_key TEXT NOT NULL REFERENCES sources(id),
 locator TEXT NOT NULL, line_number INTEGER NOT NULL,
 language_code TEXT NOT NULL, headword TEXT NOT NULL, pos TEXT NOT NULL,
 raw_sha256 TEXT NOT NULL, raw_line BLOB NOT NULL,
 UNIQUE(source_key,locator)
);
CREATE TABLE senses(
 id TEXT PRIMARY KEY, entry_id TEXT NOT NULL REFERENCES entries(id),
 locator TEXT NOT NULL, ordinal INTEGER NOT NULL, glosses_json TEXT NOT NULL,
 source_sense_json TEXT NOT NULL,
 UNIQUE(entry_id,locator)
);
CREATE TABLE forms(
 entry_id TEXT NOT NULL REFERENCES entries(id), ordinal INTEGER NOT NULL,
 surface TEXT NOT NULL, normalized TEXT NOT NULL,
 script TEXT NOT NULL, role TEXT NOT NULL, tags_json TEXT NOT NULL,
 PRIMARY KEY(entry_id,ordinal)
);
CREATE INDEX lexical_lookup ON forms(normalized,entry_id,ordinal);
CREATE INDEX source_senses ON senses(entry_id,ordinal);
"""


def identity(*parts):
    return "staged-" + digest(compact(parts).encode("utf-8"))


def lexical_form(surface, tags, role):
    surface = string(surface, "lexical surface", 4096)
    script = npud.script(surface)
    if script in {"Zyyy", "Zzzz"} or "Zzzz" in script.split("+"):
        raise ValueError("unsupported lexical script: " + script)
    return surface, npud.normalize(surface), script, role, compact(tags)


def adapt(record, m, line):
    """Keep exact original bytes; only project explicitly supported fields."""
    if not isinstance(record, dict):
        raise ValueError("JSONL entry must be an object")
    wikidata = m["format"] in {"wikidata-lexeme-jsonl", "wikidata-lexeme-dump-jsonl"}
    if wikidata:
        from npud_wikidata import project, source_language_tag
        record = project(record, require_revision=m["format"] == "wikidata-lexeme-jsonl")
    wiki = m["format"] == "wiktextract-jsonl"
    if wiki and "redirect" in record and "lang_code" not in record:
        return None, "redirect"
    lang = code(record.get("lang_code" if wiki else "language_code"), "source language")
    if lang not in m["allowed_languages"]:
        return None, "outside_language"
    head = string(record.get("word" if wiki else "headword"), "headword", 4096)
    locator = f"line:{line}" if wiki else string(record.get("record_id"), "source record ID", 1024)
    pos = string(record.get("pos"), "part of speech", 128)
    raw_senses = record.get("senses", [])
    if not isinstance(raw_senses, list):
        raise ValueError("invalid senses")
    senses = []
    seen = set()
    for i, s in enumerate(raw_senses):
        if not isinstance(s, dict):
            raise ValueError("sense must be an object")
        if wiki:
            loc = f"sense:{i + 1}"
            glosses = [{"language_code": m["gloss_language"], "text": t}
                       for t in strings(s.get("glosses", []), "source gloss")]
        else:
            loc = string(s.get("sense_id"), "source sense ID", 1024)
            glosses = s.get("glosses", [])
            if not isinstance(glosses, list):
                raise ValueError("invalid gloss list")
            # Wikidata uses source-defined representation tags, including
            # long private-use QID subtags. Preserve them verbatim.
            glosses = [{"language_code": (source_language_tag(t["language_code"]) if wikidata
                                         else code(t["language_code"], "gloss language")),
                        "text": string(t["text"], "source gloss")} for t in glosses]
        if loc in seen:
            raise ValueError("duplicate sense locator")
        seen.add(loc)
        senses.append((loc, compact(glosses), compact(s)))
    forms = [lexical_form(head, [], "headword")]
    raw_forms = record.get("forms", [])
    if not isinstance(raw_forms, list):
        raise ValueError("invalid source forms")
    skipped_forms = 0
    for f in raw_forms:
        if not isinstance(f, dict):
            raise ValueError("form must be an object")
        surface = f.get("form" if wiki else "text")
        tags = strings(f.get("tags", []), "source form tag")
        # Table metadata and placeholders are retained in raw_line only.
        if wiki and (not isinstance(surface, str) or surface in {"-", "—", ""}
                     or set(tags) & {"table-tags", "inflection-template", "class", "no-table-tags"}):
            skipped_forms += 1
            continue
        try:
            form = lexical_form(surface, tags, "source_form")
        except ValueError:
            if not wiki:
                raise
            skipped_forms += 1
            continue
        if form not in forms:
            forms.append(form)
    return (locator, lang, head, pos, senses, forms, skipped_forms), None


def import_one(db, manifest_path, payload_path):
    m, raw_manifest = manifest(manifest_path)
    sid = identity(m["source_id"], m["edition"], m["payload_sha256"])
    db.execute("INSERT INTO sources VALUES (?,?,?,?,?,?,?)",
               (sid, m["source_id"], m["edition"], m["payload_sha256"],
                digest(raw_manifest), raw_manifest, compact(m)))
    counts = Counter()
    hasher = hashlib.sha256()
    with Path(payload_path).open("rb") as f:
        line = 0
        while True:
            raw = f.readline(MAX_LINE + 1)
            if not raw:
                break
            line += 1
            if len(raw) > MAX_LINE:
                raise ValueError(f"source line {line} exceeds limit")
            hasher.update(raw)
            counts["input_lines"] += 1
            if not raw.strip():
                counts["blank_lines"] += 1
                continue
            try:
                item, reason = adapt(parse(raw), m, line)
                if reason:
                    counts[reason] += 1
                    continue
                loc, lang, head, pos, senses, forms, skipped = item
                eid = identity(sid, loc)
                db.execute("INSERT INTO entries VALUES (?,?,?,?,?,?,?,?,?)",
                           (eid, sid, loc, line, lang, head, pos, digest(raw), raw))
                db.executemany("INSERT INTO senses VALUES (?,?,?,?,?,?)",
                    ((identity(eid, loc2), eid, loc2, i, glosses, source)
                     for i, (loc2, glosses, source) in enumerate(senses)))
                db.executemany("INSERT INTO forms VALUES (?,?,?,?,?,?,?)",
                    ((eid, i, *form) for i, form in enumerate(forms)))
                counts["entries"] += 1
                counts["senses"] += len(senses)
                counts["forms"] += len(forms)
                counts["unindexed_source_forms"] += skipped
            except (ValueError, KeyError, TypeError, UnicodeError, sqlite3.IntegrityError) as exc:
                raise ValueError(f"{m['source_id']} line {line}: {exc}") from exc
    if hasher.hexdigest() != m["payload_sha256"]:
        raise ValueError("payload SHA-256 mismatch: " + m["source_id"])
    if not counts["entries"]:
        raise ValueError("no target-language records imported: " + m["source_id"])
    return {"source_key": sid, "source_id": m["source_id"], "edition": m["edition"],
            "source_kind": m["source_kind"], "counts": dict(counts)}


def build(path, specs):
    path = Path(path)
    if path.resolve().is_relative_to(REPO):
        raise ValueError("keep staging databases outside the source repository")
    if path.exists() or path.is_symlink():
        raise FileExistsError(path)
    if not specs:
        raise ValueError("at least one local source required")
    fd, temp = tempfile.mkstemp(prefix=".npud-stage-", suffix=".sqlite3", dir=path.parent)
    os.close(fd)
    try:
        db = sqlite3.connect(temp)
        try:
            db.executescript(SCHEMA)
            with db:
                reports = [import_one(db, m, p) for m, p in specs]
                meta = {"schema_version": 1, "revision": REVISION, "scope": "local_research_only",
                        "production_approved": False, "execution_authority": False,
                        "rights_review_policy": "declared local-use review or documented structured CC0 policy; no legal certification",
                        "sources": reports}
                db.executemany("INSERT INTO metadata VALUES (?,?)",
                               ((k, compact(v)) for k,v in sorted(meta.items())))
            if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)] or db.execute("PRAGMA foreign_key_check").fetchall():
                raise ValueError("staging integrity check failed")
        finally:
            db.close()
        os.link(temp, path)
    finally:
        Path(temp).unlink(missing_ok=True)
    return meta


def connect_readonly(path):
    db = sqlite3.connect(Path(path).resolve().as_uri()+"?mode=ro", uri=True)
    try:
        db.execute("PRAGMA query_only=ON")
        db.execute("PRAGMA trusted_schema=OFF")
        meta = {k: json.loads(v) for k,v in db.execute("SELECT key,value FROM metadata")}
        if (meta.get("revision") != REVISION or meta.get("schema_version") != 1
                or meta.get("scope") != "local_research_only"
                or meta.get("execution_authority") is not False or meta.get("production_approved") is not False):
            raise ValueError("not an NPUD staging snapshot")
        return db, meta
    except Exception:
        db.close()
        raise


def summary(path):
    db, meta = connect_readonly(path)
    try:
        meta["entries"] = db.execute("SELECT count(*) FROM entries").fetchone()[0]
        meta["senses"] = db.execute("SELECT count(*) FROM senses").fetchone()[0]
        meta["forms"] = db.execute("SELECT count(*) FROM forms").fetchone()[0]
        meta["language_entries"] = dict(db.execute("SELECT language_code,count(*) FROM entries GROUP BY language_code"))
        return meta
    finally:
        db.close()


def lookup(path, text, language=None, limit=50):
    if language is not None and language not in LANGUAGES:
        raise ValueError("unsupported lookup language")
    if type(limit) is not int or not 1 <= limit <= 500:
        raise ValueError("lookup limit must be 1..500")
    key = npud.normalize(text)
    entries, review, lexicon = baseline.load()
    base = expanded.lookup(lexicon, review, text)
    if language not in {None, "pa"}:
        base["matches"] = []
    db, _ = connect_readonly(path)
    try:
        query = ("SELECT DISTINCT e.id FROM forms f JOIN entries e ON e.id=f.entry_id "
                 "WHERE f.normalized=? AND (? IS NULL OR e.language_code=?) ORDER BY e.id")
        total = db.execute("SELECT count(*) FROM ("+query+")", (key,language,language)).fetchone()[0]
        ids = db.execute(query+" LIMIT ?", (key,language,language,limit)).fetchall()
        candidates = []
        for (eid,) in ids:
            loc, line, lang, head, pos, rawhash, source = db.execute(
                "SELECT e.locator,e.line_number,e.language_code,e.headword,e.pos,e.raw_sha256,s.manifest_json "
                "FROM entries e JOIN sources s ON s.id=e.source_key WHERE e.id=?", (eid,)).fetchone()
            forms = [dict(surface=a, script=b, role=c, source_tags=json.loads(d), scope="entry")
                     for a,b,c,d in db.execute("SELECT surface,script,role,tags_json FROM forms "
                                              "WHERE entry_id=? AND normalized=? ORDER BY ordinal",(eid,key))]
            senses = [dict(id=a, locator=b, glosses=json.loads(c), review_status="source_unverified")
                      for a,b,c in db.execute("SELECT id,locator,glosses_json FROM senses WHERE entry_id=? ORDER BY ordinal",(eid,))]
            candidates.append(dict(id=eid, locator=loc, line_number=line,
                language_code=lang, headword=head, pos=pos, source=json.loads(source),
                raw_sha256=rawhash, matched_forms=forms, candidate_senses=senses,
                regional_labels=[], review_status="source_unverified", executable=False))
        return dict(query=text, baseline_matches=base["matches"], form_review=base["form_review"],
                    external_review_candidates=candidates, total_external_entries=total,
                    truncated=total>limit, execution_authority=False,
                    production_approved=False)
    finally:
        db.close()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    sub = p.add_subparsers(dest="command",required=True)
    h = sub.add_parser("sha256")
    h.add_argument("path",type=Path)
    b = sub.add_parser("build")
    b.add_argument("output",type=Path)
    b.add_argument("--source",nargs=2,action="append",metavar=("MANIFEST","JSONL"),required=True)
    s = sub.add_parser("summary")
    s.add_argument("path",type=Path)
    q = sub.add_parser("lookup")
    q.add_argument("path",type=Path)
    q.add_argument("text")
    q.add_argument("--language",choices=sorted(LANGUAGES))
    q.add_argument("--limit",type=int,default=50)
    args = p.parse_args()
    if args.command == "sha256":
        print(sha_file(args.path))
    elif args.command == "build":
        npud.emit_json(build(args.output,args.source))
    elif args.command == "summary":
        npud.emit_json(summary(args.path))
    else:
        npud.emit_json(lookup(args.path,args.text,args.language,args.limit))


if __name__ == "__main__":
    main()
