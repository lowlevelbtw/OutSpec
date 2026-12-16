# Installation

OutSpec is a command-line validator. It requires **FFprobe** at runtime; the OutSpec executable does not bundle FFmpeg or FFprobe.

## Binary releases

When a versioned Git tag is pushed and all release builds succeed, the release workflow creates a **draft** GitHub Release with archives for:

- Windows x86-64 (`x86_64-pc-windows-msvc`)
- Linux x86-64 (`x86_64-unknown-linux-gnu`)
- macOS Apple silicon (`aarch64-apple-darwin`)
- macOS Intel (`x86_64-apple-darwin`)

Download the archive matching your operating system and CPU architecture from the [GitHub Releases page](https://github.com/lowlevelbtw/OutSpec/releases). Draft releases are not public downloads until the owner reviews and publishes them.

Each archive contains the OutSpec executable, the repository's Apache-2.0 license, README, example profile, authorship/contribution information, and all documentation linked from the README. A SHA-256 sidecar accompanies each archive. The release also contains a combined `SHA256SUMS.txt` manifest and GitHub artifact build-provenance attestations.

### Verify an archive

Replace `<version>` and `<target>` with the downloaded archive's actual version (including the `v` prefix) and target. Run from the directory containing the archive and its `.sha256` sidecar. Continue only if verification succeeds.

Linux:

```sh
archive='outspec-<version>-<target>.tar.gz'
(
  expected=$(awk -v name="$archive" 'NF == 2 && $2 == name && length($1) == 64 && $1 !~ /[^0-9a-fA-F]/ { digest = $1; matches++ } END { if (NR != 1 || matches != 1) exit 1; print digest }' "$archive.sha256") || { echo "Invalid or missing checksum for $archive" >&2; exit 1; }
  printf '%s  %s\n' "$expected" "$archive" | sha256sum --check -
)
```

macOS:

```sh
archive='outspec-<version>-<target>.tar.gz'
(
  expected=$(awk -v name="$archive" 'NF == 2 && $2 == name && length($1) == 64 && $1 !~ /[^0-9a-fA-F]/ { digest = $1; matches++ } END { if (NR != 1 || matches != 1) exit 1; print digest }' "$archive.sha256") || { echo "Invalid or missing checksum for $archive" >&2; exit 1; }
  printf '%s  %s\n' "$expected" "$archive" | shasum -a 256 --check -
)
```

Windows PowerShell:

```powershell
$archive = 'outspec-<version>-<target>.zip'
$sidecar = "$archive.sha256"
$raw = Get-Content -LiteralPath $sidecar -Raw -ErrorAction Stop
if ([string]::IsNullOrWhiteSpace($raw)) { throw "Empty checksum file: $sidecar" }
$entry = $raw.Trim() -split '\s+', 2
if ($entry.Count -ne 2 -or $entry[0] -notmatch '^[0-9a-fA-F]{64}$' -or $entry[1] -cne $archive) {
    throw "Invalid checksum or archive name in $sidecar"
}
$expected = $entry[0].ToLowerInvariant()
$actual = (Get-FileHash -LiteralPath $archive -Algorithm SHA256 -ErrorAction Stop).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "SHA-256 mismatch for $archive" }
Write-Host "OK: $archive"
```

The calculated hash must match the sidecar. Artifact provenance can be inspected with GitHub CLI's `gh attestation verify` command; see [GitHub artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations).

### Extract and check prerequisites

After extraction, check the executable and FFprobe:

```text
outspec --version
ffprobe -version
```

On Linux/macOS, ensure `outspec` is executable (`chmod +x outspec` if needed). Add its directory to `PATH` if you want to invoke it from any working directory.

Install FFprobe separately using a trusted FFmpeg distribution for your operating system. See the [FFmpeg download page](https://ffmpeg.org/download.html). Common package-manager commands are:

- Ubuntu/Debian: `sudo apt-get install ffmpeg`
- macOS with Homebrew: `brew install ffmpeg`
- Windows with Chocolatey: `choco install ffmpeg`

After installation, open a new terminal and verify `ffprobe -version`. OutSpec does not download, install, bundle, or update FFprobe for you.

## Code signing and operating-system trust

The v0.1 release workflow does **not** apply Windows Authenticode signing or an Apple Developer ID signature, and it does not notarize macOS binaries. GitHub artifact provenance attestations and SHA-256 checksums help verify origin and integrity, but they are not operating-system code signatures and do not prevent SmartScreen or Gatekeeper warnings. Do not treat an attestation as a code-signing certificate.

## Build from source

Requirements: Rust 1.85.0 or newer and FFprobe on `PATH`.

```sh
cargo build --locked --release
./target/release/outspec --version
```

On Windows, the executable is `target\release\outspec.exe`.

## First validation

From the extracted release directory:

Linux/macOS:

```sh
./outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

Windows PowerShell:

```powershell
.\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

The example profile is illustrative, not an official requirement for any platform, client, broadcaster, or distribution service. Create a separate version-controlled TOML profile for each real delivery contract.

See [Profile Reference](PROFILE_REFERENCE.md), [Report Schema](REPORT_SCHEMA.md), and [Exit Codes](EXIT_CODES.md) for exact behavior.
