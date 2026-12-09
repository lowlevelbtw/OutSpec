#!/usr/bin/env python3
"""Verify an OutSpec release archive's contents, executable mode, and SHA-256 sidecar."""

from __future__ import annotations

import argparse
import hashlib
import re
import stat
import tarfile
import zipfile
from pathlib import Path

TARGETS = {
    "x86_64-pc-windows-msvc": ("zip", "outspec.exe"),
    "x86_64-unknown-linux-gnu": ("tar.gz", "outspec"),
    "aarch64-apple-darwin": ("tar.gz", "outspec"),
    "x86_64-apple-darwin": ("tar.gz", "outspec"),
}
PACKAGE_FILES = (
    "README.md",
    "LICENSE",
    "AUTHORS.md",
    "CONTRIBUTING.md",
    "profiles/example-1080p.toml",
    "docs/INSTALLATION.md",
    "docs/LIMITATIONS.md",
    "docs/PROFILE_REFERENCE.md",
    "docs/REPORT_SCHEMA.md",
    "docs/EXIT_CODES.md",
    "docs/IMPLEMENTATION_DECISIONS.md",
    "docs/PROJECT_ORIGIN.md",
    "docs/RELEASE_PROCESS.md",
    "docs/RELEASE_NOTES.md",
)


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def safe_member_name(name: str) -> str:
    """Return a canonical relative POSIX member path or reject ambiguous paths."""
    normalized = name.replace("\\", "/")
    if not normalized or "\x00" in normalized or normalized.startswith("/"):
        raise ValueError(f"unsafe archive member path: {name!r}")

    # Windows drive paths and NTFS alternate data streams are not valid package paths.
    if ":" in normalized:
        raise ValueError(f"unsafe archive member path: {name!r}")

    # A single trailing slash is permitted for directory entries.
    candidate = normalized[:-1] if normalized.endswith("/") else normalized
    if not candidate or candidate.endswith("/"):
        raise ValueError(f"unsafe archive member path: {name!r}")

    parts = candidate.split("/")
    if any(part in ("", ".", "..") for part in parts):
        raise ValueError(f"unsafe archive member path: {name!r}")
    return "/".join(parts)


def register_file_name(names: dict[str, str], name: str) -> None:
    """Reject exact and case-insensitive collisions across extraction platforms."""
    key = name.casefold()
    previous = names.get(key)
    if previous is not None:
        raise ValueError(
            f"duplicate or case-insensitive colliding archive members: {previous!r}, {name!r}"
        )
    names[key] = name


def validate_zip_file_mode(name: str, mode: int) -> None:
    """Reject ZIP entries whose Unix mode identifies a non-regular file."""
    file_type = stat.S_IFMT(mode)
    if file_type not in (0, stat.S_IFREG):
        raise ValueError(f"non-regular ZIP member is not allowed: {name}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--target", required=True, choices=sorted(TARGETS))
    args = parser.parse_args()

    archive_path = args.archive.resolve()
    if not archive_path.is_file():
        parser.error(f"archive does not exist: {archive_path}")

    archive_type, binary_name = TARGETS[args.target]
    expected_suffix = ".zip" if archive_type == "zip" else ".tar.gz"
    if not archive_path.name.endswith(expected_suffix):
        parser.error(f"target {args.target} requires an {expected_suffix} archive")

    package_root = archive_path.name[: -len(expected_suffix)]
    required = {f"{package_root}/{relative}" for relative in PACKAGE_FILES}
    binary_path = f"{package_root}/{binary_name}"
    required.add(binary_path)

    # Track directories as well as files for collision detection. Only regular files
    # count toward the package allowlist below.
    member_names: dict[str, str] = {}
    actual_files: set[str] = set()
    executable_mode: int | None = None

    if archive_type == "zip":
        with zipfile.ZipFile(archive_path, "r") as archive:
            for item in archive.infolist():
                name = safe_member_name(item.filename)
                mode = item.external_attr >> 16
                if item.is_dir():
                    # The deterministic packager writes files only; directory entries
                    # are unnecessary and can create extraction-path ambiguity.
                    raise ValueError(f"directory entries are not allowed in release ZIPs: {name}")
                validate_zip_file_mode(name, mode)
                register_file_name(member_names, name)
                actual_files.add(name)
                if name == binary_path:
                    executable_mode = mode
    else:
        with tarfile.open(archive_path, "r:gz") as archive:
            for item in archive.getmembers():
                name = safe_member_name(item.name)
                if item.isdir():
                    register_file_name(member_names, name)
                    continue
                if not item.isfile():
                    raise ValueError(f"non-regular TAR member is not allowed: {name}")
                register_file_name(member_names, name)
                actual_files.add(name)
                if name == binary_path:
                    executable_mode = item.mode

    missing = sorted(required - actual_files)
    unexpected = sorted(actual_files - required)
    if missing:
        raise ValueError("required release files are missing: " + ", ".join(missing))
    if unexpected:
        raise ValueError("unexpected release files are present: " + ", ".join(unexpected))

    # Unix archives must preserve executable permissions. Windows executables are
    # launched by their .exe extension and do not use POSIX execute bits.
    if archive_type == "tar.gz" and (executable_mode is None or executable_mode & 0o111 == 0):
        raise ValueError("Unix release executable is missing its executable permission bits")

    sidecar = archive_path.with_name(archive_path.name + ".sha256")
    if not sidecar.is_file():
        raise ValueError(f"SHA-256 sidecar is missing: {sidecar}")
    sidecar_parts = sidecar.read_text(encoding="utf-8").strip().split()
    if len(sidecar_parts) != 2 or sidecar_parts[1] != archive_path.name:
        raise ValueError("SHA-256 sidecar must contain exactly: <digest> <archive filename>")
    if not re.fullmatch(r"[0-9a-fA-F]{64}", sidecar_parts[0]):
        raise ValueError("SHA-256 sidecar digest must be exactly 64 hexadecimal characters")

    actual_digest = sha256(archive_path)
    if sidecar_parts[0].lower() != actual_digest:
        raise ValueError("SHA-256 sidecar does not match the archive bytes")

    print(f"PASS: {archive_path.name}")
    print(f"files={len(actual_files)}")
    print(f"sha256={actual_digest}")
    print(f"binary={binary_path}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, tarfile.TarError, zipfile.BadZipFile, ValueError) as error:
        raise SystemExit(f"release package verification failed: {error}")
