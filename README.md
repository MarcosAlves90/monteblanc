# Monteblanc

<img src="assets/monteblanc.svg" width="112" height="112" alt="Monteblanc snow-covered mountain icon">

Monteblanc turns speech into text on your Mac. Dictate locally, optionally rewrite the transcript with a model you configure, and review the result before sending it.

![Illustrated Monteblanc demo: dictation becomes a short Claude Code draft, preserving “do not modify any files” without sending it.](assets/monteblanc-demo.gif)

- **Dictate locally:** choose a speech model, assign global shortcuts, or transcribe a supported audio or video file.
- **Rewrite on demand:** choose a provider and a prompt to clean up a transcript or turn it into instructions.
- **Recover your text:** copy it from History or use the clipboard if the destination does not accept an automatic paste.

## Install

Download the [Apple Silicon preview and SHA-256 checksum](https://github.com/MarcosAlves90/monteblanc/releases), or [build from source](BUILD.md). Open `Monteblanc.app`, allow microphone access, then download or select a local speech model.

The preview is ad hoc signed, not Apple-notarized. There is no installer for other platforms.

## Use

| Action | Control |
| --- | --- |
| Start dictation | **Option + Shift + F8** |
| Start dictation with rewriting | **Option + Shift + F9**, once post-processing is enabled |
| Cancel | **Escape** |
| Change shortcuts or models | Open Settings |
| Recover text that was not pasted | Press **Command + V** if it is still on the clipboard, or copy it from History |

Leave the intended field focused while processing, including the same window, tab, or terminal pane. Monteblanc can check which **application** is active, not which field inside it. The default workflow does not press Enter. Automatic insertion into a live terminal remains unverified; see the [macOS delivery and test notes](MONTEBLANC.md).

## Privacy

- **Speech recognition is local.** Downloading a model uses the network.
- **Rewriting is optional.** It sends **text**, not audio, to your configured provider. A local gateway may still call a remote model.
- **History and recordings stay on the Mac.** In copy mode, other apps, including clipboard managers, can read the resulting text from the system clipboard. Monteblanc does not import another app’s settings or history.

## Troubleshooting

- **Nothing happens when you press a shortcut:** check for a conflict with another dictation app or macOS media keys.
- **The transcript did not paste:** use **Command + V** or History. On macOS 27.3 and later, grant access only to the intended destination in **Privacy & Security → System & App Protection Override**; see the [delivery notes](MONTEBLANC.md).
- **An external settings edit did not apply:** close and reopen the app; check the [versioned configuration format](BUILD.md#edit-settings-outside-the-app).

## Development

- [Build, test, and edit settings from a file](BUILD.md)
- [Keyboard, clipboard, and verification notes](MONTEBLANC.md)
- [Contributing](CONTRIBUTING.md) and [translations](CONTRIBUTING_TRANSLATIONS.md)

Built with Rust, Tauri, and React. Monteblanc is based on [Handy v0.10.3](https://github.com/cjpais/Handy/releases/tag/v0.10.3), by CJ Pais and contributors (upstream commit `bd77b22ee33231114da09aff91b37810b9d0e955`). The original [MIT license](LICENSE) and copyright notice are retained. Monteblanc does not use Handy’s application update feed.

## Related tools

[Vesuvio](https://github.com/MarcosAlves90/vesuvio) keeps recently copied text and images within reach on macOS.
