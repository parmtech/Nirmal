import hashlib
import json
from pathlib import Path
import tempfile
import unittest

import npud_import as imp
import npud_wikidata as wd

# Synthetic structured entity with source-model shape. Real source testing
# is a separate bounded pilot job and never replaced by this fixture.
def entity():
    return {
        "id": "L999999", "type": "lexeme", "language": "Q58635",
        "lexicalCategory": "Q1084", "lastrevid": 100,
        "lemmas": {"pa": {"language":"pa","value":"ਪਰਖ"},
                   "pnb": {"language":"pnb","value":"پرکھ"}},
        "forms": [{"id":"L999999-F1",
                   "representations":{"pa":{"language":"pa","value":"ਪਰਖਾਂ"}},
                   "grammaticalFeatures":["Q146786"],"claims":{}}],
        "senses": [{"id":"L999999-S1","glosses":{"en":{"language":"en","value":"Synthetic test gloss"}}},
                   {"id":"L999999-S2","glosses":{}}],
        "claims":{}
    }

def package(root, e, **changes):
    raw = (imp.compact(e)+"\n").encode()
    payload = root/"lexemes.jsonl"
    payload.write_bytes(raw)
    m = {"schema_version":1,"source_id":wd.SOURCE,"edition":"synthetic-test",
         "title":"Synthetic projection test","source_kind":"external",
         "format":"wikidata-lexeme-jsonl","origin_url":wd.API,
         "retrieved_on":"2026-12-13","license_id":"CC0-1.0",
         "license_evidence":wd.LICENSE,"attribution":"Synthetic test fixture only",
         "rights_review":"documented_cc0_policy","rights_review_ref":wd.LICENSE,
         "allowed_languages":["pa"],"gloss_language":"en",
         "payload_sha256":hashlib.sha256(raw).hexdigest(),"scope":"local_research_only"}
    m.update(changes)
    manifest = root/"manifest.json"
    manifest.write_text(json.dumps(m),encoding="utf-8")
    return manifest,payload


class WikidataTests(unittest.TestCase):
    def test_projection_preserves_source_identity_and_forms(self):
        e = entity()
        p = wd.project(e)
        self.assertEqual(p["record_id"], e["id"])
        self.assertEqual(p["headword"],"ਪਰਖ")
        self.assertEqual(p["language_code"],"pa")
        self.assertEqual(p["pos"],"Q1084")
        self.assertEqual([s["sense_id"] for s in p["senses"]],["L999999-S1","L999999-S2"])
        self.assertEqual(p["senses"][1]["glosses"],[])
        self.assertTrue(any("feature:Q146786" in f["tags"] for f in p["forms"]))

    def test_staging_lookup_cross_script_without_approval(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            db=root/"test.sqlite3"
            spec=package(root,entity())
            imp.build(db,[spec])
            for q in ("ਪਰਖ","پرکھ","ਪਰਖਾਂ"):
                result=imp.lookup(db,q,"pa")
                self.assertEqual(result["total_external_entries"],1)
                x=result["external_review_candidates"][0]
                self.assertEqual(x["locator"],"L999999")
                self.assertFalse(x["executable"])
                self.assertEqual(x["review_status"],"source_unverified")
                self.assertEqual(len(x["candidate_senses"]),2)
                self.assertFalse(result["production_approved"])

    def test_source_private_use_tags_preserved(self):
        e=entity()
        tag="pnb-x-Q112887037"
        e["forms"][0]["representations"][tag]={"language":tag,"value":"پرکھ"}
        e["senses"][0]["glosses"][tag]={"language":tag,"value":"پرکھ"}
        p=wd.project(e)
        self.assertTrue(any("source-language:"+tag in f["tags"] for f in p["forms"]))
        self.assertTrue(any(g["language_code"]==tag for g in p["senses"][0]["glosses"]))
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            db=root/"test.sqlite3"
            imp.build(db,[package(root,e)])
            record=imp.lookup(db,"پرکھ","pa")["external_review_candidates"][0]
            self.assertTrue(any("source-language:"+tag in f["source_tags"] for f in record["matched_forms"]))
            self.assertTrue(any(g["language_code"]==tag for g in record["candidate_senses"][0]["glosses"]))
        with self.assertRaises(ValueError):
            wd.source_language_tag("pnb x Q123")

    def test_wrong_language_and_form_identity_rejected(self):
        for key,value in (("language","Q1860"),("lastrevid",None),("type","item")):
            e=entity()
            e[key]=value
            with self.assertRaises(ValueError):
                wd.project(e)
        e=entity()
        e["forms"][0]["id"]="L1-F1"
        with self.assertRaises(ValueError):
            wd.project(e)

    def test_cc0_exception_is_narrow(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            for changes in ({"license_id":"unknown"},{"origin_url":"https://example.invalid"},
                            {"rights_review":"pending"},{"license_evidence":"https://example.invalid/license"},
                            {"source_id":"some-other-source"},{"allowed_languages":["pa","skr"]},
                            {"format":"npud-jsonl-v1"}):
                spec=package(root,entity(),**changes)
                with self.assertRaises(ValueError):
                    imp.build(root/"reject.sqlite3",[spec])
                self.assertFalse((root/"reject.sqlite3").exists())


if __name__=="__main__":
    unittest.main()
