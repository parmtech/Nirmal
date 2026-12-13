#!/usr/bin/env python3
"""NPUD v0.8: verified reuse of a pinned source snapshot and bounded discovery.

Only structured CC0 research data; never mutates the editorial dictionary.
"""
import argparse
import datetime
import json
from pathlib import Path
import re
import shutil
import time
from urllib.parse import urlencode

import npud
import npud_import as staging
import npud_wikidata as wd
import npud_wikidata_batch as batch

REVISION = "0.8.0"
PREVIOUS_RUN = 49097012701
PREVIOUS_ARTIFACT = 16668763698
PREVIOUS_PAYLOAD = "519d871a688d26e22ae20d9d4d5dc9482b500f3f74b47338da4786932749b79b"
PREVIOUS_DISCOVERY = "f492871f1e00da9f54c038bf66fdfd70167faca3dd81ecc0f1a1ada1dd54d710"
PREVIOUS_COUNT = 200
CATALOG_LIMIT = 10001
MAX_NEW = 400
MAX_SOURCE_BYTES = 128 * 1024 * 1024
QUERY = """PREFIX dct: <http://purl.org/dc/terms/>
PREFIX wd: <http://www.wikidata.org/entity/>
SELECT DISTINCT ?lexeme WHERE { ?lexeme dct:language wd:Q58635 . }
ORDER BY ?lexeme LIMIT 10001"""


def read_pinned(path, expected):
    path = Path(path)
    if path.is_symlink() or not path.is_file() or path.stat().st_size > MAX_SOURCE_BYTES:
        raise ValueError("unexpected source file")
    raw = path.read_bytes()
    if staging.digest(raw) != expected:
        raise ValueError("source hash mismatch: " + path.name)
    return raw


def parse_catalog(raw):
    doc = staging.parse(raw)
    bindings = doc["results"]["bindings"]
    if not isinstance(bindings, list) or not bindings or len(bindings) > CATALOG_LIMIT:
        raise ValueError("unexpected catalog size")
    ids = []
    for row in bindings:
        value = row["lexeme"]
        m = re.fullmatch(r"https?://www\.wikidata\.org/entity/(L[1-9][0-9]*)", value["value"])
        if value.get("type") != "uri" or not m:
            raise ValueError("invalid lexeme catalog row")
        ids.append(m[1])
    if len(set(ids)) != len(ids):
        raise ValueError("DISTINCT catalog returned duplicates")
    return sorted(ids, key=lambda x: int(x[1:])), len(ids) == CATALOG_LIMIT


def prior_snapshot(directory, expected_payload=PREVIOUS_PAYLOAD,
                   expected_discovery=PREVIOUS_DISCOVERY, expected_count=PREVIOUS_COUNT):
    """Reconcile every prior accepted entity with its saved source response."""
    directory = Path(directory)
    payload = read_pinned(directory / "accepted-lexemes.jsonl", expected_payload)
    manifest, _ = staging.manifest(directory / "manifest.json")
    if (manifest["format"] != "wikidata-lexeme-jsonl"
            or manifest["payload_sha256"] != expected_payload):
        raise ValueError("previous manifest mismatch")
    entities = {}
    for line in payload.splitlines():
        entity = staging.parse(line)
        value = batch.lid(entity["id"])
        if value in entities:
            raise ValueError("duplicate prior lexeme")
        entities[value] = entity
    if len(entities) != expected_count:
        raise ValueError("prior accepted count mismatch")
    receipts = staging.parse((directory / "receipts.json").read_bytes())
    if receipts["discovery"]["response_sha256"] != expected_discovery:
        raise ValueError("prior discovery receipt mismatch")
    read_pinned(directory / "raw" / "discovery.json", expected_discovery)
    found = {}
    seen_filenames = set()
    for receipt in receipts["batches"]:
        name = receipt["filename"]
        if not re.fullmatch(r"batch-[0-9]{3}\.json", name) or name in seen_filenames:
            raise ValueError("invalid prior batch filename")
        seen_filenames.add(name)
        raw = read_pinned(directory / "raw" / name, receipt["response_sha256"])
        if len(raw) != receipt["response_bytes"]:
            raise ValueError("prior receipt byte count mismatch")
        ids = [x["id"] for x in receipt["lexemes"]]
        expected = {x["id"]: x["lastrevid"] for x in receipt["lexemes"]}
        for entity in batch.decode_batch(raw, ids):
            value = entity["id"]
            if value in found or entity.get("lastrevid") != expected[value]:
                raise ValueError("prior entity revision mismatch")
            found[value] = entity
    if found != entities:
        raise ValueError("prior payload differs from original responses")
    accepted, rejected = batch.partition(list(entities.values()))
    if rejected or len(accepted) != expected_count:
        raise ValueError("previous accepted source no longer projects")
    return entities, receipts, manifest


def select_new(catalog, prior, limit):
    if type(limit) is not int or not 0 <= limit <= MAX_NEW:
        raise ValueError("new acquisition limit outside bounded range")
    return [value for value in catalog if value not in prior][:limit]


def acquire(output, previous, limit=MAX_NEW):
    output, previous = Path(output), Path(previous)
    if output.resolve().is_relative_to(staging.REPO):
        raise ValueError("keep source snapshots outside repository")
    if not 0 <= limit <= MAX_NEW:
        raise ValueError("new acquisition limit outside bounded range")
    entities, prior_receipts, old_manifest = prior_snapshot(previous)
    old_ids = set(entities)
    if not set(wd.PILOT_IDS) <= old_ids:
        raise ValueError("prior snapshot missing pilot IDs")
    output.mkdir(parents=False, exist_ok=False)
    # Preserve provenance for the reused records. Copy only known files.
    archive = output / "previous"
    (archive / "raw").mkdir(parents=True)
    for name in ("accepted-lexemes.jsonl", "manifest.json", "receipts.json"):
        shutil.copyfile(previous / name, archive / name)
    for name in ["discovery.json", *[r["filename"] for r in prior_receipts["batches"]]]:
        shutil.copyfile(previous / "raw" / name, archive / "raw" / name)
    rawdir = output / "raw"
    rawdir.mkdir()
    discovery_url = batch.QUERY_API + "?" + urlencode({"query":QUERY,"format":"json"})
    discovery = batch.fetch(discovery_url,batch.QUERY_API,"application/sparql-results+json")
    (rawdir / "catalog.json").write_bytes(discovery)
    catalog, capped = parse_catalog(discovery)
    new_ids = select_new(catalog,old_ids,limit)
    batch.write_json(output / "catalog-ids.json",catalog)
    batch.write_json(output / "acquisition-plan.json",{
        "previous_ids":sorted(old_ids),"selected_new_ids":new_ids,
        "catalog_limit_reached":capped,"catalog_returned_ids":len(catalog)})
    receipts, new = [], []
    total_bytes=len(discovery)
    for offset in range(0,len(new_ids),batch.BATCH_SIZE):
        ids=new_ids[offset:offset+batch.BATCH_SIZE]
        url=wd.API+"?"+urlencode({"action":"wbgetentities","ids":"|".join(ids),
                              "format":"json","maxlag":"5"})
        try:
            raw=batch.fetch(url,wd.API)
            total_bytes+=len(raw)
            if total_bytes>MAX_SOURCE_BYTES:
                raise ValueError("new acquisition byte budget exceeded")
            items=batch.decode_batch(raw,ids)
        except Exception as exc:
            raise ValueError(f"incremental batch {offset//batch.BATCH_SIZE+1}: {exc}") from exc
        name=f"batch-{offset//batch.BATCH_SIZE+1:03d}.json"
        (rawdir/name).write_bytes(raw)
        receipts.append({"filename":name,"request_url":url,
                         "response_sha256":staging.digest(raw),"response_bytes":len(raw),
                         "lexemes":[{"id":e["id"],"lastrevid":e.get("lastrevid")} for e in items]})
        new.extend(items)
        print(f"NPUD_INCREMENTAL_OK {name} count={len(items)}",flush=True)
        time.sleep(1)
    if {e["id"] for e in new}!=set(new_ids) or len(new)!=len(new_ids):
        raise ValueError("incomplete incremental acquisition")
    accepted,rejected=batch.partition(new)
    for e in accepted:
        if e["id"] in entities:
            raise ValueError("new snapshot duplicates prior ID")
        entities[e["id"]]=e
    batch.write_json(output/"quarantine.json",rejected)
    # Canonical serialization retains the full structured entities; the
    # original response bytes remain available in raw and previous/raw.
    payload=output/"accepted-lexemes.jsonl"
    with payload.open("wb") as f:
        for value in sorted(entities,key=lambda x:int(x[1:])):
            f.write((staging.compact(entities[value])+"\n").encode("utf-8"))
    pin=staging.sha_file(payload)
    manifest={"schema_version":1,"source_id":wd.SOURCE,"edition":"cumulative-"+pin[:24],
        "title":"Wikidata Punjabi structured cumulative research snapshot",
        "source_kind":"external","format":"wikidata-lexeme-jsonl","origin_url":wd.API,
        "retrieved_on":datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
        "license_id":"CC0-1.0","license_evidence":wd.LICENSE,
        "attribution":"Wikidata contributors; prior and new structured API receipts retained",
        "rights_review":"documented_cc0_policy","rights_review_ref":wd.LICENSE,
        "allowed_languages":["pa"],"gloss_language":"en","payload_sha256":pin,
        "scope":"local_research_only"}
    batch.write_json(output/"manifest.json",manifest)
    batch.write_json(output/"receipts.json",{"catalog":{"request_url":discovery_url,
        "filename":"catalog.json","response_sha256":staging.digest(discovery),
        "response_bytes":len(discovery)},"batches":receipts,
        "prior":{"run_id":PREVIOUS_RUN,"artifact_id":PREVIOUS_ARTIFACT,
          "payload_sha256":PREVIOUS_PAYLOAD,"retrieved_on":old_manifest["retrieved_on"]}})
    db=output/"staging.sqlite3"
    staging.build(db,[(output/"manifest.json",payload)])
    summary=staging.summary(db)
    if summary["entries"]!=len(entities):
        raise ValueError("cumulative count mismatch")
    samples=[staging.lookup(db,q,"pa",500) for q in ("ਪਾਣੀ","پاݨی")]
    if any(not any(x["locator"]=="L8370" for x in s["external_review_candidates"])
           or s["execution_authority"] is not False for s in samples):
        raise ValueError("prior cross-script lookup regression")
    batch.write_json(output/"lookup-samples.json",samples)
    remaining=set(catalog)-set(entities)
    report={"revision":REVISION,"source":wd.SOURCE,"retrieved_on":manifest["retrieved_on"],
        "catalog_returned_ids":len(catalog),"catalog_limit_reached":capped,
        "prior_lexemes_reused":len(old_ids),"prior_ids_absent_from_returned_catalog":len(old_ids-set(catalog)),
        "new_lexemes_requested":len(new_ids),"new_lexemes_accepted":len(accepted),
        "new_lexemes_quarantined":len(rejected),"cumulative_lexemes":summary["entries"],
        "remaining_returned_catalog_ids":len(remaining),
        "all_returned_catalog_ids_present":not remaining,
        "catalog_coverage_complete":not capped and not remaining,
        "snapshot_is_atomic_current_source":False,
        "source_senses":summary["senses"],"indexed_form_records":summary["forms"],
        "new_request_batches":len(receipts),"new_decoded_source_bytes":total_bytes,
        "payload_sha256":pin,"database_sha256":staging.sha_file(db),
        "catalog_sha256":staging.digest(discovery),"lookup_probes_passed":len(samples),
        "merged_into_editorial_dictionary":0,"native_verified":0,
        "execution_authority":False,"production_approved":False,
        **batch.lexical_metrics(db)}
    batch.write_json(output/"catalog-report.json",report)
    return report


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("output",type=Path)
    p.add_argument("--previous",type=Path,required=True)
    p.add_argument("--new-limit",type=int,default=MAX_NEW)
    args=p.parse_args()
    try:
        npud.emit_json(acquire(args.output,args.previous,args.new_limit))
    except Exception as exc:
        msg=f"{type(exc).__name__}: {exc}".replace("\r"," ").replace("\n"," ")[:1200]
        print("::error title=Wikidata catalog acquisition failed::"+msg.replace("%","%25"),flush=True)
        raise


if __name__=="__main__":
    main()
