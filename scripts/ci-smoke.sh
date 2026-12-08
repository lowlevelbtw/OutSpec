#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${1:-$ROOT/target/release/outspec}"
PROFILE="$ROOT/profiles/example-1080p.toml"
for tool in ffmpeg ffprobe python3 sha256sum stat; do
  command -v "$tool" >/dev/null 2>&1 || { echo "required smoke-test tool not found: $tool" >&2; exit 1; }
done
[[ -x "$BIN" ]] || { echo "OutSpec binary not executable: $BIN" >&2; exit 1; }
[[ -f "$PROFILE" ]] || { echo "example profile missing: $PROFILE" >&2; exit 1; }
WORK="$(mktemp -d "${TMPDIR:-/tmp}/outspec-smoke.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
MEDIA_DIR="$WORK/Unicode delivery folder"
mkdir -p "$MEDIA_DIR"
MEDIA="$MEDIA_DIR/final export 日本語.mp4"
printf 'FFprobe: '
ffprobe -version | head -n 1
ffmpeg -hide_banner -loglevel error \
  -f lavfi -i 'testsrc=size=1920x1080:rate=25' \
  -f lavfi -i 'sine=frequency=1000:sample_rate=48000' \
  -t 2 -c:v libx264 -preset ultrafast -pix_fmt yuv420p \
  -c:a aac -b:a 128k -ac 2 -shortest "$MEDIA"
BEFORE_HASH="$(sha256sum "$MEDIA" | cut -d ' ' -f 1)"
BEFORE_STAT="$(stat -c '%s:%Y' "$MEDIA")"
"$BIN" check "$MEDIA" --profile "$PROFILE" --format json > "$WORK/pass.json"
python3 - "$WORK/pass.json" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as handle:
    report = json.load(handle)
assert report["result"] == "pass", report
assert report["summary"]["checks_evaluated"] == 13, report["summary"]
assert report["summary"]["checks_passed"] == 13, report["summary"]
assert report["summary"]["checks_failed"] == 0, report["summary"]
print("PASS: real FFprobe metadata matched the example profile (13/13 checks).")
PY
"$BIN" check "$MEDIA" --profile "$PROFILE" --format terminal > "$WORK/pass.txt"
"$BIN" check "$MEDIA" --profile "$PROFILE" --format markdown > "$WORK/pass.md"
grep -q 'PASS' "$WORK/pass.txt"
grep -q 'PASS' "$WORK/pass.md"
sed 's/widths_any = \[1920\]/widths_any = [1280]/' "$PROFILE" > "$WORK/fail-width.toml"
set +e
"$BIN" check "$MEDIA" --profile "$WORK/fail-width.toml" --format json > "$WORK/fail.json"
FAIL_STATUS=$?
set -e
[[ "$FAIL_STATUS" -eq 1 ]] || { echo "expected delivery exit 1, got $FAIL_STATUS" >&2; exit 1; }
python3 - "$WORK/fail.json" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as handle:
    report = json.load(handle)
assert report["result"] == "fail", report
codes = [item["code"] for item in report["findings"]]
assert "VIDEO_WIDTH_NOT_ALLOWED" in codes, codes
print("PASS: wrong width produced VIDEO_WIDTH_NOT_ALLOWED and exit 1.")
PY
"$BIN" check "$MEDIA" --profile "$PROFILE" --format json --output "$WORK/report.json"
REPORT_HASH="$(sha256sum "$WORK/report.json" | cut -d ' ' -f 1)"
set +e
"$BIN" check "$MEDIA" --profile "$PROFILE" --format json --output "$WORK/report.json" >/dev/null 2>"$WORK/overwrite.err"
OVERWRITE_STATUS=$?
set -e
[[ "$OVERWRITE_STATUS" -eq 4 ]] || { echo "expected output exit 4, got $OVERWRITE_STATUS" >&2; exit 1; }
[[ "$(sha256sum "$WORK/report.json" | cut -d ' ' -f 1)" == "$REPORT_HASH" ]] || { echo "existing report changed after refused overwrite" >&2; exit 1; }
[[ "$(sha256sum "$MEDIA" | cut -d ' ' -f 1)" == "$BEFORE_HASH" ]] || { echo "input media content changed" >&2; exit 1; }
[[ "$(stat -c '%s:%Y' "$MEDIA")" == "$BEFORE_STAT" ]] || { echo "input media size/mtime changed" >&2; exit 1; }
echo "PASS: real-media smoke test completed; input SHA-256 and metadata unchanged."
