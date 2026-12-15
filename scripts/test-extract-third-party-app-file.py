#!/usr/bin/env python3
"""Regression tests for safe single-file extraction from official source archives."""

from __future__ import annotations

import subprocess
import sys
import tarfile
import tempfile
import unittest
from io import BytesIO
from pathlib import Path

SCRIPT = Path(__file__).with_name("extract-third-party-app-file.py")


class ArchiveExtractionTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temporary_directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary_directory.cleanup)
        self.root = Path(self.temporary_directory.name)
        self.archive = self.root / "source.tar.gz"
        self.output = self.root / "out" / "ATTRIBUTION.md"

    def make_archive(self, members: list[tuple[str, bytes, str]]) -> None:
        with tarfile.open(self.archive, "w:gz") as archive:
            for name, content, kind in members:
                member = tarfile.TarInfo(name)
                member.size = len(content)
                if kind == "file":
                    archive.addfile(member, BytesIO(content))
                else:
                    member.type = tarfile.SYMTYPE
                    member.linkname = "../../outside"
                    archive.addfile(member)

    def extract(self, source_path: str = "ATTRIBUTION.md") -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(self.archive), source_path, str(self.output)],
            text=True,
            capture_output=True,
            check=False,
        )

    def test_extracts_only_the_pinned_regular_file(self) -> None:
        expected = b"official attribution\n"
        self.make_archive(
            [
                ("project-abc/README.md", b"other file\n", "file"),
                ("project-abc/ATTRIBUTION.md", expected, "file"),
            ]
        )

        result = self.extract()

        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.output.read_bytes(), expected)

    def test_rejects_ambiguous_archive_members(self) -> None:
        self.make_archive(
            [
                ("project-a/ATTRIBUTION.md", b"first", "file"),
                ("project-b/ATTRIBUTION.md", b"second", "file"),
            ]
        )

        result = self.extract()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("expected exactly one", result.stderr)
        self.assertFalse(self.output.exists())

    def test_rejects_symlink_archive_member(self) -> None:
        self.make_archive([("project/ATTRIBUTION.md", b"", "symlink")])

        result = self.extract()

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not a regular file", result.stderr)
        self.assertFalse(self.output.exists())

    def test_rejects_traversal_source_path(self) -> None:
        self.make_archive([("project/ATTRIBUTION.md", b"contents", "file")])

        result = self.extract("../ATTRIBUTION.md")

        self.assertNotEqual(result.returncode, 0)
        self.assertIn("safe relative archive path", result.stderr)
        self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
