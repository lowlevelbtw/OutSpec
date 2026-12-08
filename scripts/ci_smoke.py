#!/usr/bin/env python3
"""Cross-platform real-FFprobe smoke test using synthetic media only."""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PROFILE = ROOT / "profiles" / "example-1080p.toml"


def digest(path: Path) -> str:
    hasher = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def run(args: list[str], expected_code: int = 0) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(
        [str(arg) for arg in args],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )
    if result.returncode != expected_code:
        raise RuntimeError(
            f"command returned {result.returncode}, expected {expected_code}:\n"
            f"{args!r}\nstdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: python ci_smoke.py <path-to-outspect-binary>")

    binary = Path(sys.argv[1]).resolve()
    if not binary.is_file():
        raise FileNotFoundError(f"OutSpec binary not found: {binary}")
    if not PROFILE.is_file():
        raise FileNotFoundError(f"example profile not found: {PROFILE}")

    ffmpeg = run(["ffmpeg", "-version"])
    ffprobe = run(["ffprobe", "-version"])
    print(ffmpeg.stdout.splitlines()[0])
    print(ffprobe.stdout.splitlines()[0])

    with tempfile.TemporaryDirectory(prefix="outspec-smoke-") as temporary:
        work = Path(temporary)
        media_dir = work / "Unicode delivery folder"
        media_dir.mkdir()
        media = media_dir / "final export 日本語.mp4"

        # Generate a small synthetic H.264/AAC clip; no downloaded media is used.
        run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "testsrc=size=1920x1080:rate=25",
                "-f", "lavfi", "-i", "sine=frequency=1000:sample_rate=48000",
                "-t", "2", "-c:v", "libx264", "-preset", "ultrafast",
                "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "128k",
                "-ac", "2", "-shortest", str(media),
            ]
        )

        before_hash = digest(media)
        before_stat = media.stat()
        base = [str(binary), "check", str(media), "--profile", str(PROFILE)]

        passed = run(base + ["--format", "json"])
        report = json.loads(passed.stdout)
        summary = report["summary"]
        assert report["result"] == "pass", report
        assert summary["checks_evaluated"] == 13, summary
        assert summary["checks_passed"] == 13, summary
        assert summary["checks_failed"] == 0, summary
        print("PASS: real FFprobe metadata satisfied all 13 example-profile checks.")

        terminal = run(base + ["--format", "terminal"])
        markdown = run(base + ["--format", "markdown"])
        assert "PASS" in terminal.stdout, terminal.stdout
        assert "PASS" in markdown.stdout, markdown.stdout
        print("PASS: terminal, JSON, and Markdown report formats.")

        profile_text = PROFILE.read_text(encoding="utf-8")
        expected_rule = "widths_any = [1920]"
        if expected_rule not in profile_text:
            raise RuntimeError("example profile no longer contains the expected width rule")
        failing_profile = work / "wrong-width.toml"
        failing_profile.write_text(
            profile_text.replace(expected_rule, "widths_any = [1280]", 1),
            encoding="utf-8",
        )
        failed = run(
            [str(binary), "check", str(media), "--profile", str(failing_profile), "--format", "json"],
            expected_code=1,
        )
        failure_report = json.loads(failed.stdout)
        codes = [finding["code"] for finding in failure_report["findings"]]
        assert failure_report["result"] == "fail", failure_report
        assert "VIDEO_WIDTH_NOT_ALLOWED" in codes, codes
        print("PASS: wrong width returns VIDEO_WIDTH_NOT_ALLOWED and exit code 1.")

        output_path = work / "report.json"
        run(base + ["--format", "json", "--output", str(output_path)])
        report_hash = digest(output_path)
        run(base + ["--format", "json", "--output", str(output_path)], expected_code=4)
        assert digest(output_path) == report_hash, "existing report was overwritten"
        print("PASS: existing output report is protected (exit code 4).")

        after_stat = media.stat()
        assert digest(media) == before_hash, "input media bytes changed"
        assert after_stat.st_size == before_stat.st_size, "input media size changed"
        assert after_stat.st_mtime_ns == before_stat.st_mtime_ns, "input media mtime changed"
        print("PASS: source media remains unchanged.")

    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (AssertionError, OSError, RuntimeError, json.JSONDecodeError) as error:
        raise SystemExit(f"real-FFprobe smoke test failed: {error}") from error
