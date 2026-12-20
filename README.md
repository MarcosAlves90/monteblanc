# Monteblanc

<img src="assets/monteblanc.svg" width="112" height="112" alt="Monteblanc snow-covered mountain icon">

Monteblanc turns speech into text on macOS and Windows. Dictate locally, optionally rewrite the transcript with a model you configure, and review the result before sending it.

![Illustrated Monteblanc demo: dictation becomes a short Claude Code draft, preserving “do not modify any files” without sending it.](assets/monteblanc-demo.gif)

- **Dictate locally:** choose a speech model, assign global shortcuts, or transcribe a supported audio or video file.
- **Rewrite on demand:** choose a provider and a prompt to clean up a transcript or turn it into instructions.
- **Recover your text:** copy it from History or use the clipboard if the destination does not accept an automatic paste.

## Install

Download the installer and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/MarcosAlves90/monteblanc/releases), or [build from source](BUILD.md).

| Platform | Package | Requirements |
| --- | --- | --- |
| macOS | Apple Silicon `.dmg` | Open `Monteblanc.app` and allow microphone access when prompted. |
| Windows | x64 `-setup.exe` | Windows 10/11 with Microsoft Edge WebView2; setup can fetch it if missing. No administrator account is needed for a standard per-user install. |

After installation, download or select a local speech model. macOS packages are ad hoc signed, not Apple-notarized. Windows packages are not Authenticode-signed. See the [release and verification notes](BUILD.md#desktop-release).

## Use

| Action | macOS | Windows |
| --- | --- | --- |
| Start dictation | **Option + Shift + F8** | **Ctrl + Space** |
| Dictate with rewriting enabled | **Option + Shift + F9** | **Ctrl + Shift + Space** |
| Cancel | **Escape** | **Escape** |
| Recover text that was not pasted | **Command + V**, or copy from History | **Ctrl + V**, or copy from History |

Change shortcuts and models in Settings. Keep the intended field focused until processing finishes. Monteblanc checks the foreground app on macOS and the native foreground window and control on Windows; it cannot see every tab, terminal pane, or web field. The default workflow never presses Enter. See the [delivery notes](MONTEBLANC.md).

## Privacy

- **Speech recognition is local.** Downloading a model uses the network.
- **Rewriting is optional.** It sends **text**, not audio, to your configured provider. A local gateway may still call a remote model.
- **History and recordings stay on your device.** In copy mode, other apps, including clipboard managers, can read the resulting text from the system clipboard. Monteblanc does not import another app’s settings or history.

## Troubleshooting

- **Nothing happens when you press a shortcut:** check for a conflict with another app, an input method, or media keys.
- **The transcript did not paste:** use the clipboard or History. On Windows, Monteblanc does not inject into elevated apps; paste manually instead. On macOS, review the destination’s [input permissions](MONTEBLANC.md#macos).
- **An external settings edit did not apply:** close and reopen the app; check the [versioned configuration format](BUILD.md#edit-settings-outside-the-app).

## Development

- [Build, test, and edit settings from a file](BUILD.md)
- [Keyboard, clipboard, and verification notes](MONTEBLANC.md)
- [Contributing](CONTRIBUTING.md) and [translations](CONTRIBUTING_TRANSLATIONS.md)

Built with Rust, Tauri, and React. Monteblanc is based on [Handy v0.10.3](https://github.com/cjpais/Handy/releases/tag/v0.10.3), by CJ Pais and contributors (upstream commit `bd77b22ee33231114da09aff91b37810b9d0e955`). The original [MIT license](LICENSE) and copyright notice are retained. Monteblanc does not use Handy’s application update feed.

## Related tools

[Vesuvio](https://github.com/MarcosAlves90/vesuvio) keeps recently copied text and images within reach on macOS.
