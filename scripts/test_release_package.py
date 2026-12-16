#!/usr/bin/env python3
"""Adversarial unit tests for OutSpec release archive path/type verification."""

from __future__ import annotations

import contextlib
import hashlib
import io
import stat
import sys
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
from package_release import TARGETS as PACKAGE_TARGETS  # noqa: E402
from verify_release_package import (  # noqa: E402
    TARGETS as VERIFY_TARGETS,
    PACKAGE_FILES,
    main,
    register_file_name,
    safe_member_name,
    validate_zip_file_mode,
)


class ReleasePackageVerifierTests(unittest.TestCase):
    def test_supported_release_targets(self) -> None:
        self.assertEqual(PACKAGE_TARGETS, {
            "x86_64-pc-windows-msvc": "zip",
            "x86_64-unknown-linux-gnu": "tar.gz",
        })
        self.assertEqual(VERIFY_TARGETS, {
            "x86_64-pc-windows-msvc": ("zip", "outspec.exe"),
            "x86_64-unknown-linux-gnu": ("tar.gz", "outspec"),
        })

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


    def _create_tar_archive(self, directory: Path, *, duplicate_file_directory: bool = False) -> Path:
        archive_path = directory / "outspec-v0.1.0-test-x86_64-unknown-linux-gnu.tar.gz"
        package_root = archive_path.name.removesuffix(".tar.gz")

        with tarfile.open(archive_path, "w:gz") as archive:
            directories = [package_root, f"{package_root}/profiles", f"{package_root}/docs"]
            if duplicate_file_directory:
                # This normalizes to the same member path as the README file below.
                directories.append(f"{package_root}/README.md/")
            for name in directories:
                info = tarfile.TarInfo(name)
                info.type = tarfile.DIRTYPE
                info.mode = 0o755
                archive.addfile(info)

            for relative in PACKAGE_FILES:
                data = b"test package document\n"
                info = tarfile.TarInfo(f"{package_root}/{relative}")
                info.size = len(data)
                info.mode = 0o644
                archive.addfile(info, io.BytesIO(data))

            binary = b"test executable"
            info = tarfile.TarInfo(f"{package_root}/outspec")
            info.size = len(binary)
            info.mode = 0o755
            archive.addfile(info, io.BytesIO(binary))

        digest = hashlib.sha256(archive_path.read_bytes()).hexdigest()
        sidecar = archive_path.with_name(archive_path.name + ".sha256")
        sidecar.write_text(f"{digest}  {archive_path.name}\n", encoding="utf-8")
        return archive_path

    def _run_verifier(self, archive_path: Path) -> int:
        with patch(
            "sys.argv",
            [
                "verify_release_package.py",
                "--archive",
                str(archive_path),
                "--target",
                "x86_64-unknown-linux-gnu",
            ],
        ):
            with contextlib.redirect_stdout(io.StringIO()):
                return main()

    def test_verifies_tar_archive_with_normal_package_directories(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            archive_path = self._create_tar_archive(Path(temporary))
            self.assertEqual(self._run_verifier(archive_path), 0)

    def test_rejects_tar_directory_entry_colliding_with_required_file(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            archive_path = self._create_tar_archive(
                Path(temporary),
                duplicate_file_directory=True,
            )
            with self.assertRaisesRegex(ValueError, "colliding"):
                self._run_verifier(archive_path)


if __name__ == "__main__":
    unittest.main(verbosity=2)
