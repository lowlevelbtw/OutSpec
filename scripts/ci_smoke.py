#!/usr/bin/env python3
"""Cross-platform real-FFprobe smoke test using synthetic media only."""

from __future__ import annotations

import hashlib
import json
import os
import shutil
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


def run(
    args: list[str],
    expected_code: int = 0,
    timeout: int = 60,
    cwd: Path = ROOT,
) -> subprocess.CompletedProcess[str]:
    try:
        result = subprocess.run(
            [str(arg) for arg in args],
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
            check=False,
        )
    except subprocess.TimeoutExpired as error:
        raise RuntimeError(f"command timed out after {timeout}s: {args!r}") from error
    if result.returncode != expected_code:
        raise RuntimeError(
            f"command returned {result.returncode}, expected {expected_code}:\n"
            f"{args!r}\nstdout:\n{result.stdout}\nstderr:\n{result.stderr}"
        )
    return result


def probe_streams(path: Path) -> list[dict[str, object]]:
    probed = run(["ffprobe", "-v", "error", "-show_streams", "-of", "json", str(path)], timeout=30)
    data = json.loads(probed.stdout)
    streams = data.get("streams")
    if not isinstance(streams, list):
        raise AssertionError(f"ffprobe JSON for {path.name} missing 'streams' list: {data!r}")
    return streams


def main() -> int:
    if len(sys.argv) != 2:
        raise SystemExit("usage: python ci_smoke.py <path-to-outspec-binary>")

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

        # A video-only file must pass a profile that does not impose audio rules.
        video_only = media_dir / "video only.mp4"
        run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "testsrc=size=640x360:rate=25",
                "-t", "1.5", "-c:v", "libx264", "-preset", "ultrafast",
                "-pix_fmt", "yuv420p", "-an", str(video_only),
            ]
        )
        video_only_profile = work / "video-only.toml"
        video_only_profile.write_text(
            """schema_version = 1
name = "Video Only"

[file]
format_tokens_any = ["mp4"]
min_duration_seconds = 1.0

[video]
required = true
codecs_any = ["h264"]
widths_any = [640]
heights_any = [360]
frame_rates_any = ["25/1"]
""",
            encoding="utf-8",
        )
        vo_streams = probe_streams(video_only)
        assert len(vo_streams) == 1, vo_streams
        assert vo_streams[0]["index"] == 0 and vo_streams[0]["codec_type"] == "video", vo_streams
        assert vo_streams[0]["codec_name"] == "h264", vo_streams
        assert vo_streams[0]["width"] == 640 and vo_streams[0]["height"] == 360, vo_streams
        video_only_report = json.loads(
            run(
                [
                    str(binary), "check", str(video_only),
                    "--profile", str(video_only_profile), "--format", "json",
                ]
            ).stdout
        )
        assert video_only_report["result"] == "pass", video_only_report
        assert video_only_report["summary"]["checks_failed"] == 0, video_only_report
        assert video_only_report["findings"] == [], video_only_report
        print("PASS: video-only media validates when the profile has no audio rules.")

        # An audio-only WAV checks the audio path independently of video metadata.
        audio_only = media_dir / "audio only.wav"
        run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000",
                "-t", "1.5", "-c:a", "pcm_s16le", str(audio_only),
            ]
        )
        audio_only_profile = work / "audio-only.toml"
        audio_only_profile.write_text(
            """schema_version = 1
name = "Audio Only"

[file]
format_tokens_any = ["wav"]
min_duration_seconds = 1.0

[audio]
required = true
codecs_any = ["pcm_s16le"]
sample_rates_hz_any = [48000]
channels_any = [1]
""",
            encoding="utf-8",
        )
        ao_streams = probe_streams(audio_only)
        assert len(ao_streams) == 1, ao_streams
        assert ao_streams[0]["index"] == 0 and ao_streams[0]["codec_type"] == "audio", ao_streams
        assert ao_streams[0]["codec_name"] == "pcm_s16le", ao_streams
        assert int(ao_streams[0]["sample_rate"]) == 48000, ao_streams
        assert int(ao_streams[0]["channels"]) == 1, ao_streams
        audio_only_report = json.loads(
            run(
                [
                    str(binary), "check", str(audio_only),
                    "--profile", str(audio_only_profile), "--format", "json",
                ]
            ).stdout
        )
        assert audio_only_report["result"] == "pass", audio_only_report
        assert audio_only_report["summary"]["checks_failed"] == 0, audio_only_report
        assert audio_only_report["findings"] == [], audio_only_report
        print("PASS: audio-only WAV validates against audio delivery rules.")

        # FFprobe labels embedded cover images as video streams with attached_pic=1.
        # They must not satisfy a motion-video requirement or violate video codec rules.
        cover = media_dir / "cover.jpg"
        run([
            "ffmpeg", "-hide_banner", "-loglevel", "error",
            "-f", "lavfi", "-i", "color=c=blue:s=64x64:d=1",
            "-frames:v", "1", "-threads", "1", str(cover),
        ])
        audio_with_cover = media_dir / "audio with cover.m4a"
        run([
            "ffmpeg", "-hide_banner", "-loglevel", "error",
            "-i", str(audio_only), "-i", str(cover),
            "-map", "0:a:0", "-map", "1:v:0", "-c:a", "aac", "-c:v", "copy",
            "-disposition:v:0", "attached_pic", str(audio_with_cover),
        ])
        artwork_streams = probe_streams(audio_with_cover)
        assert sorted(
            (stream["codec_type"], stream["disposition"]["attached_pic"])
            for stream in artwork_streams
        ) == [("audio", 0), ("video", 1)], artwork_streams
        artwork_hash = digest(audio_with_cover)
        required_video = work / "required-video.toml"
        required_video.write_text(
            "schema_version = 1\nname = 'Video required'\n[video]\nrequired = true\n",
            encoding="utf-8",
        )
        artwork_report = json.loads(run([
            str(binary), "check", str(audio_with_cover), "--profile", str(required_video),
            "--format", "json",
        ], expected_code=1).stdout)
        assert artwork_report["result"] == "fail", artwork_report
        assert artwork_report["summary"] == {
            "checks_evaluated": 1, "checks_passed": 0, "checks_failed": 1,
        }, artwork_report
        assert [f["code"] for f in artwork_report["findings"]] == ["VIDEO_STREAM_MISSING"], artwork_report
        # A real video alongside an embedded image still satisfies the same video-only profile.
        video_with_cover = media_dir / "video with cover.mp4"
        run([
            "ffmpeg", "-hide_banner", "-loglevel", "error",
            "-i", str(video_only), "-i", str(cover),
            "-map", "0:v:0", "-map", "1:v:0", "-c:v", "copy",
            "-disposition:v:1", "attached_pic", str(video_with_cover),
        ])
        mixed_streams = probe_streams(video_with_cover)
        assert sorted(
            (stream["codec_name"], stream["disposition"]["attached_pic"])
            for stream in mixed_streams
        ) == [("h264", 0), ("mjpeg", 1)], mixed_streams
        mixed_hash = digest(video_with_cover)
        mixed_report = json.loads(run([
            str(binary), "check", str(video_with_cover), "--profile", str(video_only_profile),
            "--format", "json",
        ]).stdout)
        assert mixed_report["result"] == "pass", mixed_report
        assert mixed_report["summary"] == video_only_report["summary"], mixed_report
        assert mixed_report["findings"] == [], mixed_report
        assert digest(audio_with_cover) == artwork_hash and digest(video_with_cover) == mixed_hash
        print("PASS: cover art does not count as delivery video or violate real video constraints.")

        # Unix permits a filename that FFprobe would otherwise interpret as a URL.
        if os.name == "posix":
            control = work / "clip.wav"
            intended = work / "file:clip.wav"
            shutil.copyfile(audio_only, control)
            run(
                [
                    "ffmpeg", "-hide_banner", "-loglevel", "error",
                    "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=8000",
                    "-t", "1.5", "-c:a", "pcm_s16le", str(intended),
                ]
            )
            assert int(probe_streams(control)[0]["sample_rate"]) == 48000
            assert int(probe_streams(intended)[0]["sample_rate"]) == 8000
            before = {path: digest(path) for path in (control, intended)}
            control_report = json.loads(run(
                [
                    str(binary), "check", control.name,
                    "--profile", str(audio_only_profile), "--format", "json",
                ],
                cwd=work,
            ).stdout)
            assert control_report["result"] == "pass", control_report
            assert control_report["input"] == control.name, control_report
            for input_name in ("file:clip.wav", "./file:clip.wav", str(intended)):
                result = run(
                    [
                        str(binary), "check", input_name,
                        "--profile", str(audio_only_profile), "--format", "json",
                    ],
                    expected_code=1,
                    cwd=work,
                )
                colon_report = json.loads(result.stdout)
                assert colon_report["input"] == input_name, colon_report
                assert colon_report["result"] == "fail", colon_report
                assert [
                    (f["code"], f["actual"]) for f in colon_report["findings"]
                ] == [("AUDIO_SAMPLE_RATE_NOT_ALLOWED", 8000)], colon_report
            assert all(digest(path) == original for path, original in before.items())
            print("PASS: protocol-like filenames inspect the intended local media, not a sibling.")

        # Every audio stream must satisfy the profile; the second track deliberately
        # violates both the sample-rate and channel-count requirements.
        multi_audio = media_dir / "multiple audio tracks.mp4"
        run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error",
                "-f", "lavfi", "-i", "testsrc=size=640x360:rate=25",
                "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000",
                "-f", "lavfi", "-i", "sine=frequency=880:sample_rate=44100",
                "-map", "0:v:0", "-map", "1:a:0", "-map", "2:a:0",
                "-t", "2", "-c:v", "libx264", "-preset", "ultrafast",
                "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "64k",
                "-ac:a:0", "2", "-ac:a:1", "1", "-shortest", str(multi_audio),
            ]
        )
        multi_audio_profile = work / "multi-audio.toml"
        multi_audio_profile.write_text(
            """schema_version = 1
name = "Consistent Audio Tracks"

[file]
format_tokens_any = ["mp4"]
min_duration_seconds = 1.0

[video]
required = true
codecs_any = ["h264"]
widths_any = [640]
heights_any = [360]
frame_rates_any = ["25/1"]

[audio]
required = true
codecs_any = ["aac"]
sample_rates_hz_any = [48000]
channels_any = [2]
""",
            encoding="utf-8",
        )
        ma_streams = probe_streams(multi_audio)
        assert len(ma_streams) == 3, ma_streams
        assert ma_streams[0]["index"] == 0 and ma_streams[0]["codec_type"] == "video", ma_streams
        assert ma_streams[1]["index"] == 1 and ma_streams[1]["codec_type"] == "audio", ma_streams
        assert ma_streams[1]["codec_name"] == "aac", ma_streams
        assert int(ma_streams[1]["sample_rate"]) == 48000 and int(ma_streams[1]["channels"]) == 2, ma_streams
        assert ma_streams[2]["index"] == 2 and ma_streams[2]["codec_type"] == "audio", ma_streams
        assert ma_streams[2]["codec_name"] == "aac", ma_streams
        assert int(ma_streams[2]["sample_rate"]) == 44100 and int(ma_streams[2]["channels"]) == 1, ma_streams
        multi_audio_result = run(
            [
                str(binary), "check", str(multi_audio),
                "--profile", str(multi_audio_profile), "--format", "json",
            ],
            expected_code=1,
        )
        multi_audio_report = json.loads(multi_audio_result.stdout)
        multi_audio_findings = multi_audio_report["findings"]
        assert multi_audio_report["result"] == "fail", multi_audio_report
        assert multi_audio_report["summary"]["checks_failed"] == 2, multi_audio_report
        assert {
            (f["code"], f["target"], f["field"], f["actual"])
            for f in multi_audio_findings
        } == {
            ("AUDIO_SAMPLE_RATE_NOT_ALLOWED", "audio[2]", "audio[2].sample_rate", 44100),
            ("AUDIO_CHANNEL_COUNT_NOT_ALLOWED", "audio[2]", "audio[2].channels", 1),
        }, multi_audio_findings
        print("PASS: every audio track is checked; only the non-conforming audio[2] track fails.")

        # Negative control: video-only media must fail when audio is required.
        missing_audio = run(
            [
                str(binary), "check", str(video_only),
                "--profile", str(multi_audio_profile), "--format", "json",
            ],
            expected_code=1,
        )
        missing_audio_report = json.loads(missing_audio.stdout)
        assert missing_audio_report["result"] == "fail", missing_audio_report
        assert [
            (f["code"], f["target"]) for f in missing_audio_report["findings"]
        ] == [("AUDIO_STREAM_MISSING", "audio")], missing_audio_report["findings"]
        print("PASS: video-only media fails with AUDIO_STREAM_MISSING when audio is required.")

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
        assert output_path.read_text(encoding="utf-8") == passed.stdout, "output file differs from stdout JSON"
        report_hash = digest(output_path)
        run(base + ["--format", "json", "--output", str(output_path)], expected_code=4)
        assert digest(output_path) == report_hash, "existing report was overwritten"
        run(base + ["--format", "json", "--output", str(media)], expected_code=4)
        profile_hash = digest(video_only_profile)
        run(
            [
                str(binary), "check", str(video_only),
                "--profile", str(video_only_profile), "--format", "json",
                "--output", str(video_only_profile),
            ],
            expected_code=4,
        )
        assert digest(video_only_profile) == profile_hash, "profile file was overwritten"
        print("PASS: existing output, input-path, and profile-path overwrites are refused (exit code 4).")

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
