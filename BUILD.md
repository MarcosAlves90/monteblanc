# Build Monteblanc

Run these commands from an existing Monteblanc checkout. No app installation or publication is part of the build.

## Prerequisites

Install stable [Rust](https://rustup.rs/), [Bun](https://bun.sh/), [CMake](https://cmake.org/), and the platform's [Tauri 2 prerequisites](https://tauri.app/start/prerequisites/).

- **macOS:** Xcode Command Line Tools (`xcode-select --install`) and CMake on `PATH`. Builds in this checkout have been verified on Apple Silicon.
- **Windows x64:** Microsoft C++ Build Tools with MSVC and a Windows SDK, the [Vulkan SDK](https://vulkan.lunarg.com/sdk/home), and Git. Open a fresh x64 Developer PowerShell so the build tools and `VULKAN_SDK` are available. The package includes native CPU backends and the Vulkan backend; recognition does not require a Vulkan-capable GPU.
- **Linux:** compiler toolchain, ALSA and libevdev development libraries, Vulkan tooling, GTK 3, WebKitGTK 4.1, and GTK Layer Shell. Example for Debian/Ubuntu:

  ```sh
  sudo apt install build-essential clang libclang-dev libevdev-dev libasound2-dev pkg-config \
    libssl-dev libvulkan-dev vulkan-tools glslc spirv-headers glslang-tools libgtk-3-dev \
    libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev libgtk-layer-shell-dev \
    patchelf cmake
  ```

Bundled transcribe.cpp libraries and resources must remain beside the installed app where its bundle expects them. Don't use a raw executable as a substitute for a package on another computer.

## Development and local bundle

```sh
bun install --frozen-lockfile
bun run tauri dev
```

When changing Rust commands or events, regenerate the checked-in TypeScript bindings with `MONTEBLANC_EXPORT_BINDINGS=1 bun run tauri dev`. A normal launch never writes bindings to the source checkout.

If a native dependency rejects CMake's policy version on macOS, run the same task with `CMAKE_POLICY_VERSION_MINIMUM=3.5` in that shell.

For a local macOS app bundle:

```sh
bun run tauri build --debug --bundles app
```

The package is `Monteblanc.app`, normally under `src-tauri/target/debug/bundle/macos/`. If you set a custom Cargo target directory, look under that directory instead. Use `--bundles app` without `--debug` for a release-profile app. Keep the bundle intact. Local macOS builds are ad-hoc signed; they are not Apple-notarized releases.

Monteblanc's identity is `io.monteblanc.desktop`. If macOS denies input after a rebuild, first verify the exact bundle you opened and review its own permissions in System Settings. A stale grant for an older ad-hoc signature can appear enabled. Do not reset unrelated apps' permissions or disable security protections.

For a local Windows x64 installer, run in x64 Developer PowerShell:

```powershell
bun install --frozen-lockfile
$env:CMAKE_POLICY_VERSION_MINIMUM = '3.5'
bun run tauri build --target x86_64-pc-windows-msvc --bundles nsis -- --locked
```

The installer is under `src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`. Keep the installed tree intact: the executable and its speech worker use adjacent DLLs and resources. A short checkout path or `CARGO_TARGET_DIR` helps with Windows path limits. For native runtime staging, use the Windows CI job as the reference. Linux is not in the desktop release matrix; see [Linux Wayland troubleshooting](docs/troubleshooting/ubuntu-26-04-gnome-wayland/README.md) for inherited behavior.

To exercise the packaged Windows speech worker without a microphone, run the
[Windows file-transcription harness](docs/windows-file-transcription-qa.md).

## Desktop release

Both installers come from the same source tree and version. The native build jobs package macOS Apple Silicon and Windows x64, then upload the validated installers. Check the candidate on the target devices using the [native QA matrix](MONTEBLANC.md#manual-qa) before tagging. The `vMAJOR.MINOR.PATCH` tag must match the application version and point to a commit on `main`. Release automation only publishes after both packages pass; it includes a SHA-256 manifest for both downloads.

To compare a download with the release manifest:

```sh
shasum -a 256 -c SHA256SUMS.txt
```

On Windows, `Get-FileHash -Algorithm SHA256 .\Monteblanc-Windows-x64-setup.exe` displays the hash to compare with the matching line. A matching hash checks the download against the release, not publisher identity. The macOS package is ad hoc signed rather than notarized, and Windows packages have no Authenticode signature. There is no automatic updater.

## Validation

```sh
bun run build
bun run lint
bun run test:keyboard
bun run check:translations
bun run check:color-fallbacks
cargo test --locked --manifest-path src-tauri/Cargo.toml --lib
```

For browser smoke tests, install the Playwright Chromium fixture once and run:

```sh
bunx playwright install chromium
bun run test:playwright
```

Some Rust audio/worker tests are intentionally ignored by the regular suite. They need a compatible, local model file and a synthetic 16 kHz mono WAV, and tests of streaming behaviors need a streaming-capable speech model. See the fixture requirements in [the worker tests](src-tauri/src/engine_supervisor/supervisor.rs). Do not swap in real private recordings. Run the [native QA checks](MONTEBLANC.md#manual-qa) separately; browser smoke tests don't exercise OS permission prompts or automatic paste in another app.

## Edit settings outside the app

Monteblanc creates a private, versioned `config.json` alongside its app data:
- macOS: `~/Library/Application Support/io.monteblanc.desktop/config.json`
- Windows: `%APPDATA%\io.monteblanc.desktop\config.json` (`Data\config.json` if using portable mode).
Close Monteblanc, edit the file, then reopen it. The outer object must contain
`"schema_version": 1` and a `"settings"` object. You can edit the generated file
in place or supply only the keys to change. Reopening imports the changes into
the app and writes an updated snapshot. UI changes are mirrored when the file
has not been independently edited. Do not edit it while the app is running.

For example, this selects Brazilian Portuguese and turns audio feedback off:

```json
{
  "schema_version": 1,
  "settings": {
    "app_language": "pt-BR",
    "audio_feedback": false
  }
}
```

The generated file lists the supported settings, including dictation language,
model, shortcut chords, appearance and post-processing prompts. API keys,
endpoint addresses, provider selection, automatic submission, external scripts,
and operating-system permissions are not editable through this file. A gateway's
underlying inference model is configured in that gateway, not by changing the
Monteblanc model alias. A malformed or unsupported file is left in place and
the app keeps its last saved settings; look for `Ignoring config.json` in the
app log and fix the file before reopening. Keep prompts free of credentials.
