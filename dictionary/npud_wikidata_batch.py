#!/usr/bin/env python3
"""Bounded Wikidata Punjabi acquisition and lexical audit, not runtime data."""
import argparse
from collections import Counter
import datetime
import gzip
import io
import json
from pathlib import Path
import re
import sqlite3
import time
import unicodedata
from urllib.parse import urlencode, urlsplit
from urllib.request import Request, urlopen

import npud
import npud_complete as complete
import npud_import as staging
import npud_wikidata as wd

REVISION = "0.7.0"
QUERY_API = "https://query.wikidata.org/sparql"
MAX_ENTITIES = 200
BATCH_SIZE = 20
MAX_RESPONSE = 32 * 1024 * 1024
MAX_TOTAL = 128 * 1024 * 1024
TIMEOUT = 35
QUERY = """PREFIX dct: <http://purl.org/dc/terms/>
PREFIX wd: <http://www.wikidata.org/entity/>
SELECT DISTINCT ?lexeme WHERE { ?lexeme dct:language wd:Q58635 . }
ORDER BY ?lexeme LIMIT 201"""


def lid(value):
    if not isinstance(value, str) or not re.fullmatch(r"L[1-9][0-9]*", value):
        raise ValueError("invalid lexeme identifier")
    return value


def write_json(path, data):
    Path(path).write_text(staging.compact(data) + "\n", encoding="utf-8")


def fetch(url, endpoint, accept="application/json"):
    """Only official endpoints; no credentials, no retries or parallel bursts."""
    expected = urlsplit(endpoint)
    target = urlsplit(url)
    if (target.scheme, target.netloc, target.path) != (expected.scheme, expected.netloc, expected.path):
        raise ValueError("unexpected source endpoint")
    request = Request(url, headers={"User-Agent": wd.USER_AGENT, "Accept": accept,
                                   "Accept-Encoding": "gzip"})
    with urlopen(request, timeout=TIMEOUT) as response:
        final = urlsplit(response.geturl())
        if (final.scheme, final.netloc, final.path) != (expected.scheme, expected.netloc, expected.path):
            raise ValueError("unexpected final source endpoint")
        raw = response.read(MAX_RESPONSE + 1)
        encoding = response.headers.get("Content-Encoding", "").lower()
    if len(raw) > MAX_RESPONSE:
        raise ValueError("compressed source response exceeds limit")
    if encoding == "gzip":
        with gzip.GzipFile(fileobj=io.BytesIO(raw)) as stream:
            body = stream.read(MAX_RESPONSE + 1)
    elif encoding in {"", "identity"}:
        body = raw
    else:
        raise ValueError("unexpected source encoding")
    if len(body) > MAX_RESPONSE:
        raise ValueError("decoded source response exceeds limit")
    return body


def discover(raw, limit=MAX_ENTITIES):
    if type(limit) is not int or not len(wd.PILOT_IDS) <= limit <= MAX_ENTITIES:
        raise ValueError("invalid acquisition limit")
    body = staging.parse(raw)
    bindings = body["results"]["bindings"]
    if not isinstance(bindings, list) or not bindings or len(bindings) > MAX_ENTITIES + 1:
        raise ValueError("unexpected discovery result size")
    found = []
    for row in bindings:
        entity = row["lexeme"]
        if entity.get("type") != "uri":
            raise ValueError("discovery result is not an entity URI")
        m = re.fullmatch(r"https?://www\.wikidata\.org/entity/(L[1-9][0-9]*)", entity["value"])
        if not m:
            raise ValueError("unexpected discovery entity URI")
        found.append(lid(m[1]))
    unique = sorted(set(found), key=lambda x: int(x[1:]))
    selected = list(dict.fromkeys([*wd.PILOT_IDS, *unique]))[:limit]
    return selected, {"returned_rows":len(found), "unique_discovered_ids":len(unique),
                      "duplicate_discovery_rows":len(found)-len(unique),
                      "query_limit_reached":len(found)==MAX_ENTITIES+1,
                      "selection_truncated":len(set([*wd.PILOT_IDS,*unique]))>limit,
                      "pilot_ids_in_discovery":len(set(wd.PILOT_IDS)&set(unique)),
                      "selected_ids":selected}


def decode_batch(raw, ids):
    if len(ids) > BATCH_SIZE or not ids or len(set(ids)) != len(ids):
        raise ValueError("invalid request batch")
    for value in ids:
        lid(value)
    body = staging.parse(raw)
    entities = body.get("entities")
    if body.get("error") or not isinstance(entities, dict) or set(entities) != set(ids):
        raise ValueError("API failed or returned unexpected entity IDs")
    for value in ids:
        e = entities[value]
        if not isinstance(e, dict) or e.get("id") != value or e.get("missing") is not None:
            raise ValueError("missing or mismatched entity: "+value)
    return [entities[value] for value in ids]


def partition(entities):
    accepted, rejected = [], []
    seen = set()
    for entity in entities:
        value = lid(entity["id"])
        if value in seen:
            raise ValueError("duplicate entity: "+value)
        seen.add(value)
        # Reuse the complete staging projection, including its form and
        # gloss validation, so quarantined data cannot abort a good import.
        try:
            item, reason = staging.adapt(entity, {"format":"wikidata-lexeme-jsonl",
                                  "allowed_languages":["pa"]}, len(seen))
            if item is None or reason:
                raise ValueError("entry not indexable: "+str(reason))
            serialized = (staging.compact(entity)+"\n").encode("utf-8")
            if len(serialized) > staging.MAX_LINE:
                raise ValueError("entity exceeds staging line limit")
        except (ValueError, KeyError, TypeError, AttributeError, UnicodeError) as exc:
            rejected.append({"id":value,"lastrevid":entity.get("lastrevid"),
                             "reason":str(exc)[:500],
                             "entity_sha256":staging.digest(staging.compact(entity).encode("utf-8"))})
            continue
        accepted.append(entity)
    return accepted, rejected


def lexical_metrics(path):
    entries, review, base = complete.load()
    db, _ = staging.connect_readonly(path)
    try:
        keys = {k for (k,) in db.execute("SELECT DISTINCT normalized FROM forms")}
        total = db.execute("SELECT count(*) FROM entries").fetchone()[0]
        metrics = {"distinct_external_lookup_keys":len(keys),
                   "baseline_overlap_keys":len(keys & set(base.index)),
                   "external_only_keys":len(keys-set(base.index)),
                   "entries_without_sense_records":db.execute(
                       "SELECT count(*) FROM entries e WHERE NOT EXISTS(SELECT 1 FROM senses s WHERE s.entry_id=e.id)").fetchone()[0],
                   "indexed_form_records_by_script":dict(db.execute("SELECT script,count(*) FROM forms GROUP BY script")),
                   "unique_source_form_ids":len({tag for (raw,) in db.execute("SELECT tags_json FROM forms")
                           for tag in json.loads(raw) if re.fullmatch(r"wikidata:L[1-9][0-9]*-F[1-9][0-9]*",tag)}),
                   "held_form_evidence_keys":sorted(k for k,r in review.items()
                       if r["decision"]=="needs_review" and k in keys)}
        gloss_languages=Counter()
        for (raw,) in db.execute("SELECT glosses_json FROM senses"):
            gloss_languages.update({g["language_code"] for g in json.loads(raw)})
        metrics["sense_records_by_gloss_language"]=dict(sorted(gloss_languages.items()))
        if db.execute("SELECT count(DISTINCT entry_id) FROM forms").fetchone()[0]!=total:
            raise ValueError("an accepted entry has no indexed representation")
    finally:
        db.close()
    # Match tokens, not meanings: do not treat external evidence as gold.
    counts=Counter()
    for line in npud.CORPUS.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        f=line.split("\t")
        if f[0]=="number":
            continue
        if len(f)!=16 or f[14]!="false":
            raise ValueError("unexpected editorial corpus row")
        counts["rows"]+=1
        for field, idx in (("raw",1),("corrected",2)):
            for raw in f[idx].split():
                token=raw
                while token and unicodedata.category(token[0]).startswith("P"):
                    token=token[1:]
                while token and unicodedata.category(token[-1]).startswith("P"):
                    token=token[:-1]
                if not token:
                    continue
                key=npud.normalize(token)
                counts[field+"_tokens"]+=1
                if key in base.index:
                    counts[field+"_baseline_matches"]+=1
                if key in keys:
                    counts[field+"_source_matches"]+=1
                    if key not in base.index:
                        counts[field+"_source_only_matches"]+=1
    metrics["corpus_token_occurrences"]=dict(counts)
    return metrics


def acquire(output, limit=MAX_ENTITIES):
    output=Path(output)
    if output.resolve().is_relative_to(staging.REPO):
        raise ValueError("keep acquired snapshots outside source repository")
    output.mkdir(parents=False,exist_ok=False)
    rawdir=output/"raw"
    rawdir.mkdir()
    query_url=QUERY_API+"?"+urlencode({"query":QUERY,"format":"json"})
    discovery=fetch(query_url,QUERY_API,"application/sparql-results+json")
    (rawdir/"discovery.json").write_bytes(discovery)
    selected, discovery_report=discover(discovery,limit)
    total_bytes=len(discovery)
    receipts=[]
    all_entities=[]
    for offset in range(0,len(selected),BATCH_SIZE):
        ids=selected[offset:offset+BATCH_SIZE]
        url=wd.API+"?"+urlencode({"action":"wbgetentities","ids":"|".join(ids),
                                "format":"json","maxlag":"5"})
        try:
            raw=fetch(url,wd.API)
            total_bytes+=len(raw)
            if total_bytes>MAX_TOTAL:
                raise ValueError("acquisition exceeds total byte budget")
            entities=decode_batch(raw,ids)
        except Exception as exc:
            raise ValueError(f"batch {offset//BATCH_SIZE+1} failed: {exc}") from exc
        name=f"batch-{offset//BATCH_SIZE+1:03d}.json"
        (rawdir/name).write_bytes(raw)
        receipts.append({"filename":name,"request_url":url,"response_sha256":staging.digest(raw),
                         "response_bytes":len(raw),"lexemes":[{"id":e["id"],"lastrevid":e.get("lastrevid")} for e in entities]})
        all_entities.extend(entities)
        print(f"NPUD_BATCH_OK {name} entries={len(ids)} bytes={len(raw)}",flush=True)
        time.sleep(1)
    if len(all_entities)!=len(selected):
        raise ValueError("incomplete source acquisition")
    accepted,rejected=partition(all_entities)
    if not accepted or not set(wd.PILOT_IDS)<={e["id"] for e in accepted}:
        raise ValueError("known six-entry pilot regression")
    write_json(output/"quarantine.json",rejected)
    payload=output/"accepted-lexemes.jsonl"
    with payload.open("wb") as f:
        for e in accepted:
            f.write((staging.compact(e)+"\n").encode("utf-8"))
    pin=staging.sha_file(payload)
    m={"schema_version":1,"source_id":wd.SOURCE,"edition":"batch-"+pin[:24],
       "title":"Wikidata Punjabi structured lexeme bounded batch","source_kind":"external",
       "format":"wikidata-lexeme-jsonl","origin_url":wd.API,
       "retrieved_on":datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
       "license_id":"CC0-1.0","license_evidence":wd.LICENSE,
       "attribution":"Wikidata contributors; structured Lexeme data; original API receipts retained",
       "rights_review":"documented_cc0_policy","rights_review_ref":wd.LICENSE,
       "allowed_languages":["pa"],"gloss_language":"en",
       "payload_sha256":pin,"scope":"local_research_only"}
    write_json(output/"manifest.json",m)
    write_json(output/"receipts.json",{"discovery":{"filename":"discovery.json","request_url":query_url,
                 "response_sha256":staging.digest(discovery),"response_bytes":len(discovery),
                 **discovery_report},"batches":receipts})
    db=output/"staging.sqlite3"
    staging.build(db,[(output/"manifest.json",payload)])
    summary=staging.summary(db)
    if summary["entries"]!=len(accepted):
        raise ValueError("staging entry count mismatch")
    samples=[staging.lookup(db,q,"pa",500) for q in ("ਪਾਣੀ","پاݨی")]
    if any(not any(e["locator"]=="L8370" for e in r["external_review_candidates"]) or
           r["execution_authority"] is not False for r in samples):
        raise ValueError("known cross-script lookup regression")
    write_json(output/"lookup-samples.json",samples)
    report={"revision":REVISION,"source":wd.SOURCE,"retrieved_on":m["retrieved_on"],
            "selected_lexemes":len(selected),"accepted_lexemes":summary["entries"],
            "quarantined_lexemes":len(rejected),"source_senses":summary["senses"],
            "indexed_form_records":summary["forms"],"new_lexemes_beyond_pilot":len(accepted)-len(wd.PILOT_IDS),
            "request_batches":len(receipts),"decoded_source_bytes":total_bytes,
            "payload_sha256":pin,"database_sha256":staging.sha_file(db),
            "discovery_sha256":staging.digest(discovery),"query_limit_reached":discovery_report["query_limit_reached"],
            "selection_truncated":discovery_report["selection_truncated"],
            "lookup_probes_passed":2,"merged_into_editorial_dictionary":0,
            "native_verified":0,"execution_authority":False,"production_approved":False,
            **lexical_metrics(db)}
    write_json(output/"batch-report.json",report)
    return report


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("output",type=Path)
    p.add_argument("--limit",type=int,default=MAX_ENTITIES)
    a=p.parse_args()
    try:
        if not len(wd.PILOT_IDS)<=a.limit<=MAX_ENTITIES:
            raise ValueError("limit outside bounded range")
        npud.emit_json(acquire(a.output,a.limit))
    except Exception as exc:
        message=f"{type(exc).__name__}: {exc}".replace("\r"," ").replace("\n"," ")[:1200]
        print("::error title=Wikidata batch failed::"+message.replace("%","%25"),flush=True)
        raise


if __name__=="__main__":
    main()
