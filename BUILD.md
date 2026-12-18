# Build Monteblanc

Run these commands from an existing Monteblanc checkout. No app installation or publication is part of the build.

## Prerequisites

Install stable [Rust](https://rustup.rs/), [Bun](https://bun.sh/), [CMake](https://cmake.org/), and the platform's [Tauri 2 prerequisites](https://tauri.app/start/prerequisites/).

- **macOS:** Xcode Command Line Tools (`xcode-select --install`) and CMake on `PATH`. Builds in this checkout have been verified on Apple Silicon.
- **Windows:** Microsoft C++ Build Tools and the [Vulkan SDK](https://vulkan.lunarg.com/sdk/home). Open a new terminal after installing the SDK so `VULKAN_SDK` is available.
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

If a native dependency rejects CMake's policy version on macOS, run the same task with `CMAKE_POLICY_VERSION_MINIMUM=3.5` in that shell.

For a local macOS app bundle:

```sh
bun run tauri build --debug --bundles app
```

The package is `Monteblanc.app`, normally under `src-tauri/target/debug/bundle/macos/`. If you set a custom Cargo target directory, look under that directory instead. Use `--bundles app` without `--debug` for a release-profile app. Keep the bundle intact. Local macOS builds are ad-hoc signed; they are not Apple-notarized releases.

Monteblanc's identity is `io.monteblanc.desktop`. If macOS denies input after a rebuild, first verify the exact bundle you opened and review its own permissions in System Settings. A stale grant for an older ad-hoc signature can appear enabled. Do not reset unrelated apps' permissions or disable security protections.

Windows and Linux inherited platform build targets; they have not been verified by the macOS build. For a quick compile without installer generation, use `bun run tauri build --no-bundle`. On Windows, a shorter checkout or `CARGO_TARGET_DIR` can help if native tools report a path-length error. See [Linux Wayland troubleshooting](docs/troubleshooting/ubuntu-26-04-gnome-wayland/README.md) for inherited desktop behavior.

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
