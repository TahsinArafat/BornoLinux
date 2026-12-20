"""Generator unit tests; no network, corpus, or installed keyboard required."""
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import build


class InputTests(unittest.TestCase):
    def test_bengali_filter(self):
        text = "বাংলা, আমাঢ়। abcসকাল গৃহ1 সঠিক শব্দ া ড় য় ৎ ব্যবহার! ১২৩"
        self.assertEqual(
            list(build.tokens(text)),
            ["বাংলা", "আমাঢ়", "সঠিক", "শব্দ", "ড়", "য়", "ৎ", "ব্যবহার"],
        )

    def test_orthography(self):
        self.assertEqual(build.spelling("ড\u09bcয় কে\u09be"), "ড়য় কো")
        self.assertEqual(build.syllables(""), ())
        self.assertEqual(build.syllables("ক্া"), ())
        self.assertEqual(build.syllables("কঁা"), ())
        self.assertEqual(build.syllables("ড়"), (("ড়", "", ""),))
        self.assertEqual(build.syllables("অ্যা"), (("অ্য", "া", ""),))

    def test_candidate_keys(self):
        self.assertIn("bangladesh", build.variants("বাংলাদেশ")[0])
        self.assertIn("bhalO", build.variants("ভালো")[0])
        self.assertIn("bhalo", build.variants("ভালো")[1])
        self.assertTrue(build.plausible("ভাল", "ভালো"))
        self.assertFalse(build.plausible("ভাল", "ভাষা"))
        self.assertFalse(build.plausible("hভাল", "ভালো"))
        self.assertFalse(build.plausible("কি", "কাকে"))

    def test_holdout_and_frequency(self):
        with TemporaryDirectory() as d:
            p = Path(d, "fixture.tsv")
            p.write_text("id\tsentence\n1\tবাংলা বাংলা ভাষা\n2\tবাংলা বাংলা ভাষা\n"
                         "3\tভাষা বাংলা\n4\tমানুষ\n", encoding="utf-8")
            train, held, split = build.counts(p)
            self.assertEqual(sum(split.values()), 3)
            self.assertLessEqual(train["বাংলা"], 2)
            self.assertGreater(train["বাংলা"] + held["বাংলা"], 0)
            self.assertEqual(build.coverage({"এক"}, Counter({"এক": 10, "দুই": 1})),
                             {"type_hits": 1, "token_hits": 10, "total_types": 2, "total_tokens": 11})

    def test_weight_bounds(self):
        weights = [build.weight(i) for i in range(1, 1500)]
        self.assertEqual(weights, sorted(weights))
        self.assertGreater(weights[0], 0)
        self.assertLessEqual(build.weight(2**32), 65535)


if __name__ == "__main__":
    unittest.main()
