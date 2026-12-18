# Contributing to Monteblanc

Start with the [build guide](BUILD.md) and read the [architecture notes](AGENTS.md). Keep patches focused: if you touch keyboard delivery, test it separately from live transcription and remote rewriting.

## Reporting a problem

Include the platform, build version, shortcut backend, paste and clipboard modes, focused application, and steps to reproduce with a **synthetic** phrase. For delivery issues, say whether the transcript appeared in History, whether manual paste worked, and whether automatic paste did nothing or duplicated text. Don't attach real dictations, audio, clipboard contents, API keys, or raw settings files.

## Submitting a change

- Preserve features outside the specific change and test permission denials, focus changes, cancellation, and overlapping dictations where relevant.
- Keep Rust platform-specific code behind the appropriate target gate. Add a focused regression test when an important behavior can be exercised without posting events to another application.
- For user-visible strings, update the English catalog and follow [the translation guide](CONTRIBUTING_TRANSLATIONS.md). Verify the tray icon and on-screen indicators where the change affects them.
- Run the [build and validation checks](BUILD.md#validation). Report the commands and results, where you tested, and what wasn't verified. Passing a unit test is not evidence of end-to-end insertion.
- Do not publish a local build, register a new update feed, change signing identities, or edit unrelated machine settings just to test a patch.

The project is distributed under the [MIT license](LICENSE). Retain original copyright and attribution notices when modifying or redistributing it.
