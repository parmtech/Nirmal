import bz2
import hashlib
import io
import json
from pathlib import Path
import tempfile
import unittest

import npud_import as staging
import npud_wikidata as wd
import npud_wikidata_dump as dump
from test_npud_wikidata import entity, package


def array(*entities):
    return b"[\n"+b",\n".join(json.dumps(e,ensure_ascii=False).encode() for e in entities)+b"\n]\n"


class DumpTests(unittest.TestCase):
    def test_complete_array_and_truncation(self):
        e=entity()
        rows=list(dump.iter_array(io.BytesIO(array(e))))
        self.assertEqual(rows[0][0],2)
        self.assertEqual(rows[0][2],e)
        self.assertTrue(rows[0][1].endswith(b"\n"))
        for raw in (b"[\n",array(e)[:-2],b"[\n"+json.dumps(e).encode()+b",\n]\n",
                    array(e)+b"{}\n",b"[\n{}\n]\n"):
            with self.assertRaises(ValueError):
                list(dump.iter_array(io.BytesIO(raw)))

    def test_missing_revision_is_dump_only(self):
        e=entity()
        del e["lastrevid"]
        with self.assertRaises(ValueError):
            wd.project(e)
        self.assertEqual(wd.project(e,require_revision=False)["record_id"],e["id"])
        e["lastrevid"]=-1
        with self.assertRaises(ValueError):
            wd.project(e,require_revision=False)

    def test_publisher_checksum(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/"dump.bz2"
            raw=bz2.compress(array(entity()))
            p.write_bytes(raw)
            result=dump.verify_dump(p,len(raw),hashlib.sha1(raw).hexdigest())
            self.assertEqual(result["compressed_sha256"],hashlib.sha256(raw).hexdigest())
            with self.assertRaises(ValueError):
                dump.verify_dump(p,len(raw),"0"*40)
            with self.assertRaises(ValueError):
                dump.verify_dump(p,len(raw)+1,hashlib.sha1(raw).hexdigest())

    def test_extract_filter_quarantine_and_original_bytes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            e=entity()
            other=entity()
            other["id"]="L1000001"
            other["language"]="Q1860"
            bad=entity()
            bad["id"]="L1000002"
            bad["lemmas"]={}
            raw=array(e,other,bad)
            p=root/"input.bz2"
            p.write_bytes(bz2.compress(raw))
            report=dump.extract(p,root)
            self.assertEqual((report["scanned_lexemes_all_languages"],report["target_lexemes"],
                              report["accepted_lexemes"],report["quarantined_lexemes"]),(3,2,1,1))
            self.assertEqual(report["selected_ids"],sorted([e["id"],bad["id"]]))
            original=(root/"target-source-lines.txt").read_bytes()
            for receipt in json.loads((root/"source-receipts.json").read_text()):
                start=receipt["byte_offset"]
                line=original[start:start+receipt["line_bytes"]]
                self.assertEqual(staging.digest(line),receipt["line_sha256"])
                self.assertIn(line,raw)
            self.assertEqual(staging.parse((root/"accepted-lexemes.jsonl").read_bytes()),e)
            p.write_bytes(bz2.compress(array(e,e)))
            with self.assertRaises(ValueError):
                dump.extract(p,root)

    def test_dump_manifest_and_stage_without_revision(self):
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            e=entity()
            del e["lastrevid"]
            m,p=package(root,e,source_id=dump.SOURCE,
                        format="wikidata-lexeme-dump-jsonl",origin_url=dump.ORIGIN)
            db=root/"stage.sqlite3"
            staging.build(db,[(m,p)])
            self.assertEqual(staging.lookup(db,"ਪਰਖ","pa")["total_external_entries"],1)
            bad=json.loads(m.read_text())
            bad["origin_url"]=wd.API
            m.write_text(json.dumps(bad))
            with self.assertRaises(ValueError):
                staging.build(root/"bad.sqlite3",[(m,p)])


if __name__=="__main__":
    unittest.main()
