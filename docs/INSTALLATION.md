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

Linux/macOS:

```sh
sha256sum --check outspec-<version>-<target>.tar.gz.sha256
```

Windows PowerShell:

```powershell
$expected = (Get-Content .\outspec-<version>-<target>.zip.sha256).Split(' ')[0]
$actual = (Get-FileHash .\outspec-<version>-<target>.zip -Algorithm SHA256).Hash.ToLower()
if ($actual -ne $expected) { throw 'SHA-256 mismatch' }
```

The calculated hash must match the sidecar. Artifact provenance can be inspected with GitHub CLI's `gh attestation verify` command; see [GitHub artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations).

### Extract and check prerequisites

After extraction, check the executable and FFprobe:

```text
outspec --version
ffprobe -version
```

On Linux/macOS, ensure `outspec` is executable (`chmod +x outspec` if needed). Add its directory to `PATH` if you want to invoke it from any working directory.

Install FFprobe separately using a trusted FFmpeg distribution for your operating system. See the [FFmpeg download page](https://ffmpeg.org/download.html). OutSpec does not download, install, bundle, or update FFprobe for you.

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
