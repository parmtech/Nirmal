import json
from pathlib import Path
import tempfile
import unittest

import npud_import as staging
import npud_wikidata as wd
import npud_wikidata_batch as batch
from test_npud_wikidata import entity


def binding(lid):
    return {"lexeme":{"type":"uri","value":"http://www.wikidata.org/entity/"+lid}}


def discovery(ids):
    return json.dumps({"results":{"bindings":[binding(x) for x in ids]}}).encode()


class BatchTests(unittest.TestCase):
    def test_bounded_discovery_deduplicates_preserves_pilot(self):
        ids=["L1000000","L1000001","L1000001",wd.PILOT_IDS[0],"L1"]
        selected,report=batch.discover(discovery(ids),8)
        self.assertEqual(len(selected),8)
        self.assertEqual(selected[:6],list(wd.PILOT_IDS))
        self.assertEqual(len(set(selected)),8)
        self.assertEqual(report["duplicate_discovery_rows"],1)
        self.assertTrue(report["selection_truncated"])

    def test_invalid_discovery_rejected(self):
        for ids in ([],["Q58635"],["L0"]):
            with self.assertRaises(ValueError):
                batch.discover(discovery(ids))
        with self.assertRaises(ValueError):
            batch.discover(discovery(["L1"]),201)

    def test_response_ids_must_match(self):
        e=entity()
        raw=json.dumps({"entities":{e["id"]:e}}).encode()
        self.assertEqual(batch.decode_batch(raw,[e["id"]]),[e])
        with self.assertRaises(ValueError):
            batch.decode_batch(raw,["L1"])
        with self.assertRaises(ValueError):
            batch.decode_batch(raw,[e["id"],e["id"]])

    def test_quarantine_preserves_identity_and_reason(self):
        good=entity()
        bad=entity()
        bad["id"]="L1000000"
        bad["language"]="Q1860"
        accepted,rejected=batch.partition([good,bad])
        self.assertEqual(accepted,[good])
        self.assertEqual(rejected[0]["id"],bad["id"])
        self.assertIn("Punjabi",rejected[0]["reason"])
        self.assertEqual(rejected[0]["entity_sha256"],staging.digest(staging.compact(bad).encode()))
        with self.assertRaises(ValueError):
            batch.partition([good,good])

    def test_budget_and_repository_boundary(self):
        with self.assertRaises(ValueError):
            batch.acquire(staging.REPO/"forbidden")
        with self.assertRaises(ValueError):
            batch.fetch("https://example.invalid/source",wd.API)

    def test_full_metrics_on_synthetic_staging(self):
        from test_npud_wikidata import package
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            e=entity()
            m,p=package(root,e)
            db=root/"stage.sqlite3"
            staging.build(db,[(m,p)])
            report=batch.lexical_metrics(db)
            self.assertGreaterEqual(report["distinct_external_lookup_keys"],3)
            self.assertEqual(report["unique_source_form_ids"],1)
            self.assertEqual(report["entries_without_sense_records"],0)
            self.assertEqual(report["corpus_token_occurrences"]["rows"],2752)


if __name__=="__main__":
    unittest.main()
