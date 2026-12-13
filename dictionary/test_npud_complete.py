import hashlib
from pathlib import Path
import shutil
import sqlite3
import tempfile
import unittest

import npud
import npud_expansion as ex
import npud_complete as co


class CompletionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries, cls.review, cls.lex = co.load()
        cls.old, cls.old_review, cls.old_lex = ex.load()

    def test_complete_bilingual_overlay(self):
        report = co.summary(self.entries, self.review, self.lex)
        self.assertEqual(report["senses"], 341)
        self.assertEqual(report["bilingual_senses"], 341)
        self.assertEqual(report["punjabi_glosses"], 341)
        self.assertEqual(report["headwords"], 333)
        self.assertEqual(report["alias_links"], 926)
        self.assertEqual(report["normalized_lookup_keys"], 1226)
        self.assertEqual(report["added_punjabi_glosses"], 201)
        self.assertEqual(report["executable_entries"], 0)
        self.assertEqual(report["approved_entries"], 0)
        self.assertFalse(report["production_approved"])
        self.assertEqual(self.old_review, self.review)

    def test_previous_ids_and_existing_definitions_preserved(self):
        changes = 0
        for previous, current in zip(self.old, self.entries):
            self.assertEqual(previous["id"], current["id"])
            self.assertEqual(previous["forms"], current["forms"])
            self.assertEqual(previous["gloss_en"], current["gloss_en"])
            self.assertEqual(previous["source_id"], current["source_id"])
            if previous["gloss_pa"]:
                self.assertEqual(previous["gloss_pa"], current["gloss_pa"])
                self.assertNotIn("gloss_pa_provenance", current)
            else:
                changes += 1
                self.assertEqual(current["gloss_pa_provenance"]["source_id"], co.SOURCE)
                self.assertEqual(current["gloss_pa_provenance"]["source_sha256"], co.PIN)
                self.assertTrue(current["gloss_pa"])
        self.assertEqual(changes, 201)

    def test_homographs_stay_distinct(self):
        for q in ("ਖਾਣਾ","ਤੇ","ਦੇ","ਚਾਹ","ਕੱਲ੍ਹ","ਕਰਕੇ"):
            found = self.lex.lookup(q)
            self.assertGreaterEqual(len(found), 2)
            self.assertEqual(len({r["entry"]["id"] for r in found}), len(found))
            self.assertTrue(all(r["entry"]["gloss_pa"] for r in found))
        for key, record in self.review.items():
            if record["decision"] == "needs_review":
                self.assertEqual(self.lex.lookup(key), [])

    def test_tampered_completion_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for n in ("seed.tsv","seed_pa_glosses.tsv","sources.json",
                      "expansion.tsv","form_review.tsv","expansion_sources.json",
                      "seed_pa_gloss_completion.tsv","completion_sources.json"):
                shutil.copyfile(co.ROOT/n,root/n)
            with (root/"seed_pa_gloss_completion.tsv").open("ab") as f:
                f.write(b"\n")
            with self.assertRaises(ValueError):
                co.load(root)

    def test_sqlite_full_lookup_parity_and_review(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp)/"dictionary.sqlite3"
            co.build_database(path,self.entries,self.review,self.lex)
            keys = set(self.lex.index) | set(self.review)
            self.assertEqual(len(keys), 1240)
            for key in sorted(keys):
                self.assertEqual(co.sqlite_lookup(path,key),ex.lookup(self.lex,self.review,key),key)
            for query in ("  KHOLHNA  ","' OR 1=1 --","unlisted.txt",""):
                self.assertEqual(co.sqlite_lookup(path,query),ex.lookup(self.lex,self.review,query))
            db=sqlite3.connect(path)
            try:
                self.assertEqual(db.execute("PRAGMA integrity_check").fetchall(),[("ok",)])
                self.assertEqual(db.execute("PRAGMA foreign_key_check").fetchall(),[])
                self.assertEqual(db.execute("SELECT count(*) FROM senses").fetchone()[0],341)
                self.assertEqual(db.execute("SELECT count(*) FROM forms").fetchone()[0],1267)
                self.assertEqual(db.execute("SELECT count(*) FROM senses WHERE executable!=0").fetchone()[0],0)
                with self.assertRaises(sqlite3.IntegrityError):
                    db.execute("UPDATE senses SET executable=1")
            finally:
                db.close()

    def test_snapshot_no_overwrite(self):
        with tempfile.TemporaryDirectory() as tmp:
            p=Path(tmp)/"lex.sqlite"
            co.build_database(p,self.entries,self.review,self.lex)
            digest=hashlib.sha256(p.read_bytes()).digest()
            with self.assertRaises(FileExistsError):
                co.build_database(p,self.entries,self.review,self.lex)
            self.assertEqual(hashlib.sha256(p.read_bytes()).digest(),digest)


if __name__ == "__main__":
    unittest.main()
