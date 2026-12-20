import sys
from pathlib import Path
from shutil import copyfile
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools/layouts"))
from compile_avro import DATA, FILES, OUT, check_sources, render


class AvroAssetTests(unittest.TestCase):
    def test_checked_in_table_matches_pinned_mit_inputs(self):
        check_sources()
        self.assertEqual(OUT.read_text(encoding="utf-8"), render())

    def test_bundle_rejects_old_or_changed_rule_material(self):
        with TemporaryDirectory() as temp:
            bundle = Path(temp)
            for name in FILES:
                copyfile(DATA / name, bundle / name)
            check_sources(bundle)
            retired = bundle / "previous-rule-data.json"
            retired.write_text("{}")
            with self.assertRaisesRegex(ValueError, "only"):
                check_sources(bundle)
            retired.unlink()
            license_ = bundle / "LICENSE-MIT.txt"
            license_.write_text("incorrect license")
            with self.assertRaisesRegex(ValueError, "does not match"):
                check_sources(bundle)


if __name__ == "__main__":
    unittest.main()
