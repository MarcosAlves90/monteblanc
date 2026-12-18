# Monteblanc

<img src="assets/monteblanc.svg" alt="Snow-covered mountain icon" width="112">

Monteblanc is a desktop dictation app built with Rust, Tauri, and React. It turns speech into text on your computer, then optionally rewrites the transcript with a configured model. Use it to dictate a message, write a note, or prepare a Claude Code prompt without sending it automatically.

![Illustrated Monteblanc demo: dictation becomes a short Claude Code draft, preserving “do not modify any files” without sending it.](assets/monteblanc-demo.gif)

- **Dictation:** choose a local speech model, assign global shortcuts, and transcribe in other apps.
- **Post-processing:** choose a provider and a prompt to clean up or restructure the finished transcript.
- **History and files:** find previous takes, copy their text, and transcribe supported audio or video files.
- **Clipboard:** on macOS, the default mode keeps the text available even if the destination does not accept an automatic paste.

## Status

The [Releases page](https://github.com/MarcosAlves90/monteblanc/releases) contains the Apple Silicon preview and its SHA-256 checksum. The macOS preview is ad-hoc signed, not Apple-notarized. Automatic insertion into a live terminal remains unverified, and no installer is provided for other platforms.

## Getting started on macOS

1. Build the app using the [build guide](BUILD.md), then open `Monteblanc.app`.
2. Allow microphone access; give Monteblanc the input permissions macOS requests for the features you use.
3. Download or select a local speech model. Open a blank editable field for your first test.
4. **Option + Shift + F8** starts dictation. **Option + Shift + F9** starts dictation with post-processing once enabled. Use **Escape** to cancel, or change the shortcuts in Settings.

Leave the intended field focused while processing finishes, including the same window, tab, or terminal pane. The app can check that the frontmost **application** is the original one, not which field is active inside it. If text doesn't appear, paste it with **⌘V** or copy it from History. The default workflow does not press Enter. Read the [macOS delivery and test notes](MONTEBLANC.md) before relying on automatic insertion in a terminal.

Monteblanc has its own macOS app identity, permissions, settings, and history. It does not import data from an older app. If you run two dictation apps, give them different global shortcuts; macOS may reserve media keys unless you use the corresponding function-key mode.

## Privacy

Speech recognition runs with a local model. Downloading a model uses the network. Optional post-processing sends **text** to the provider you configure; a local API may in turn use a remote model. Dictation history and any retained recordings are stored on the computer. In copy mode, the finished transcript is also available to other apps through the system clipboard, including any clipboard manager you have installed.

## Development and credits

- [Build and test from source](BUILD.md)
- [Keyboard, clipboard, and verification notes](MONTEBLANC.md)
- [Contributing](CONTRIBUTING.md) and [translations](CONTRIBUTING_TRANSLATIONS.md)

**Original project:** Monteblanc is based on [Handy v0.10.3](https://github.com/cjpais/Handy/releases/tag/v0.10.3), created by CJ Pais and contributors (upstream commit `bd77b22ee33231114da09aff91b37810b9d0e955`). The original [MIT license](LICENSE) and copyright notice are retained. Monteblanc builds do not use the original project's application update feed.
