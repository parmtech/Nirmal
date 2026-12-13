import json
from pathlib import Path
import shutil
import tempfile
import unittest
import unicodedata
import npud


class DictionaryTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries = npud.load_entries()
        cls.lexicon = npud.Lexicon(cls.entries)

    def test_counts_and_pins(self):
        s = self.lexicon.summary()
        self.assertEqual(s["senses"], 279)
        self.assertEqual(s["headwords"], 274)
        self.assertEqual(s["punjabi_glosses"], 78)
        self.assertEqual(s["alias_scripts"], {"Latn": 432, "Arab": 273})
        self.assertEqual(s["alias_links"], 705)
        self.assertEqual(s["external_records"], 0)
        self.assertEqual(s["approved_entries"], 0)
        self.assertEqual(s["executable_entries"], 0)
        self.assertEqual(len({e["id"] for e in self.entries}), 279)

    def test_cross_script_lookup_and_ambiguity(self):
        for query in ["ਖੋਲ੍ਹਣਾ", "kholhna", "KHOLHNA", "کھولھنا"]:
            self.assertIn("open something", {r["entry"]["gloss_en"] for r in self.lexicon.lookup(query)})
        for query in ["ਕੱਲ੍ਹ", "kal", "کل"]:
            self.assertEqual({r["entry"]["gloss_en"] for r in self.lexicon.lookup(query)},
                             {"tomorrow in future context", "yesterday in past context"})
        self.assertEqual({r["entry"]["pos"] for r in self.lexicon.lookup("ਖਾਣਾ")}, {"noun", "verb"})
        self.assertGreaterEqual(len(self.lexicon.lookup("ਦੇ")), 2)

    def test_remove_and_delete_are_distinct_senses(self):
        remove = self.lexicon.lookup("ਹਟਾ")
        erase = self.lexicon.lookup("ਮਿਟਾ")
        self.assertTrue(remove and erase)
        self.assertTrue(all("remove" in r["entry"]["gloss_en"] for r in remove))
        self.assertTrue(all("erase" in r["entry"]["gloss_en"] for r in erase))
        self.assertNotEqual(remove[0]["entry"]["id"], erase[0]["entry"]["id"])

    def test_no_automatic_language_or_dialect_certification(self):
        for e in self.entries:
            self.assertFalse(e["executable"])
            self.assertEqual(e["review_status"], "editorial_draft")
            self.assertEqual(e["regional_labels"], [])
            self.assertEqual(e["source_id"], "npud_seed")
            self.assertTrue(e["locator"].startswith("seed:"))
        self.assertEqual(self.lexicon.lookup("unlisted-filename.txt"), [])
        self.assertEqual(self.lexicon.lookup("ਕੋਈਅਣਜਾਣਰੂਪ"), [])

    def test_unicode_lookup_is_not_path_normalization(self):
        a = "ਕਿਰਪਾ ਕਰਕੇ"
        self.assertEqual(self.lexicon.lookup(a),
                         self.lexicon.lookup("  ਕਿਰਪਾ   ਕਰਕੇ  "))
        self.assertEqual(self.lexicon.lookup("ਖ਼ਬਰ"),
                         self.lexicon.lookup(unicodedata.normalize("NFD", "ਖ਼ਬਰ")))
        self.assertEqual(npud.script("ਇਹਨੂੰ open"), "Guru+Latn")
        self.assertEqual(npud.script("کھولھنا"), "Arab")

    def test_seed_identity_compatible_with_v01(self):
        self.assertEqual(self.entries[0]["id"], "npud-0634fdd2ad03a9f8e2c3992f")
        self.assertEqual(self.entries, npud.load_entries())

    def test_mutated_source_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)
            for name in ["seed.tsv", "seed_pa_glosses.tsv", "sources.json"]:
                shutil.copyfile(npud.ROOT / name, p / name)
            with (p / "seed.tsv").open("ab") as f:
                f.write(b"\n")
            with self.assertRaises(ValueError):
                npud.load_entries(p)

    def test_executable_entry_is_rejected(self):
        e = dict(self.entries[0], executable=True)
        with self.assertRaises(ValueError):
            npud.Lexicon([e])

    def test_full_corpus_gap_audit(self):
        report = npud.corpus_audit(self.lexicon)
        self.assertEqual(report["counts"]["rows"], 2752)
        self.assertEqual(report["status"], "editorial_review_only")
        self.assertTrue(report["gaps"])
        self.assertEqual(report, npud.corpus_audit(self.lexicon))
        for gap in report["gaps"]:
            self.assertTrue(gap["row_ids"])
            self.assertTrue(all(1 <= x <= 2752 for x in gap["row_ids"]))
            self.assertFalse(self.lexicon.lookup(gap["normalized"]))


if __name__ == "__main__":
    unittest.main()
