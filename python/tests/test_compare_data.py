"""Compare publishes chart data without changing the library's preview series."""

from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from alpha_mining.research.compare_data import publish_compare_series  # noqa: E402
from alpha_mining.research.model_library import collect_model_library_payload  # noqa: E402


class TestCompareData(unittest.TestCase):
    def setUp(self) -> None:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.out = self.root / "site" / "compare"
        self.alpha = self.root / "alpha" / "models" / "alpha_001"
        self.beta = self.root / "beta" / "models" / "beta_621"
        self.alpha_series = {
            "start_date": "2024-01-01", "strategy_bp": list(range(100)),
            "underlying_bp": [1] * 100, "oos_start_index": 70,
        }
        self.beta_series = {
            "dates": ["2024-01-01", "2024-01-02"], "equity": [0, 1.053],
            "daily_returns": [0.01053], "weeks": ["2024-W01"], "weekly": [3.5],
        }
        for folder, series in ((self.alpha, self.alpha_series), (self.beta, self.beta_series)):
            folder.mkdir(parents=True)
            (folder / "latest_metrics.json").write_text(json.dumps({"model_id": folder.name}), encoding="utf-8")
            (folder / "latest_series.json").write_text(json.dumps({**series, "private": "omit"}), encoding="utf-8")

    def test_full_series_are_separate_from_preview_and_scoped_to_the_library(self) -> None:
        dirs = {"alpha_dir": self.root / "alpha", "beta_dir": self.root / "beta"}
        catalog = collect_model_library_payload(**dirs)
        self.assertFalse(any("compare_src" in row for row in catalog["models"]))
        self.assertFalse(self.out.exists())
        rows = collect_model_library_payload(**dirs, compare_dir=self.out)["models"]
        self.assertEqual(len(rows), 2)
        for row in rows:
            self.assertRegex(row["compare_src"], r"^compare/[0-9a-f]{64}\.json$")
            path = self.out.parent / row["compare_src"]
            content = path.read_bytes()
            self.assertEqual(path.stem, hashlib.sha256(content).hexdigest())
            expected = self.alpha_series if row["track"] == "alpha" else self.beta_series
            self.assertEqual(json.loads(content), {"model_id": row["model_id"], "track": row["track"], **expected})
        self.assertEqual(len(rows[0]["spark"]), 72)
        for row in rows:
            del row["compare_src"]
        self.assertEqual(rows, catalog["models"])

    def test_missing_data_and_immutable_rebuild(self) -> None:
        def publish(data: dict, mid: str = "beta_621") -> dict[str, str]:
            return publish_compare_series(self.out, self.beta, mid, "beta", data)

        self.assertEqual(publish({}), {})
        self.assertEqual(publish({"dates": []}), {})
        self.assertEqual(publish(self.beta_series, "../beta_621"), {})
        self.assertFalse(self.out.exists())
        first = publish(self.beta_series)
        self.assertEqual(first, publish(self.beta_series))
        revised = publish({**self.beta_series, "equity": [0, 3.5]})
        self.assertNotEqual(first, revised)
        path = self.out.parent / first["compare_src"]
        path.write_bytes(b"unexpected")
        with self.assertRaises(ValueError):
            publish(self.beta_series)
        self.assertEqual(path.read_bytes(), b"unexpected")

    def test_refuses_linked_directory(self) -> None:
        self.out.parent.mkdir()
        try:
            self.out.symlink_to(self.beta, target_is_directory=True)
        except OSError as exc:
            self.skipTest(f"Directory symlinks unavailable on this host: {exc}")
        with self.assertRaises(ValueError):
            publish_compare_series(self.out, self.alpha, self.alpha.name, "alpha", self.alpha_series)
        self.assertEqual(len(list(self.beta.iterdir())), 2)
