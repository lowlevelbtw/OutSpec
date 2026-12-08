#!/usr/bin/env python3
"""Create deterministic OutSpec release archives using only Python's standard library."""
from __future__ import annotations
import argparse
import gzip
import hashlib
import os
import re
import shutil
import tarfile
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    "x86_64-pc-windows-msvc": "zip",
    "x86_64-unknown-linux-gnu": "tar.gz",
    "aarch64-apple-darwin": "tar.gz",
    "x86_64-apple-darwin": "tar.gz",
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

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True, choices=sorted(TARGETS))
    parser.add_argument("--version", required=True)
    parser.add_argument("--output-dir", type=Path, default=Path("dist"))
    parser.add_argument("--binary", type=Path, help="Override the default Cargo release binary path")
    args = parser.parse_args()
    if not re.fullmatch(r"v?[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?", args.version):
        parser.error("version must look like v0.1.0 or v0.1.0-rc1")
    binary_name = "outspec.exe" if args.target.endswith("windows-msvc") else "outspec"
    binary = args.binary or (ROOT / "target" / args.target / "release" / binary_name)
    if not binary.is_file():
        parser.error(f"release binary does not exist: {binary}")
    missing = [str(ROOT / relative) for relative in PACKAGE_FILES if not (ROOT / relative).is_file()]
    if missing:
        parser.error("required package files missing: " + ", ".join(missing))
    output_dir = args.output_dir.resolve()
    output_dir.mkdir(parents=True, exist_ok=True)
    archive_ext = TARGETS[args.target]
    archive_name = f"outspec-{args.version}-{args.target}.{archive_ext}"
    archive_path = output_dir / archive_name
    package_root_name = f"outspec-{args.version}-{args.target}"
    with tempfile.TemporaryDirectory(prefix="outspec-release-") as temp:
        package_root = Path(temp) / package_root_name
        package_root.mkdir()
        shutil.copy2(binary, package_root / binary_name)
        if not args.target.endswith("windows-msvc"):
            os.chmod(package_root / binary_name, 0o755)
        for relative in PACKAGE_FILES:
            source = ROOT / relative
            destination = package_root / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, destination)
        if archive_ext == "zip":
            with zipfile.ZipFile(archive_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
                for item in sorted(package_root.rglob("*")):
                    if not item.is_file():
                        continue
                    relative = item.relative_to(Path(temp)).as_posix()
                    info = zipfile.ZipInfo(relative, date_time=(2020, 1, 1, 0, 0, 0))
                    info.compress_type = zipfile.ZIP_DEFLATED
                    info.create_system = 3
                    mode = 0o755 if os.access(item, os.X_OK) else 0o644
                    info.external_attr = mode << 16
                    archive.writestr(info, item.read_bytes(), compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
        else:
            with archive_path.open("wb") as raw_archive:
                with gzip.GzipFile(filename="", mode="wb", fileobj=raw_archive, compresslevel=9, mtime=0) as compressed:
                    with tarfile.open(fileobj=compressed, mode="w") as archive:
                        for item in sorted(package_root.rglob("*")):
                            relative = item.relative_to(package_root).as_posix()
                            info = archive.gettarinfo(str(item), arcname=f"{package_root_name}/{relative}")
                            info.uid = 0
                            info.gid = 0
                            info.uname = ""
                            info.gname = ""
                            info.mtime = 0
                            if item.is_file():
                                with item.open("rb") as handle:
                                    archive.addfile(info, handle)
                            else:
                                archive.addfile(info)
    digest = sha256(archive_path)
    sidecar = output_dir / f"{archive_name}.sha256"
    sidecar.write_text(f"{digest}  {archive_name}\n", encoding="utf-8", newline="\n")
    print(f"archive={archive_path}")
    print(f"size_bytes={archive_path.stat().st_size}")
    print(f"sha256={digest}")
    print(f"sidecar={sidecar}")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
