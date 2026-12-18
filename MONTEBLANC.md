# Monteblanc: macOS shortcut and clipboard behavior

## What happens after a dictation

On macOS, the default shortcut backend is Tauri. The default shortcuts are **Option + Shift + F8** for dictation and **Option + Shift + F9** for dictation with post-processing. If you bind the keypad **Num Lock / Clear** key, assign it to only one app. The alternate shortcut backend is still available.

With **Copy to Clipboard**, a clipboard paste method, and auto-submit off, the macOS delivery flow is:

1. Remember the frontmost application when recording begins.
2. Wait for transcription and optional rewriting. Drop a canceled or superseded take before clipboard delivery.
3. Publish the resulting text once, keeping a newer clipboard copy if it replaced the observed contents during the delivery wait.
4. Only request a paste if the original application is still frontmost, macOS permits control of that destination app, and the just-published clipboard content is still current. There is no retry and no synthetic Enter in this path.

A dispatched paste is **not** proof of insertion; some apps reject simulated events. Switching windows, tabs, fields, or tmux panes in the same application may still change where text lands. If the permission or focus check fails, use manual paste; if a newer copy replaced the result, use History. The optional **Don't modify clipboard**, alternate output methods, and auto-submit modes use a separate compatibility path and don't have all of these guarantees.

On macOS 27.3 and later, use Privacy & Security → System & App Protection Override to grant Monteblanc access only to the apps where it should paste. Older versions use Accessibility for event posting. A grant to one destination does not grant access to another. Give only Monteblanc the microphone and input permissions required for the intended workflow. Leave operating-system protections enabled. A rebuilt, ad-hoc-signed app may need a fresh grant for its own app identity.

## Manual QA

Use a scratch document and a blank terminal input. Do not test in a live prompt containing a command or in password fields. Use synthetic phrases instead of private text.

| Try                                               | Expect                                                                                          |
| ------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Start/stop with each shortcut, then cancel once   | One take per trigger; cancel does not insert text                                               |
| Accents, emoji, and a rewrite with multiple lines | One paste request at most; no automatic Enter                                                   |
| Focus another application while processing        | No insertion in the second app; use manual paste or History                                     |
| Switch fields or tabs within the same application | Record this as a limitation of application-level targeting; don't treat it as a safety boundary |
| Deny the required event permission                | No automatic insertion; the transcript is recoverable                                           |
| Copy a distinct value during the delivery wait    | The newer clipboard value is retained                                                           |
| Use a real keypad with Num Lock / Clear           | The configured key starts/stops only Monteblanc; verify on the actual hardware                  |
| Try a blank Claude Code input in Ghostty          | Confirm whether exactly one draft appears without submission, or use manual ⌘V                  |

The Rust unit suite covers the policy, native event shape without posting events, and private pasteboard generation. The Apple Silicon app bundle and CLI were built and checked. Frontend build, lint, keyboard tests, translation checks, and Chromium smoke tests passed on an Apple Silicon Mac. Live microphone capture, physical Num Lock behavior, and actual insertion in Ghostty still require an interactive test. The local macOS build is ad-hoc signed, not Apple-notarized.

See [BUILD.md](BUILD.md) for reproducible commands.
