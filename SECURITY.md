# Security policy

DiskWard 0.4 is a beta candidate. Please test only with nonessential data and keep backups.

## Reporting vulnerabilities

When private vulnerability reporting is enabled, use the [private reporting form](https://github.com/abelblanc/DiskWard/security/advisories/new). Until that feature is available, open an issue asking the maintainer (Abel Blanc) for a private contact method, without including vulnerability details. Never post exploit details, private logs, or personal file paths in a public issue.

## Cleanup safeguards

- Only individually selected, eligible files may be moved after two explicit confirmation steps. Normal operation does not require elevation.
- The backend rechecks original and resolved paths, file type and attributes, metadata, Windows 128-bit file identity and link count; uncertainty, hard links and protected locations are blocked.
- Only files on fixed local drives are eligible. Cleanup uses the Windows Recycle Bin API, with no permanent-delete fallback.
- No software can promise protection against all filesystem races, malicious privileged processes or future OS bugs; keep backups, especially before large cleanup operations.
- Test fixtures are synthetic. The current local tests do not establish compatibility on a fresh Windows installation.

## Distribution

DiskWard release files are intentionally unsigned. Windows may warn about an unknown publisher or block execution under certain security policies. Compare the published SHA-256 checksums before use; they verify integrity but do not identify the publisher. Review the dependency lockfile, release build provenance and license notices before distributing a new version.
