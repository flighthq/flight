"""Run with python3 scripts/test_flight_notices.py."""

from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch


main = runpy.run_path(str(Path(__file__).with_name("flight-notices.py")))["main"]
script = main.__globals__


def dependency(version):
    return dict(name="example", version=version, license="Example", license_file=None, source="registry")


class NoticeTests(unittest.TestCase):
    def test_workspace_roots_and_versions(self):
        first = ("example", "1.0.0")
        second = ("example", "2.0.0")
        index = {first: dependency(first[1]), second: dependency(second[1]), ("local", "1"): {"source": None}}
        tree = "local v1 (/project)\nexample v1.0.0\n\nexample v1.0.0 (*)\nexample v2.0.0\n"
        with patch.dict(script, cargo=lambda *args: tree):
            keys = script["graph"](index, "all")
        self.assertEqual(keys, {first, second})
        default, optional = script["notice"](index, {first}, keys).split("## Opt-in additions")
        self.assertIn("crates/example/1.0.0", default)
        self.assertNotIn("2.0.0", default)
        self.assertNotIn("1.0.0", optional)
        self.assertIn("crates/example/2.0.0", optional)

    def test_check_detects_drift_without_rewriting(self):
        with TemporaryDirectory() as tmp:
            notice = Path(tmp) / "NOTICE.md"
            with patch.dict(script, NOTICE=notice, packages=lambda target: {}, graph=lambda *args: set()):
                with patch("sys.argv", ["generate"]):
                    main()
                with patch("sys.argv", ["generate", "--check"]):
                    main()
                    notice.write_text("stale")
                    with self.assertRaises(SystemExit):
                        main()
                    self.assertEqual(notice.read_text(), "stale")

    def test_bundle_requires_text_for_each_selected_package(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            key = ("example", "1")
            index = {key: dict(dependency("1"), manifest_path=str(root / "Cargo.toml"))}
            with self.assertRaisesRegex(ValueError, "example-1"):
                script["bundle"](index, {key}, None, False)
            (root / "LICENSE").write_text("first text")
            (root / "NOTICE.txt").write_text("second text")
            extra = root / "extra" / "example-1"
            extra.mkdir(parents=True)
            (extra / "more").write_text("extra text")
            result = script["bundle"](index, {key}, extra.parent, False)
            for text in ["first text", "second text", "extra text"]:
                self.assertEqual(result.count(text), 1)


if __name__ == "__main__":
    unittest.main()
