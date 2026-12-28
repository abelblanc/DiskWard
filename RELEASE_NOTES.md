# DiskWard 0.4.0 — beta candidate

## Highlights

- New localization: English is the default, with Russian, German, French, Italian and Arabic selectable in Settings.
- Translated interface, safety prompts, installer and activity log presentation.
- Retained independent Windows file safety checks, Recycle Bin-only cleanup, two-stage confirmation, local settings and journal.
- Arabic contextual shaping, bidirectional label display and right-side analysis navigation.

## Validation

- 32 tests passed: 30 ordinary tests, one synthetic Recycle Bin integration test, and one installer test.
- All six languages and both themes were rendered headlessly; native RTL editing remains limited.
- 133 Windows-target dependency versions checked against OSV at the time of the audit, with no known matches returned. This is not a guarantee of security.

## Known limitations

- Fresh Windows installations and other Windows versions have not been independently validated.
- Installer and executable are intentionally unsigned; Windows may warn about an unknown publisher. Verify the SHA-256 checksums.
- Native Windows file-picker dialogs use the OS language.
- Back up important files before using any cleanup utility.

MIT License. Copyright (c) 2026 Abel Blanc.
