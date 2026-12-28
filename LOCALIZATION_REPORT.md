# DiskWard 0.4 — Localization report

- 204 catalog entries, translated into English, German, French, Italian and Arabic; Russian retained. Placeholder sequences and newline counts validated.
- English is default; language selector in Settings persists its ISO language code in the separate 0.4 settings file. Native Windows file pickers retain OS language.
- Arabic: right-side analysis pane, mirrored horizontal rows, Arabic contextual reshaping, Unicode bidi and host font fallback. Native editable fields and arbitrary filenames still use egui's standard text behavior; this is not full native RTL editing. Arabic glyph availability verified headlessly.
- Main screen, settings and both cleanup confirmations rendered headlessly in all six languages and both themes. Sorting and cleanup protections remain language-independent; names/paths not translated.
- 30 ordinary tests passed, one actual recycle test on a synthetic fixture passed, one installer test passed (32 total); no failed tests.
- 133 target dependency versions checked with OSV, zero known matches returned. Third-party notice sections: 133. No system fonts distributed.
- Fresh Windows installation and other Windows versions have not been independently tested.
