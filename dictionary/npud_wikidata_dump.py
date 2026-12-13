#!/usr/bin/env python3
"""NPUD v0.9: pinned official lexeme-only dump, streaming Punjabi extraction.

CC0 source research. Does not merge editorial records or authorize execution.
"""
import argparse
import bz2
import datetime
import hashlib
import json
from pathlib import Path
import re

import npud
import npud_import as staging
import npud_wikidata as wd
import npud_wikidata_batch as batch
import npud_wikidata_catalog as catalog

REVISION = "0.9.0"
SOURCE = "wikidata-lexeme-dump"
DATE = "20261209"
FILENAME = "wikidata-20261209-lexemes.json.bz2"
ORIGIN = "https://dumps.wikimedia.org/wikidatawiki/entities/20261209/" + FILENAME
CHECKSUM_URL = "https://dumps.wikimedia.org/wikidatawiki/entities/20261209/wikidata-20261209-sha1sums.txt"
PUBLISHER_SHA1 = "6fcc19b0ae5eb9bdd5d6e1fd4e391dd738c11cfc"
SIZE = 498895044
CATALOG_PIN = "c5c5e32d3518d15803211a0e6ee3f9db08032281708c9aa29732aa55cca8feb5"
MAX_ENTITY_LINE = 64 * 1024 * 1024


def validate_manifest(m):
    if (m["source_id"] != SOURCE or m["source_kind"] != "external"
            or m["format"] != "wikidata-lexeme-dump-jsonl"
            or m["origin_url"] != ORIGIN or m["license_evidence"] != wd.LICENSE
            or m["license_id"] != "CC0-1.0"
            or m["rights_review"] != "documented_cc0_policy"
            or m["rights_review_ref"] != wd.LICENSE
            or m["allowed_languages"] != ["pa"]
            or m["scope"] != "local_research_only"):
        raise ValueError("dated Wikidata dump policy mismatch")


def verify_dump(path, expected_size=SIZE, expected_sha1=PUBLISHER_SHA1):
    """Verify published transfer checksum and record stronger local digest."""
    path = Path(path)
    if not path.is_file() or path.is_symlink() or path.stat().st_size != expected_size:
        raise ValueError("unexpected compressed dump size")
    h1, h256 = hashlib.sha1(), hashlib.sha256()
    count = 0
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024*1024), b""):
            h1.update(block)
            h256.update(block)
            count += len(block)
    if count != expected_size or h1.hexdigest() != expected_sha1:
        raise ValueError("published compressed dump checksum mismatch")
    return {"compressed_bytes": count, "publisher_sha1": h1.hexdigest(),
            "compressed_sha256": h256.hexdigest()}


def iter_array(stream):
    """Official JSON array, one complete entity object per physical line.

    Require opening/closing delimiters and correct comma placement; parse
    each object, never silently accept a truncated array. Yield exact lines.
    """
    opened = closed = False
    previous = False
    comma = False
    number = 0
    while True:
        raw = stream.readline(MAX_ENTITY_LINE+1)
        if not raw:
            break
        number += 1
        if len(raw)>MAX_ENTITY_LINE:
            raise ValueError("dump entity line too large")
        line = raw.strip()
        if not line:
            continue
        if not opened:
            if line != b"[":
                raise ValueError("missing dump array opening")
            opened = True
            continue
        if closed:
            raise ValueError("unexpected data after dump array")
        if line == b"]":
            if previous and comma:
                raise ValueError("trailing comma at dump end")
            closed = True
            continue
        if previous and not comma:
            raise ValueError("missing entity separator")
        comma = line.endswith(b",")
        value = staging.parse(line[:-1] if comma else line)
        if not isinstance(value,dict) or value.get("type")!="lexeme":
            raise ValueError(f"unexpected non-lexeme object on line {number}")
        batch.lid(value.get("id"))
        wd.qid(value.get("language"))
        previous = True
        yield number, raw, value
    if not opened or not closed:
        raise ValueError("incomplete dump array")


def extract(dump, output):
    """Read every compressed entity, retain target lines and quarantine."""
    selected = set()
    accepted = set()
    quarantined = []
    receipts = []
    scanned = 0
    revisions = 0
    with (output/"target-source-lines.txt").open("wb") as original, \
            (output/"accepted-lexemes.jsonl").open("wb") as payload, \
            bz2.open(dump,"rb") as stream:
        for line_no, raw, entity in iter_array(stream):
            scanned += 1
            if entity["language"]!="Q58635":
                continue
            value = entity["id"]
            if value in selected:
                raise ValueError("duplicate Punjabi lexeme ID: "+value)
            selected.add(value)
            offset = original.tell()
            original.write(raw)
            receipt = {"id":value,"source_line":line_no,"byte_offset":offset,
                       "line_bytes":len(raw),"line_sha256":staging.digest(raw),
                       "lastrevid":entity.get("lastrevid")}
            if entity.get("lastrevid") is not None:
                revisions += 1
            try:
                item, reason = staging.adapt(entity, {
                    "format":"wikidata-lexeme-dump-jsonl","allowed_languages":["pa"]},line_no)
                if item is None or reason:
                    raise ValueError("unindexable record: "+str(reason))
                data = (staging.compact(entity)+"\n").encode("utf-8")
                if len(data)>staging.MAX_LINE:
                    raise ValueError("source record exceeds staging line limit")
            except (ValueError, KeyError, TypeError, AttributeError, UnicodeError) as exc:
                quarantined.append({"id":value,"reason":str(exc)[:500],
                                    "source_line":line_no})
                receipt["decision"]="quarantined"
            else:
                accepted.add(value)
                receipt["decision"]="accepted"
                receipt["payload_line_sha256"]=staging.digest(data)
                payload.write(data)
            receipts.append(receipt)
    if not selected or not accepted or scanned<len(selected):
        raise ValueError("empty or invalid Punjabi extraction")
    if selected != accepted | {r["id"] for r in quarantined}:
        raise ValueError("target inventory mismatch")
    batch.write_json(output/"source-receipts.json",receipts)
    batch.write_json(output/"quarantine.json",quarantined)
    return {"scanned_lexemes_all_languages":scanned,"target_lexemes":len(selected),
            "accepted_lexemes":len(accepted),"quarantined_lexemes":len(quarantined),
            "target_with_source_revision":revisions,
            "target_without_source_revision":len(selected)-revisions,
            "selected_ids":sorted(selected),"accepted_ids":sorted(accepted)}


def acquire(dump, output, prior_catalog):
    output=Path(output)
    if output.resolve().is_relative_to(staging.REPO):
        raise ValueError("keep source snapshots outside source repository")
    integrity=verify_dump(dump)
    # Reconcile with a verified live catalog, not with a fabricated count.
    discovery=catalog.read_pinned(prior_catalog,CATALOG_PIN)
    live_ids,capped=catalog.parse_catalog(discovery)
    if capped:
        raise ValueError("comparison catalog was truncated")
    output.mkdir(exist_ok=False)
    inventory=extract(dump,output)
    targets=set(inventory.pop("selected_ids"))
    accepted=set(inventory.pop("accepted_ids"))
    batch.write_json(output/"target-ids.json",sorted(targets))
    batch.write_json(output/"accepted-ids.json",sorted(accepted))
    batch.write_json(output/"catalog-comparison.json",{
        "catalog_only_ids":sorted(set(live_ids)-targets),
        "dump_only_ids":sorted(targets-set(live_ids)),
        "in_both_ids":sorted(targets&set(live_ids))})
    (output/"comparison-catalog.json").write_bytes(discovery)
    payload=output/"accepted-lexemes.jsonl"
    pin=staging.sha_file(payload)
    manifest={"schema_version":1,"source_id":SOURCE,"edition":DATE+"-"+pin[:24],
        "title":"Wikidata official dated Punjabi lexeme dump subset",
        "source_kind":"external","format":"wikidata-lexeme-dump-jsonl",
        "origin_url":ORIGIN,"retrieved_on":datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
        "license_id":"CC0-1.0","license_evidence":wd.LICENSE,
        "attribution":"Wikidata contributors; dated official structured Lexeme dump",
        "rights_review":"documented_cc0_policy","rights_review_ref":wd.LICENSE,
        "allowed_languages":["pa"],"gloss_language":"en",
        "payload_sha256":pin,"scope":"local_research_only"}
    batch.write_json(output/"manifest.json",manifest)
    db=output/"staging.sqlite3"
    staging.build(db,[(output/"manifest.json",payload)])
    summary=staging.summary(db)
    if summary["entries"]!=len(accepted):
        raise ValueError("staging count mismatch")
    # Known cross-script lookups are still required for this dated snapshot.
    samples=[staging.lookup(db,q,"pa",500) for q in ("ਪਾਣੀ","پاݨی")]
    if any(not any(e["locator"]=="L8370" for e in s["external_review_candidates"])
           or s["execution_authority"] is not False for s in samples):
        raise ValueError("known cross-script probe failed")
    batch.write_json(output/"lookup-samples.json",samples)
    report={"revision":REVISION,"source":SOURCE,"dump_date":DATE,
        "dump_url":ORIGIN,"publisher_checksum_url":CHECKSUM_URL,
        **integrity,**inventory,
        "complete_dump_scan":True,"all_target_ids_accounted":True,
        "all_target_ids_indexed":targets==accepted,
        "live_catalog_ids":len(live_ids),
        "catalog_only_ids":len(set(live_ids)-targets),
        "dump_only_ids":len(targets-set(live_ids)),
        "in_both_ids":len(targets&set(live_ids)),
        "source_senses":summary["senses"],"indexed_form_records":summary["forms"],
        "payload_sha256":pin,"database_sha256":staging.sha_file(db),
        "target_source_lines_sha256":staging.sha_file(output/"target-source-lines.txt"),
        "lookup_probes_passed":2,"native_verified":0,
        "merged_into_editorial_dictionary":0,"execution_authority":False,
        "production_approved":False,**batch.lexical_metrics(db)}
    batch.write_json(output/"dump-report.json",report)
    return report


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("dump",type=Path)
    p.add_argument("output",type=Path)
    p.add_argument("--prior-catalog",type=Path,required=True)
    a=p.parse_args()
    try:
        npud.emit_json(acquire(a.dump,a.output,a.prior_catalog))
    except Exception as exc:
        msg=f"{type(exc).__name__}: {exc}".replace("\r"," ").replace("\n"," ")[:1200]
        print("::error title=Dated dump import failed::"+msg.replace("%","%25"),flush=True)
        raise


if __name__=="__main__":
    main()
