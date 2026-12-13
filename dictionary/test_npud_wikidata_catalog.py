import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import npud_import as staging
import npud_wikidata_catalog as catalog
import npud_wikidata as wd
from test_npud_wikidata import entity, package


def binding(lid):
    return {"lexeme":{"type":"uri","value":"http://www.wikidata.org/entity/"+lid}}


def rows(ids):
    return json.dumps({"results":{"bindings":[binding(x) for x in ids]}}).encode()


class CatalogTests(unittest.TestCase):
    def test_catalog_numeric_sort_and_duplicate_rejection(self):
        self.assertEqual(catalog.parse_catalog(rows(["L10","L2"])) ,(["L2","L10"],False))
        for bad in ([],["L1","L1"],["Q1"]):
            with self.assertRaises(ValueError):
                catalog.parse_catalog(rows(bad))

    def test_selection_does_not_refetch_prior(self):
        self.assertEqual(catalog.select_new(["L1","L2","L3"],{"L1"},1),["L2"])
        self.assertEqual(catalog.select_new(["L1"],{"L1"},400),[])
        with self.assertRaises(ValueError):
            catalog.select_new([],set(),401)

    def test_catalog_limit_is_not_completeness(self):
        with mock.patch.object(catalog,"CATALOG_LIMIT",2):
            self.assertTrue(catalog.parse_catalog(rows(["L1","L2"]))[1])

    def test_prior_byte_and_entity_reconciliation(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            (root/"raw").mkdir()
            e=entity()
            manifest,payload=package(root,e)
            payload.rename(root/"accepted-lexemes.jsonl")
            pin=staging.sha_file(root/"accepted-lexemes.jsonl")
            raw=json.dumps({"entities":{e["id"]:e}},ensure_ascii=False).encode()
            discovery=rows([e["id"]])
            dp=staging.digest(discovery)
            (root/"raw"/"discovery.json").write_bytes(discovery)
            (root/"raw"/"batch-001.json").write_bytes(raw)
            receipts={"discovery":{"response_sha256":dp},"batches":[{
                "filename":"batch-001.json","response_sha256":staging.digest(raw),
                "response_bytes":len(raw),"lexemes":[{"id":e["id"],"lastrevid":e["lastrevid"]}]}]}
            (root/"receipts.json").write_text(json.dumps(receipts))
            found,_,_=catalog.prior_snapshot(root,pin,dp,1)
            self.assertEqual(found,{e["id"]:e})
            # Tampering with source response must fail even if the receipt is unchanged.
            (root/"raw"/"batch-001.json").write_bytes(raw+b" ")
            with self.assertRaises(ValueError):
                catalog.prior_snapshot(root,pin,dp,1)

    def test_raw_hash_pin_cannot_be_bypassed(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"record"
            path.write_bytes(b"test")
            self.assertEqual(catalog.read_pinned(path,staging.digest(b"test")),b"test")
            with self.assertRaises(ValueError):
                catalog.read_pinned(path,"0"*64)


if __name__=="__main__":
    unittest.main()
