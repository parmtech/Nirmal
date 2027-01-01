#!/usr/bin/env python3
"""Bounded official Wikidata lexeme pilot. Raw CC0 structured data only."""
import argparse
import datetime
import hashlib
import json
from pathlib import Path
import re
import tempfile
import time
from urllib.parse import urlencode
from urllib.request import Request, urlopen

import npud
import npud_import as staging

API = "https://www.wikidata.org/w/api.php"
LICENSE = "https://www.wikidata.org/wiki/Wikidata:Licensing"
SOURCE = "wikidata-lexemes"
# Known public examples from Wikidata:Showcase_lexemes and L8370.
PILOT_IDS = ("L8370", "L45436", "L680110", "L740318", "L750580", "L907713")
SHOWCASE = "https://www.wikidata.org/wiki/Wikidata:Showcase_lexemes"
LIMIT = 8 * 1024 * 1024
USER_AGENT = "NirmalLexiconResearch/0.6 (https://github.com/parmtech/Nirmal) Python urllib"


def validate_manifest(m):
    if (m["source_id"] != SOURCE or m["source_kind"] != "external"
            or m["format"] != "wikidata-lexeme-jsonl"
            or m["origin_url"] != API or m["license_evidence"] != LICENSE
            or m["license_id"] != "CC0-1.0"
            or m["rights_review"] != "documented_cc0_policy"
            or m["rights_review_ref"] != LICENSE
            or m["allowed_languages"] != ["pa"]
            or m["scope"] != "local_research_only"):
        raise ValueError("Wikidata structured CC0 policy mismatch")


def qid(value):
    if not isinstance(value, str) or not re.fullmatch(r"Q[1-9][0-9]*", value):
        raise ValueError("invalid Wikidata item ID")
    return value


def source_language_tag(value):
    # Source tags are metadata, not verified BCP 47 or dialect IDs.
    # Wikidata uses private-use labels such as pnb-x-Q112887037.
    value = staging.string(value, "source language tag", 128)
    if not re.fullmatch(r"[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*", value):
        raise ValueError("invalid source language tag")
    return value


def multilingual(value):
    if not isinstance(value, dict):
        raise ValueError("invalid multilingual text")
    out = []
    for lang, term in sorted(value.items()):
        source_language_tag(lang)
        if not isinstance(term, dict) or term.get("language") != lang:
            raise ValueError("representation language mismatch")
        out.append((lang, staging.string(term.get("value"), "source text", 8192)))
    return out


def project(entity, require_revision=True):
    """Preserve lexeme identity, source category, sense IDs and form tags.

    The source JSONL retains the entire structured entity, including claims.
    Do not fetch media, infer a dialect from a script, or fabricate glosses.
    """
    if not isinstance(entity, dict) or entity.get("type") != "lexeme":
        raise ValueError("expected Wikidata lexeme entity")
    lid = entity.get("id")
    if not isinstance(lid, str) or not re.fullmatch(r"L[1-9][0-9]*", lid):
        raise ValueError("invalid lexeme ID")
    if entity.get("language") != "Q58635":
        raise ValueError("pilot requires Punjabi language Q58635")
    category = qid(entity.get("lexicalCategory"))
    revision = entity.get("lastrevid")
    if revision is None and not require_revision:
        # Some official JSON dumps omit per-entity revision metadata.
        # Do not manufacture a revision; preserve original dump bytes.
        pass
    elif type(revision) is not int or revision <= 0:
        raise ValueError("missing or invalid source revision")
    lemmas = multilingual(entity.get("lemmas"))
    if not lemmas:
        raise ValueError("lexeme without lemmas")
    # Prefer a Gurmukhi display headword when present, without collapsing
    # any other lemma spelling or rewriting the source language code.
    supported = {"Guru", "Arab", "Latn", "Deva"}
    def indexable(text):
        return set(npud.script(text).split("+")) <= supported
    heads = [(lang, t) for lang, t in lemmas if indexable(t)]
    if not heads:
        raise ValueError("no supported lemma representation")
    heads.sort(key=lambda x: (npud.script(x[1]) != "Guru", x[0], x[1]))
    head = heads[0][1]
    forms = []
    for lang, text in heads:
        forms.append({"text": text, "tags": ["wikidata:lemma", "source-language:" + lang]})
    forms_seen = set()
    for f in entity.get("forms", []):
        fid = f.get("id")
        if not isinstance(fid, str) or not re.fullmatch(re.escape(lid) + r"-F[1-9][0-9]*", fid) or fid in forms_seen:
            raise ValueError("invalid or duplicate form ID")
        forms_seen.add(fid)
        features = f.get("grammaticalFeatures", [])
        if not isinstance(features, list):
            raise ValueError("invalid grammatical features")
        tags = ["wikidata:" + fid] + ["feature:" + qid(q) for q in features]
        for lang, text in multilingual(f.get("representations")):
            if indexable(text):
                forms.append({"text": text, "tags": tags + ["source-language:" + lang]})
    senses = []
    sense_seen = set()
    for s in entity.get("senses", []):
        sid = s.get("id")
        if not isinstance(sid, str) or not re.fullmatch(re.escape(lid) + r"-S[1-9][0-9]*", sid) or sid in sense_seen:
            raise ValueError("invalid or duplicate sense ID")
        sense_seen.add(sid)
        senses.append({"sense_id": sid,
                       "glosses": [{"language_code": lang, "text": text}
                                   for lang, text in multilingual(s.get("glosses", {}))]})
    return {"record_id": lid, "language_code": "pa", "headword": head,
            "pos": category, "senses": senses, "forms": forms}


def fetch_entity(lid, directory):
    # One public read-only request at a time, a fixed small source list,
    # bounded response and timeout. No credentials or user data.
    query = urlencode({"action": "wbgetentities", "ids": lid, "format": "json",
                       "maxlag": "5"})
    url = API + "?" + query
    req = Request(url, headers={"User-Agent": USER_AGENT, "Accept": "application/json"})
    # Bounded maxlag retry: the API returns a maxlag error
    # body (HTTP 200) when replicas lag; wait and retry.
    for attempt in range(12):
        with urlopen(req, timeout=25) as response:
            raw = response.read(LIMIT + 1)
            final = response.geturl()
        if len(raw) > LIMIT or not final.startswith(API + "?"):
            raise ValueError("unexpected Wikidata response size or origin")
        body = staging.parse(raw)
        error = body.get("error") or {}
        if error.get("code") == "maxlag" and attempt < 11:
            lag = error.get("lag")
            wait = min(30.0, float(lag) + 1.0) if isinstance(lag, (int, float)) else 8.0
            print(f"NPUD_MAXLAG {lid} lag={lag} wait={wait}", flush=True)
            time.sleep(wait)
            continue
        break
    if body.get("error") or set(body.get("entities", {})) != {lid}:
        raise ValueError("unexpected API response for " + lid)
    entity = body["entities"][lid]
    if entity.get("id") != lid:
        raise ValueError("returned lexeme does not match request")
    project(entity)
    (directory / (lid + ".json")).write_bytes(raw)
    return entity, {"id": lid, "lastrevid": entity["lastrevid"], "request_url": url,
                    "response_sha256": hashlib.sha256(raw).hexdigest(),
                    "response_bytes": len(raw)}


def pilot(output):
    output = Path(output)
    if output.resolve().is_relative_to(staging.REPO):
        raise ValueError("keep source snapshots outside repository")
    output.mkdir(parents=False, exist_ok=False)
    raw_dir = output / "raw"
    raw_dir.mkdir()
    entities, receipts = [], []
    for lid in PILOT_IDS:
        try:
            entity, receipt = fetch_entity(lid, raw_dir)
        except Exception as exc:
            raise ValueError(f"source fetch or validation failed for {lid}: {exc}") from exc
        entities.append(entity)
        receipts.append(receipt)
        print(f"NPUD_FETCH_OK {lid} revision={receipt['lastrevid']} bytes={receipt['response_bytes']}", flush=True)
        time.sleep(0.4)
    # The exact API response bytes are retained separately. JSONL contains
    # full lexeme entities (canonical serialization, not raw HTTP bytes).
    payload = output / "lexemes.jsonl"
    payload.write_bytes(b"".join((staging.compact(e) + "\n").encode("utf-8") for e in entities))
    pin = staging.sha_file(payload)
    m = {"schema_version": 1, "source_id": SOURCE, "edition": "pilot-" + pin[:24],
         "title": "Wikidata Punjabi structured lexeme pilot", "source_kind": "external",
         "format": "wikidata-lexeme-jsonl", "origin_url": API,
         "retrieved_on": datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
         "license_id": "CC0-1.0", "license_evidence": LICENSE,
         "attribution": "Wikidata contributors; structured Lexeme namespace; see raw response receipts",
         "rights_review": "documented_cc0_policy", "rights_review_ref": LICENSE,
         "allowed_languages": ["pa"], "gloss_language": "en",
         "payload_sha256": pin, "scope": "local_research_only"}
    manifest = output / "manifest.json"
    manifest.write_text(staging.compact(m) + "\n", encoding="utf-8")
    (output / "receipts.json").write_text(staging.compact(receipts) + "\n", encoding="utf-8")
    db = output / "staging.sqlite3"
    staging.build(db, [(manifest, payload)])
    summary = staging.summary(db)
    if summary["entries"] != len(PILOT_IDS):
        raise ValueError("pilot did not import all expected entities")
    # Source lookup and multiple scripts; no automatic merge into baseline.
    samples = [staging.lookup(db, q, "pa") for q in ("ਪਾਣੀ", "پاݨی")]
    for sample in samples:
        if (sample["execution_authority"] is not False or
                not any(e["locator"] == "L8370" for e in sample["external_review_candidates"])):
            raise ValueError("expected real source lookup missing")
    (output / "lookup-samples.json").write_text(staging.compact(samples) + "\n", encoding="utf-8")
    report = {"source": SOURCE, "scope": "CC0 external research pilot",
              "retrieved_on": m["retrieved_on"], "lexemes": summary["entries"],
              "senses": summary["senses"], "indexed_forms": summary["forms"],
              "payload_sha256": pin, "source_receipts": receipts,
              "database_sha256": staging.sha_file(db), "lookup_probes_passed": len(samples),
              "merged_into_editorial_dictionary": 0, "native_verified": 0,
              "execution_authority": False, "production_approved": False}
    (output / "pilot-report.json").write_text(staging.compact(report) + "\n", encoding="utf-8")
    return report


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    args = p.parse_args()
    try:
        npud.emit_json(pilot(args.output))
    except Exception as exc:
        # Expose a bounded one-line failure reason in Actions annotations.
        msg = f"{type(exc).__name__}: {exc}".replace("\r", " ").replace("\n", " ")[:1200]
        print("::error title=Wikidata pilot failed::" + msg.replace("%", "%25"), flush=True)
        raise


if __name__ == "__main__":
    main()
