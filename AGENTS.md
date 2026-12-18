# Monteblanc contributor instructions

This document describes the local checkout. See [BUILD.md](BUILD.md) for toolchain setup, [CONTRIBUTING.md](CONTRIBUTING.md) for checks, and [MONTEBLANC.md](MONTEBLANC.md) for input and clipboard behavior.

## Code map

- `src-tauri/src/shortcut/`: global shortcut backends and binding management.
- `src-tauri/src/actions.rs`, `transcription_coordinator.rs`, and `managers/`: recording, transcription, post-processing, and history.
- `src-tauri/src/clipboard.rs`, `delivery_policy.rs`, and `macos_delivery.rs`: output lifecycle and platform-specific clipboard delivery.
- `src-tauri/src/engine_supervisor/`: isolated speech worker process, model loading, streaming, and recovery.
- `src-tauri/src/settings.rs` and `src/stores/settingsStore.ts`: defaults, persistence, and UI synchronization.
- `src/components/` and `src/i18n/`: app shell, model selection, settings, onboarding, and translation catalogs. `src/bindings.ts` is generated from the Rust commands and types.
- `assets/` and `src-tauri/{icons,resources}/`: editable mark and packaged assets. `python3 scripts/generate-monteblanc-icons.py` regenerates app and tray icons using ImageMagick.

## Verification

Develop and run checks inside the checkout. Use existing lockfiles. Start with `bun install --frozen-lockfile`, `bun run build`, `bun run lint`, `bun run test:keyboard`, and `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib`. Run `bun run check:translations` for strings and `bun run check:color-fallbacks` for theme changes. Use the manual matrix for OS-level behavior.

Test with synthetic audio and neutral text. Avoid real clipboard data, settings dumps, transcript contents and API keys in diagnostics or test logs. Report separately what you verified at the unit, bundle, and live-app levels.

Keep the macOS bundle ID `io.monteblanc.desktop` independent. Do not send automatic Enter from the guarded paste route, bypass operating-system permission denials, or install a release from another project's update feed. Do not publish, install, or request broader permissions as a side effect of a local build or code review.
