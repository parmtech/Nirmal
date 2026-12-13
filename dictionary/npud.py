#!/usr/bin/env python3
"""Offline, non-authorizing Punjabi dictionary. Standard library only."""
import argparse
from collections import Counter, defaultdict
import hashlib
import json
from pathlib import Path
import unicodedata

ROOT = Path(__file__).resolve().parent
CORPUS = ROOT.parent / "compiler/tests/fixtures/dialect-forms-2752.tsv"
SOURCE = "npud_seed"
SCHEMA = 1
EXPECTED = {"seed.tsv": "4a7a8b039356d1c2ee08b9e20fe11d7be6bbed1d646bcf693535e7377509390d",
            "seed_pa_glosses.tsv": "b3d29dcaf84e2fde3bbc5072df9ac530127b2d6399b63406ad6a3891ee569246"}


def normalize(text):
    """Lexical lookup only: never apply this to identifiers or filesystem paths."""
    return unicodedata.normalize("NFC", unicodedata.normalize(
        "NFC", " ".join(text.split())).casefold())


def script(text):
    found = set()
    for c in text:
        if not (c.isalpha() or unicodedata.category(c).startswith("M")):
            continue
        n = ord(c)
        if 0x0A00 <= n <= 0x0A7F:
            found.add("Guru")
        elif (0x0600 <= n <= 0x06FF or 0x0750 <= n <= 0x077F
              or 0x08A0 <= n <= 0x08FF):
            found.add("Arab")
        elif 0x0900 <= n <= 0x097F:
            found.add("Deva")
        elif "LATIN" in unicodedata.name(c, ""):
            found.add("Latn")
        else:
            found.add("Zzzz")
    return "+".join(sorted(found)) if found else "Zyyy"


def seed_rows(root, name, width):
    data = (root / name).read_bytes()
    if hashlib.sha256(data).hexdigest() != EXPECTED[name]:
        raise ValueError("unreviewed change to pinned editorial input: " + name)
    for line in data.decode("utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        fields = line.split("|")
        if len(fields) != width:
            raise ValueError("bad source row width: " + name)
        yield fields


def load_entries(root=ROOT):
    root = Path(root)
    manifest = json.loads((root / "sources.json").read_text(encoding="utf-8"))
    if manifest["schema_version"] != SCHEMA or manifest["production_approved"] is not False:
        raise ValueError("unexpected manifest policy")
    if {k: v["sha256"] for k, v in manifest["files"].items()} != EXPECTED:
        raise ValueError("manifest/source pin disagreement")
    glosses = {}
    for head, en, pa in seed_rows(root, "seed_pa_glosses.tsv", 3):
        if not head or not en or not pa or (head, en) in glosses:
            raise ValueError("invalid or duplicate Punjabi gloss")
        glosses[(head, en)] = pa
    entries = []
    used = set()
    for row, (head, roman, shah, pos, domain, en) in enumerate(
            seed_rows(root, "seed.tsv", 6), 1):
        if not all((head, pos, domain, en)) or script(head) != "Guru":
            raise ValueError("invalid seed sense")
        key = (head, en)
        pa = glosses.get(key)
        if pa:
            used.add(key)
        # Preserve original seed identity algorithm, including source locator.
        locator = f"seed:{row}"
        identity = json.dumps([SOURCE, locator, head, pos, en, pa],
                              ensure_ascii=False, separators=(",", ":"))
        sense_id = "npud-" + hashlib.sha256(identity.encode("utf-8")).hexdigest()[:24]
        forms = [{"text": head, "script": "Guru", "kind": "headword"}]
        for value, expected_script in [(roman, "Latn"), (shah, "Arab")]:
            for form in value.split(",") if value else []:
                if not form or script(form) != expected_script:
                    raise ValueError(f"unexpected alias script {locator}: {form!r}")
                forms.append({"text": form, "script": expected_script,
                              "kind": "editorial_candidate"})
        entries.append(dict(id=sense_id, headword=head, lemma=head, pos=pos,
                            gloss_en=en, gloss_pa=pa, domain=domain,
                            language_code="pa", regional_labels=[],
                            source_id=SOURCE, locator=locator,
                            review_status="editorial_draft", executable=False,
                            forms=forms))
    if used != set(glosses):
        raise ValueError("unmatched Punjabi gloss")
    if len(entries) != 279 or len({e["id"] for e in entries}) != len(entries):
        raise ValueError("seed count or identity mismatch")
    return entries


class Lexicon:
    def __init__(self, entries):
        self.entries = tuple(entries)
        self.index = defaultdict(dict)
        for e in self.entries:
            if e["executable"] is not False:
                raise ValueError("dictionary may not grant execution")
            for form in e["forms"]:
                key = normalize(form["text"])
                if not key:
                    raise ValueError("empty lexical form")
                self.index[key].setdefault(e["id"], (e, []))[1].append(form)

    def lookup(self, text):
        """Return all senses and matching forms; never rank by execution intent."""
        return [{"entry": e, "matched_forms": forms}
                for e, forms in self.index.get(normalize(text), {}).values()]

    def summary(self):
        aliases = Counter(f["script"] for e in self.entries for f in e["forms"]
                          if f["kind"] != "headword")
        return {"schema_version": SCHEMA, "senses": len(self.entries),
                "headwords": len({e["headword"] for e in self.entries}),
                "punjabi_glosses": sum(e["gloss_pa"] is not None for e in self.entries),
                "alias_links": sum(aliases.values()), "alias_scripts": dict(aliases),
                "normalized_lookup_keys": len(self.index),
                "ambiguous_lookup_keys": sum(len(v) > 1 for v in self.index.values()),
                "external_records": 0, "approved_entries": 0, "executable_entries": 0}


def corpus_audit(lexicon, corpus=CORPUS):
    """Report token gaps, not missing lemmas or whole-language coverage."""
    unmatched = defaultdict(lambda: {"count": 0, "rows": set(), "surfaces": set()})
    matched = Counter()
    counts = Counter()
    with Path(corpus).open(encoding="utf-8", newline="") as source:
        header = None
        for line in source:
            if line.startswith("#"):
                continue
            fields = line.rstrip("\r\n").split("\t")
            if header is None:
                header = fields
                if not {"number", "raw_original", "corrected_surface",
                        "runtime_executable"}.issubset(header):
                    raise ValueError("unexpected corpus schema")
                continue
            if len(fields) != len(header):
                raise ValueError("corpus field count mismatch")
            row = dict(zip(header, fields))
            if row["runtime_executable"] != "false":
                raise ValueError("editorial corpus must not execute")
            counts["rows"] += 1
            for field in ("raw_original", "corrected_surface"):
                for raw in row[field].split():
                    # Strip punctuation from boundaries only, retain internal
                    # hyphens and marks. This is not morphology or segmentation.
                    token = raw
                    while token and unicodedata.category(token[0]).startswith("P"):
                        token = token[1:]
                    while token and unicodedata.category(token[-1]).startswith("P"):
                        token = token[:-1]
                    if not token:
                        continue
                    key = normalize(token)
                    counts[field + "_tokens"] += 1
                    if lexicon.lookup(token):
                        matched[field] += 1
                    else:
                        gap = unmatched[(field, key)]
                        gap["count"] += 1
                        gap["rows"].add(int(row["number"]))
                        gap["surfaces"].add(token)
    return {"status": "editorial_review_only", "counts": dict(counts),
            "matched_exact_token_occurrences": dict(matched),
            "unmatched_key_count_by_field": dict(Counter(k[0] for k in unmatched)),
            "gaps": [{"field": f, "normalized": k, "occurrences": v["count"],
                      "row_ids": sorted(v["rows"]), "observed_surfaces": sorted(v["surfaces"])}
                     for (f, k), v in sorted(unmatched.items())]}


def emit_json(value):
    print(json.dumps(value, ensure_ascii=False, sort_keys=True, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("summary")
    lookup = sub.add_parser("lookup")
    lookup.add_argument("text")
    sub.add_parser("export-jsonl")
    audit = sub.add_parser("audit-corpus")
    audit.add_argument("--corpus", type=Path, default=CORPUS)
    args = parser.parse_args()
    entries = load_entries()
    lexicon = Lexicon(entries)
    if args.command == "lookup":
        emit_json(lexicon.lookup(args.text))
    elif args.command == "summary":
        emit_json(lexicon.summary())
    elif args.command == "audit-corpus":
        emit_json(corpus_audit(lexicon, args.corpus))
    else:
        for e in entries:
            print(json.dumps(e, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
