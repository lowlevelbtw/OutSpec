#!/usr/bin/env python3
"""Adversarial unit tests for OutSpec release archive path/type verification."""

from __future__ import annotations

import stat
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from verify_release_package import (  # noqa: E402
    register_file_name,
    safe_member_name,
    validate_zip_file_mode,
)


class ReleasePackageVerifierTests(unittest.TestCase):
    def test_canonicalizes_safe_relative_member_names(self) -> None:
        slash = chr(92)
        windows_path = "package" + slash + "docs" + slash + "README.md"
        self.assertEqual(safe_member_name("package/docs/README.md"), "package/docs/README.md")
        self.assertEqual(safe_member_name(windows_path), "package/docs/README.md")
        self.assertEqual(safe_member_name("package/docs/"), "package/docs")

    def test_rejects_absolute_traversal_drive_and_ambiguous_paths(self) -> None:
        slash = chr(92)
        unsafe = (
            "",
            "/etc/passwd",
            "../outside",
            "package/../outside",
            "package//README.md",
            "package/./README.md",
            "C:/outside.exe",
            "C:outside.exe",
            "package/file.txt:stream",
            slash * 2 + "server" + slash + "share" + slash + "outside.exe",
            "package/docs//",
            "package/" + chr(0) + "README.md",
        )
        for name in unsafe:
            with self.subTest(name=repr(name)):
                with self.assertRaises(ValueError):
                    safe_member_name(name)

    def test_rejects_case_insensitive_duplicate_members(self) -> None:
        names: dict[str, str] = {}
        register_file_name(names, "package/README.md")
        with self.assertRaisesRegex(ValueError, "colliding"):
            register_file_name(names, "package/readme.md")

    def test_allows_regular_zip_file_modes(self) -> None:
        validate_zip_file_mode("package/outspec.exe", 0o755)
        validate_zip_file_mode("package/README.md", stat.S_IFREG | 0o644)

    def test_rejects_non_regular_zip_members(self) -> None:
        unsafe_modes = (
            stat.S_IFLNK | 0o777,
            stat.S_IFIFO | 0o600,
            stat.S_IFCHR | 0o600,
            stat.S_IFDIR | 0o755,
        )
        for mode in unsafe_modes:
            with self.subTest(mode=oct(mode)):
                with self.assertRaisesRegex(ValueError, "non-regular"):
                    validate_zip_file_mode("package/payload", mode)


if __name__ == "__main__":
    unittest.main(verbosity=2)
