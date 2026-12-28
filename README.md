# **AI SLOP - 100% VIBE CODED**

# DiskWard

DiskWard is a local, open-source disk-cleanup utility for Windows, written in Rust. It helps you review potential cleanup candidates without automatically deleting files.

**Version 0.4.0 — beta candidate.** Tested on Windows 10 Pro (64-bit); a fresh Windows installation and other Windows versions have not yet been validated. Always test with nonessential files and keep backups.

## Download and install

1. Download **DiskWardSetup-0.4.exe** from the project's Releases page when a release is available. Alternatively, download the **DiskWard-0.4-portable.zip** archive, verify it, extract it, and run DiskWard-0.4.exe.
2. Compare its SHA-256 checksum with the release's SHA256SUMS.txt before opening it.
3. Run the installer and follow the English prompts. Installation is per-user; administrator access is not required.
4. Open DiskWard and use Settings to choose your language, theme, text size and log retention.

This release candidate is intentionally unsigned. Windows may warn about an unknown publisher. A checksum verifies file integrity but does not establish publisher identity. Do not bypass an unexpected Windows security warning.

## How to use

- Choose a folder to analyze. Start with a small test folder.
- Review results, filters, file ages, sizes and protection explanations.
- Select only files you intend to move to the Recycle Bin.
- Review the selected folders and files in the confirmation dialogs before proceeding.
- Restore files from the Windows Recycle Bin if needed, subject to Windows retention and capacity settings.

## Features

- Manual, two-step cleanup confirmation; no permanent-delete fallback.
- Independent backend checks for protected locations, file identity, hard links and unsafe paths.
- Local settings, light and dark themes, adjustable text size (default 17), and a local activity journal (default retention seven days).
- Scan progress, cancellation, approximate remaining time and filtered results.
- Six UI languages: English (default), Russian, German, French, Italian and Arabic. Native Windows dialogs use the OS language. Arabic labels support contextual shaping and bidirectional display, but native editable controls do not yet have full RTL editing support.
- No automatic data transmission or account requirement.

## Build from source

Install the Rust Windows GNU toolchain and a compatible GCC/MinGW linker, or use the MSVC Rust toolchain with the Visual Studio C++ Build Tools. In PowerShell, from the repository root:

    cargo +stable-x86_64-pc-windows-gnu test --release --locked
    cargo +stable-x86_64-pc-windows-gnu build --release --locked --bin diskward
    $env:DISKWARD_PAYLOAD = (Resolve-Path .\target\release\diskward.exe).Path
    cargo +stable-x86_64-pc-windows-gnu test --release --locked --features installer --bin diskward-setup
    cargo +stable-x86_64-pc-windows-gnu build --release --locked --features installer --bin diskward-setup

You may substitute the MSVC toolchain for GNU throughout. If CARGO_TARGET_DIR is configured, adjust the payload path accordingly. The ignored recycle integration test moves only a synthetic temporary fixture; run it explicitly only in a dedicated Windows test environment.

The installer defaults to English. Optional command-line language codes are en, ru, de, fr, it and ar (for example: --lang de).

## Safety and privacy

No cleanup tool can guarantee protection against all filesystem races, unexpected OS behavior or privileged interference. Keep important files backed up. See SECURITY.md for details, LOCALIZATION_REPORT.md for current validation, and DEPENDENCY_LICENSES.md for the dependency inventory.

## License and credits

Copyright (c) 2026 Abel Blanc. DiskWard is licensed under the MIT License; see LICENSE. Third-party components retain their own licenses; see THIRD_PARTY_NOTICES.txt and DEPENDENCY_LICENSES.md.

## Screenshots

All images show the actual version 0.4 interface rendered with synthetic demonstration data.

![Scan scope and results (light theme)](docs/screenshots/01-analysis-light.png)

[Results in light theme](docs/screenshots/02-results-light.png) | [Dark theme](docs/screenshots/03-results-dark.png) | [Settings](docs/screenshots/04-settings.png) | [Cleanup review](docs/screenshots/05-cleanup-review.png)
