import json
from pathlib import Path
import shutil
import tempfile
import unittest

import npud
import npud_expansion as ex


class ExpansionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries, cls.review, cls.lex = ex.load()
        cls.summary = ex.summary(cls.entries, cls.review, cls.lex)
        cls.audit = ex.audit(cls.lex, cls.review)

    def test_counts_and_source_identity(self):
        self.assertEqual(self.summary["senses"], 341)
        self.assertEqual(self.summary["headwords"], 333)
        self.assertEqual(self.summary["punjabi_glosses"], 140)
        self.assertEqual(self.summary["reviewed_form_keys"], 96)
        self.assertEqual(self.summary["candidate_link_keys"], 82)
        self.assertEqual(self.summary["held_form_keys"], 14)
        self.assertFalse(self.summary["production_approved"])
        self.assertEqual(self.summary["external_records"], 0)
        self.assertEqual(self.summary["approved_entries"], 0)
        self.assertEqual(self.summary["executable_entries"], 0)
        self.assertEqual([e["id"] for e in self.entries[:279]],
                         [e["id"] for e in npud.load_entries()])
        self.assertEqual(len({e["id"] for e in self.entries}), 341)

    def test_lexical_links_not_execution(self):
        for form, lemma in [("ਓਹਨੂੰ", "ਉਹਨੂੰ"), ("ਹੋਵੇ", "ਹੋਣਾ"),
                             ("ਲੱਭ", "ਲੱਭਣਾ"), ("labh", "ਲੱਭਣਾ"),
                             ("پڑھ", "ਪੜ੍ਹਣਾ"), ("kaddh", "ਕੱਢਣਾ")]:
            result = ex.lookup(self.lex, self.review, form)
            self.assertIn(lemma, {r["entry"]["lemma"] for r in result["matches"]})
            self.assertEqual(result["form_review"]["decision"], "candidate_link")
            self.assertFalse(result["execution_authority"])
        for e in self.entries:
            self.assertFalse(e["executable"])
            self.assertEqual(e["regional_labels"], [])
            self.assertEqual(e["review_status"], "editorial_draft")
            for f in e["forms"]:
                self.assertFalse(f.get("executable", False))

    def test_preserve_multiple_senses(self):
        for q, count in [("ਕੱਲ੍ਹ", 2), ("کلھ", 2), ("ਖਾਣਾ", 2),
                         ("ਚਾਹ", 2), ("ਕਰਕੇ", 2), ("ਰਿਹਾ", 2), ("ਏ", 2)]:
            self.assertGreaterEqual(len(self.lex.lookup(q)), count, q)
        self.assertEqual({r["entry"]["headword"] for r in self.lex.lookup("اس")},
                         {"ਇਸ", "ਉਸ"})

    def test_new_everyday_vocabulary(self):
        for q in ["ਰੋਟੀ", "دودھ", "kursee", "ਖੇਤ", "ਉਡੀਕਣਾ"]:
            if q == "kursee":
                # Unknown Roman spelling is not guessed or silently inserted.
                self.assertEqual(self.lex.lookup(q), [])
            else:
                self.assertTrue(self.lex.lookup(q), q)

    def test_held_forms_remain_out_of_index(self):
        held = {k for k, r in self.review.items() if r["decision"] == "needs_review"}
        self.assertEqual(held, {npud.normalize(x) for x in
            ["ਡੇ", "ڈے", "کے", "ਕੇ", "ਕਰੇਸਾਂ", "کریساں", "ਬਈ", "bai",
             "ਪਿਆ", "pya", "پیّا", "ਹੈਗਾ", "haiga", "کھولھو"]})
        for key in held:
            result = ex.lookup(self.lex, self.review, key)
            self.assertEqual(result["matches"], [])
            self.assertEqual(result["form_review"]["review_status"], "needs_linguistic_review")
            self.assertFalse(result["execution_authority"])

    def test_exact_corpus_review_coverage(self):
        a = self.audit
        self.assertTrue(a["reviewed_baseline"])
        self.assertEqual(a["counts"], {"rows": 2752, "raw_original_tokens": 12720,
                                       "corrected_surface_tokens": 12556})
        self.assertEqual(a["seed_exact_token_occurrences"],
                         {"raw_original": 9424, "corrected_surface": 9208})
        self.assertEqual(a["expanded_exact_token_occurrences"],
                         {"raw_original": 12356, "corrected_surface": 12176})
        self.assertEqual(a["remaining_unmatched_keys"], {"raw_original": 13, "corrected_surface": 14})
        self.assertEqual(len(a["review_evidence"]), 96)
        self.assertFalse(a["unreviewed_seed_gap_keys"])
        self.assertTrue(all(r["observations"] for r in a["review_evidence"]))
        self.assertTrue(all(self.review[g["normalized"]]["decision"] == "needs_review"
                            for g in a["remaining_gaps"]))

    def test_seed_not_mutated(self):
        seed = npud.Lexicon(npud.load_entries())
        self.assertEqual(seed.lookup("ਲੱਭ"), [])
        self.assertTrue(self.lex.lookup("ਲੱਭ"))
        other, review, _ = ex.load()
        self.assertEqual(other, self.entries)
        self.assertEqual(review, self.review)

    def test_expansion_hash_rejects_changed_input(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ("seed.tsv", "seed_pa_glosses.tsv", "sources.json",
                         "expansion.tsv", "form_review.tsv", "expansion_sources.json"):
                shutil.copyfile(ex.ROOT / name, root / name)
            (root / "form_review.tsv").write_bytes((root / "form_review.tsv").read_bytes() + b"\n")
            with self.assertRaises(ValueError):
                ex.load(root)


if __name__ == "__main__":
    unittest.main()
