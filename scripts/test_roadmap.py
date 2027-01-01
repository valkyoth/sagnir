"""Check the Sagnir milestone index and the public links into the plan."""

import re
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
PLAN = (ROOT / "docs/VERSION_PLAN.md").read_text(encoding="utf-8")
VERSION = r"v[0-9]+\.[0-9]+\.[0-9]+"
HEADINGS = list(re.finditer(rf"^###? ({VERSION}) - (.+)$", PLAN, re.MULTILINE))


class RoadmapTests(unittest.TestCase):
    def test_order_and_release_stops(self):
        numbers = [tuple(map(int, h[1][1:].split("."))) for h in HEADINGS]
        self.assertIn((0, 1, 0), numbers)
        self.assertIn((1, 0, 0), numbers)
        self.assertEqual(numbers, sorted(set(numbers)), "out-of-order or duplicate milestone")
        for i, heading in enumerate(HEADINGS):
            major, minor, patch = numbers[i]
            with self.subTest(version=heading[1]):
                if patch:
                    self.assertIn((major, minor, patch - 1), numbers)
                elif minor > 1 or (major > 0 and minor == 1):
                    self.assertIn((major, minor - 1, 0), numbers)
                end = HEADINGS[i + 1].start() if i + 1 < len(HEADINGS) else len(PLAN)
                body = PLAN[heading.end():end]
                for label in ("Goal:", "Deliverables:", "Verification:", "Exit criteria:"):
                    self.assertIn("\n" + label, body, f"missing {label} in {heading[1]}")

    def test_version_references(self):
        known = {h[1] for h in HEADINGS}
        for source in (PLAN, (ROOT / "ROADMAP.md").read_text(encoding="utf-8")):
            references = set(re.findall(rf"\b{VERSION}\b", source))
            self.assertFalse(references - known, f"missing milestones: {references - known}")

    def test_roadmap_targets(self):
        # The plan uses ASCII headings with explicit versions, so fragments
        # are unique and punctuation other than hyphens is stripped.
        targets = {
            h[1]: re.sub(r"[^a-z0-9 -]", "", f"{h[1]} - {h[2]}".lower()).replace(" ", "-")
            for h in HEADINGS
        }
        roadmap = (ROOT / "ROADMAP.md").read_text(encoding="utf-8")
        links = re.findall(rf"\[({VERSION})\]\(docs/VERSION_PLAN\.md#([^)]+)\)", roadmap)
        self.assertTrue(links)
        self.assertEqual(len(links), roadmap.count("docs/VERSION_PLAN.md#"))
        for version, fragment in links:
            with self.subTest(version=version):
                self.assertEqual(fragment, targets.get(version))
