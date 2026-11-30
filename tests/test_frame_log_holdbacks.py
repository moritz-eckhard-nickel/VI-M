"""Texture holdbacks are interval counts and can precede a healthy budget snapshot."""

from pathlib import Path
import runpy
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "summarize-frame-log.py"
summarize = runpy.run_path(str(SCRIPT))["summarize"]
FRAME = ("20 fps, 50 ms/frame (30 preparing: copies), 1500 draws/frame, "
         "dropped 2 without a host pipeline (0 being made)")
PASS = "the pass over textures picked by index, its rest in the last 5 seconds: "


class HoldbackTests(unittest.TestCase):
    def test_matches_only_counts_from_the_selected_world_windows(self):
        records = [
            (0, FRAME.replace("1500 draws", "10 draws")), (0, PASS + "1000 held back for room"),
            (5, FRAME), (5, PASS + "8 held back for room"),
            (5, "the texture queue's room: + 0 MB kept for render targets = 4 MB against a line of 8 MB: room"),
            (10, FRAME), (10, PASS + "0 held back for room"),
            (15, FRAME), (17, PASS + "98 held back for room"),
        ]
        report = summarize(f"2026-01-01T00:00:{sec:02}Z {message}" for sec, message in records)
        self.assertEqual(report["samples"], 3)
        self.assertEqual(report["samples_with_holdback_counts"], 2)
        self.assertEqual(report["samples_with_texture_holdbacks"], 1)
        self.assertEqual(report["median_texture_holdbacks_per_window"], 4)

    def test_older_log_without_counts(self):
        report = summarize(["2026-01-01T00:00:00Z " + FRAME])
        self.assertEqual(report["samples_with_holdback_counts"], 0)
        self.assertIsNone(report["median_texture_holdbacks_per_window"])


if __name__ == "__main__":
    unittest.main()
