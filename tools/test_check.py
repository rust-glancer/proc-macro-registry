import json
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from check import check_layout


class RegistryLayoutTests(unittest.TestCase):
    def check(self, ranges: dict[str, str]) -> None:
        with TemporaryDirectory() as scratch:
            registry = Path(scratch)
            bundles = []
            for name, version in ranges.items():
                bundle = f"expanders/de/demo/{name}"
                bundles.append(bundle)
                manifest = registry / bundle / "bundle.toml"
                manifest.parent.mkdir(parents=True)
                manifest.write_text(f'[applies]\nversion = "{version}"\n')
            (registry / "index.toml").write_text(
                "[packages]\ndemo = " + json.dumps(bundles) + "\n"
            )
            check_layout(registry)

    def test_release_handoffs(self):
        self.check(
            {
                "0.8.0": ">=0.8.0, <0.8.6",
                "0.8.6": ">=0.8.6, <0.9.0",
                "0.9.0": ">=0.9.0",
            }
        )
        self.check({"1.0.0-beta.1": ">=1.0.0-beta.1, <1.0.0", "1.0.0": ">=1.0.0"})

    def test_rejects_invalid_sequences(self):
        cases = [
            ({"0.9.0": ">=0.9.0, <1.0.0"}, "newest range must be open-ended"),
            (
                {"0.8.0": ">=0.8.0", "0.9.0": ">=0.9.0"},
                "previous range must end at <0.9.0",
            ),
            (
                {"0.8.0": ">=0.8.0, <0.8.6", "0.9.0": ">=0.9.0"},
                "previous range must end at <0.9.0",
            ),
            (
                {"0.8.0": ">=0.8.0, <1.0.0", "0.9.0": ">=0.9.0"},
                "previous range must end at <0.9.0",
            ),
            (
                {"0.9.0": ">=0.9.0, <0.8.0", "0.8.0": ">=0.8.0"},
                "end of range must be later than 0.9.0",
            ),
            ({"0.8.0": ">=0.9.0"}, "directory must be named 0.9.0"),
        ]
        for ranges, message in cases:
            with self.subTest(ranges=ranges), self.assertRaisesRegex(ValueError, message):
                self.check(ranges)


if __name__ == "__main__":
    unittest.main()
