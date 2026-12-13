import hashlib
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest

import npud_import as imp


def row(rid="a", word="ਖੋਲ੍ਹਣਾ", lang="pa"):
    return {"record_id":rid,"language_code":lang,"headword":word,"pos":"verb",
            "senses":[{"sense_id":"1","glosses":[{"language_code":"en","text":"Synthetic test definition"}]}],
            "forms":[{"text":"kholhna","tags":["romanization"]}]}


def package(root, name, records, fmt="npud-jsonl-v1", **changes):
    data=root/(name+".jsonl")
    raw=b"".join((json.dumps(r,ensure_ascii=False)+"\n").encode() for r in records)
    data.write_bytes(raw)
    m={"schema_version":1,"source_id":name,"edition":"fixture-1","title":"Synthetic local test",
       "source_kind":"synthetic_test","format":fmt,"origin_url":"https://example.invalid/source",
       "retrieved_on":"2026-12-13","license_id":"CC0-1.0",
       "license_evidence":"https://example.invalid/license","attribution":"Original synthetic fixture",
       "rights_review":"reviewed_for_local_staging","rights_review_ref":"test-only",
       "allowed_languages":["pa","pnb","hno","hnd","skr"],"gloss_language":"en",
       "payload_sha256":hashlib.sha256(raw).hexdigest(),"scope":"local_research_only"}
    m.update(changes)
    manifest=root/(name+".json")
    manifest.write_text(json.dumps(m),encoding="utf-8")
    return manifest,data


class ImportTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)
        self.db=self.root/"stage.sqlite3"

    def test_two_sources_keep_identity_and_ambiguity(self):
        a=row()
        a["senses"].append({"sense_id":"2","glosses":[{"language_code":"pa","text":"ਪਰਖ ਲਈ ਦੂਜਾ ਅਰਥ"}]})
        one=package(self.root,"source-a",[a])
        two=package(self.root,"source-b",[row()])
        imp.build(self.db,[one,two])
        result=imp.lookup(self.db,"KHOLHNA")
        self.assertEqual(len(result["external_review_candidates"]),2)
        self.assertEqual(sorted(len(x["candidate_senses"]) for x in result["external_review_candidates"]),[1,2])
        self.assertTrue(result["baseline_matches"])
        self.assertFalse(result["execution_authority"])
        self.assertTrue(all(x["executable"] is False for x in result["external_review_candidates"]))
        self.assertEqual({x["source"]["source_id"] for x in result["external_review_candidates"]},{"source-a","source-b"})
        another=self.root/"again.sqlite3"
        imp.build(another,[two,one])
        self.assertEqual(result,imp.lookup(another,"KHOLHNA"))
        s=imp.summary(self.db)
        self.assertEqual((s["entries"],s["senses"],s["forms"]),(2,3,4))

    def test_wiktextract_separate_tracks_and_source_forms(self):
        records=[
            {"word":"ਕਿਤਾਬ","lang_code":"pa","pos":"noun",
             "senses":[{"glosses":["Synthetic book sense"],"tags":["test"]}, {"glosses":["Synthetic second sense"]}],
             "forms":[{"form":"kitab","tags":["romanization"]},{"form":"-","tags":[]},{"form":"table metadata","tags":["table-tags"]}]},
            {"word":"ਕਿਤਾਬ","lang_code":"pnb","pos":"noun","senses":[{"glosses":["Synthetic western track"]}]},
            {"word":"ਕਿਤਾਬ","lang_code":"hno","pos":"noun","senses":[{"glosses":["Synthetic Hindko track"]}]},
            {"word":"ਕਿਤਾਬ","lang_code":"hnd","pos":"noun","senses":[{"glosses":["Synthetic southern Hindko track"]}]},
            {"word":"ਕਿਤਾਬ","lang_code":"skr","pos":"noun","senses":[{"glosses":["Synthetic Saraiki track"]}]},
            {"word":"book","lang_code":"en","pos":"noun","senses":[{"glosses":["Excluded language"]}]},
            {"redirect":"target","title":"redirect"}
        ]
        spec=package(self.root,"wiki-fixture",records,fmt="wiktextract-jsonl")
        imp.build(self.db,[spec])
        result=imp.lookup(self.db,"ਕਿਤਾਬ")
        self.assertEqual({x["language_code"] for x in result["external_review_candidates"]},{"pa","pnb","hno","hnd","skr"})
        one=imp.lookup(self.db,"kitab","pa")
        self.assertEqual(len(one["external_review_candidates"]),1)
        self.assertEqual(len(one["external_review_candidates"][0]["candidate_senses"]),2)
        self.assertEqual(one["external_review_candidates"][0]["matched_forms"][0]["scope"],"entry")
        self.assertEqual(imp.lookup(self.db,"table metadata")["total_external_entries"],0)
        counts=imp.summary(self.db)["sources"][0]["counts"]
        self.assertEqual((counts["outside_language"],counts["redirect"],counts["unindexed_source_forms"]),(1,1,2))

    def test_original_raw_bytes_and_no_definition_fabrication(self):
        a=row(word="ਟੈਸਟ")
        a["senses"]=[]
        a["executable"]=True
        a["review_status"]="approved"
        spec=package(self.root,"raw-fixture",[a])
        imp.build(self.db,[spec])
        raw=spec[1].read_bytes()
        with sqlite3.connect(self.db) as db:
            self.assertEqual(db.execute("SELECT raw_line,raw_sha256 FROM entries").fetchone(),(raw,hashlib.sha256(raw).hexdigest()))
            self.assertEqual(db.execute("PRAGMA integrity_check").fetchall(),[("ok",)])
            self.assertEqual(db.execute("PRAGMA foreign_key_check").fetchall(),[])
        x=imp.lookup(self.db,"ਟੈਸਟ")["external_review_candidates"][0]
        self.assertFalse(x["executable"])
        self.assertEqual(x["review_status"],"source_unverified")
        self.assertEqual(x["candidate_senses"],[])

    def test_held_forms_are_evidence_only(self):
        spec=package(self.root,"held-fixture",[row(word="ਕਰੇਸਾਂ")])
        imp.build(self.db,[spec])
        x=imp.lookup(self.db,"ਕਰੇਸਾਂ")
        self.assertEqual(x["baseline_matches"],[])
        self.assertEqual(x["form_review"]["decision"],"needs_review")
        self.assertEqual(len(x["external_review_candidates"]),1)
        self.assertFalse(x["execution_authority"])

    def test_rights_gate_and_hash_mismatch(self):
        for changes in ({"rights_review":"pending"},{"license_id":"unknown"},
                        {"scope":"public_release"},{"license_evidence":""},
                        {"payload_sha256":"0"*64},{"source_id":"npud_seed"}):
            spec=package(self.root,"bad",[row()],**changes)
            with self.assertRaises(ValueError):
                imp.build(self.db,[spec])
            self.assertFalse(self.db.exists())
        self.assertEqual(list(self.root.glob(".npud-stage-*")),[])

    def test_duplicates_and_malformed_input_are_atomic(self):
        one=package(self.root,"duplicate",[row(),row()])
        with self.assertRaises(ValueError):
            imp.build(self.db,[one])
        self.assertFalse(self.db.exists())
        one=package(self.root,"duplicate",[row()])
        with self.assertRaises(sqlite3.IntegrityError):
            imp.build(self.db,[one,one])
        self.assertFalse(self.db.exists())
        raw=b'{"record_id":"a","record_id":"b"}\n'
        one[1].write_bytes(raw)
        m=json.loads(one[0].read_text())
        m["payload_sha256"]=hashlib.sha256(raw).hexdigest()
        one[0].write_text(json.dumps(m))
        with self.assertRaisesRegex(ValueError,"duplicate JSON key"):
            imp.build(self.db,[one])
        self.assertFalse(self.db.exists())

    def test_no_overwrite_or_public_repo_output(self):
        spec=package(self.root,"safe",[row()])
        imp.build(self.db,[spec])
        original=self.db.read_bytes()
        with self.assertRaises(FileExistsError):
            imp.build(self.db,[spec])
        self.assertEqual(self.db.read_bytes(),original)
        with self.assertRaises(ValueError):
            imp.build(imp.REPO/"do-not-create.sqlite3",[spec])

    def test_query_limits_and_parameterization(self):
        spec=package(self.root,"query-fixture",[row(str(i)) for i in range(8)])
        imp.build(self.db,[spec])
        result=imp.lookup(self.db,"kholhna",limit=3)
        self.assertTrue(result["truncated"])
        self.assertEqual(result["total_external_entries"],8)
        self.assertEqual(len(result["external_review_candidates"]),3)
        self.assertEqual(imp.lookup(self.db,"' OR 1=1 --")["total_external_entries"],0)
        self.assertEqual(imp.lookup(self.db,"kholhna","skr")["total_external_entries"],0)
        with self.assertRaises(ValueError):
            imp.lookup(self.db,"kholhna",limit=0)

    def test_streaming_scale_10000_synthetic_entries(self):
        # A generated fixture tests the importer, not actual language coverage.
        spec=package(self.root,"bulk-fixture",[row(str(i),"ਪਰਖ"+str(i)) for i in range(10000)])
        imp.build(self.db,[spec])
        result=imp.summary(self.db)
        self.assertEqual((result["entries"],result["senses"],result["forms"]),(10000,10000,20000))
        self.assertEqual(imp.lookup(self.db,"ਪਰਖ9999")["total_external_entries"],1)
        print("NPUD_STAGING_SCALE synthetic_entries=10000 senses=10000 forms=20000 external_source_records=0")


if __name__=="__main__":
    unittest.main()
