//! Native Windows delivery for the default copy-and-paste mode.
//! Retains a manual-paste copy, never sends Enter and never escalates privilege.
use crate::delivery_policy::{plan, Delivery, Outcome};
use crate::settings::PasteMethod;
use std::mem::size_of;
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardOwner, GetClipboardSequenceNumber, OpenClipboard,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, GUITHREADINFO,
};

/// Opaque identities, not pointers to dereference. A PID alone cannot
/// distinguish two windows, or two native controls in the same window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Target {
    window: usize,
    focus: usize,
    process: u32,
    thread: u32,
}

pub(crate) fn foreground() -> Option<Target> {
    // SAFETY: HWNDs are queried as identifiers only; GUITHREADINFO has its
    // required size and remains live through the synchronous Win32 calls.
    unsafe {
        let window = GetForegroundWindow();
        if window.is_invalid() {
            return None;
        }
        let mut process = 0;
        let thread = GetWindowThreadProcessId(window, Some(&mut process));
        if thread == 0 || process == 0 {
            return None;
        }
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        GetGUIThreadInfo(thread, &mut info).ok()?;
        if info.hwndFocus.is_invalid()
            || info.hwndActive != window
            || GetForegroundWindow() != window
        {
            return None;
        }
        Some(Target {
            window: window.0 as usize,
            focus: info.hwndFocus.0 as usize,
            process,
            thread,
        })
    }
}

struct OpenBoard(bool);
impl OpenBoard {
    fn close(mut self) -> windows::core::Result<()> {
        // SAFETY: this guard still owns the open clipboard on this thread.
        unsafe { CloseClipboard()? };
        self.0 = false;
        Ok(())
    }
}
impl Drop for OpenBoard {
    fn drop(&mut self) {
        // SAFETY: this guard is created only after successfully opening the
        // clipboard and stays on the same thread.
        if self.0 {
            let _ = unsafe { CloseClipboard() };
        }
    }
}

struct OwnedBuffer(HGLOBAL);
impl Drop for OwnedBuffer {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: the buffer is either locally owned and unlocked or the
            // handle has been cleared following successful transfer.
            let _ = unsafe { GlobalFree(Some(self.0)) };
        }
    }
}

fn sequence() -> u32 {
    // SAFETY: no pointers passed. Zero means the clipboard sequence is unknown.
    unsafe { GetClipboardSequenceNumber() }
}

/// Observe a stable generation belonging to the window that published
/// the text. Compare two reads around the native ownership check.
fn owned_sequence(owner: HWND) -> Option<u32> {
    let first = sequence();
    // SAFETY: this is a read-only query, and HWND is compared, not dereferenced.
    let actual_owner = unsafe { GetClipboardOwner() }.ok()?;
    (first != 0 && owner == actual_owner && sequence() == first).then_some(first)
}

/// Commit only if the expected clipboard generation still holds under the
/// OS lock. Never read or snapshot the user's original clipboard.
fn publish(
    owner: HWND,
    expected: u32,
    text: &str,
    is_current: &impl Fn() -> bool,
) -> Result<Result<u32, Outcome>, String> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: all Win32 handles are scoped; the buffer holds exactly `wide`,
    // and SetClipboardData takes ownership only on success.
    unsafe {
        let mut buffer = OwnedBuffer(
            GlobalAlloc(GMEM_MOVEABLE, wide.len() * size_of::<u16>())
                .map_err(|e| format!("Could not allocate clipboard text: {e}"))?,
        );
        let dest = GlobalLock(buffer.0).cast::<u16>();
        if dest.is_null() {
            return Err("Could not lock clipboard text".into());
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), dest, wide.len());
        // GlobalUnlock returns zero when the lock count becomes zero.
        let _ = GlobalUnlock(buffer.0);

        OpenClipboard(Some(owner)).map_err(|e| format!("Could not open clipboard: {e}"))?;
        let board = OpenBoard(true);
        if !is_current() {
            return Ok(Err(Outcome::Cancelled));
        }
        if expected == 0 || sequence() != expected {
            return Ok(Err(Outcome::Superseded));
        }
        EmptyClipboard().map_err(|e| format!("Could not clear clipboard: {e}"))?;
        SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(buffer.0 .0)))
            .map_err(|e| format!("Could not publish clipboard text: {e}"))?;
        buffer.0 = HGLOBAL::default();
        // Windows can synthesize text formats while closing the clipboard.
        // A generation sampled while it was open can describe our own
        // unfinalized write and falsely look superseded once we send Ctrl+V.
        #[cfg(test)]
        let generation_before_close = sequence();
        board
            .close()
            .map_err(|e| format!("Could not close clipboard: {e}"))?;
        let finalized_generation = owned_sequence(owner);
        #[cfg(test)]
        eprintln!(
            "Unicode clipboard generation changed on close: {}",
            finalized_generation.is_some_and(|generation| generation != generation_before_close)
        );
        Ok(finalized_generation.ok_or(Outcome::Superseded))
    }
}

fn key(vk: VIRTUAL_KEY, released: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if released {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                ..Default::default()
            },
        },
    }
}

fn chord(method: PasteMethod) -> Vec<INPUT> {
    if method == PasteMethod::CtrlShiftV {
        vec![
            key(VK_CONTROL, false),
            key(VK_SHIFT, false),
            key(VK_V, false),
            key(VK_V, true),
            key(VK_SHIFT, true),
            key(VK_CONTROL, true),
        ]
    } else {
        vec![
            key(VK_CONTROL, false),
            key(VK_V, false),
            key(VK_V, true),
            key(VK_CONTROL, true),
        ]
    }
}

fn modifiers_up() -> bool {
    [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        // SAFETY: reading virtual modifier key state requires no pointer.
        .all(|vk| unsafe { GetAsyncKeyState(i32::from(vk.0)) } >= 0)
}

pub(crate) fn deliver(
    app: &AppHandle,
    text: String,
    target: Option<Target>,
    method: PasteMethod,
    delay_ms: u64,
    is_current: impl Fn() -> bool + Send + 'static,
) -> Result<Outcome, String> {
    if !is_current() || text.trim().is_empty() {
        return Ok(Outcome::Cancelled);
    }
    if text.contains('\0') {
        return Err("Windows clipboard text cannot contain an embedded NUL".into());
    }

    let initial = sequence();
    std::thread::sleep(Duration::from_millis(delay_ms));
    let (tx, rx) = mpsc::sync_channel(1);
    let app_clone = app.clone();
    app.run_on_main_thread(move || {
        let outcome = (|| {
            if !is_current() {
                return Ok(Outcome::Cancelled);
            }
            let owner = HWND(
                app_clone
                    .get_webview_window("main")
                    .ok_or("Monteblanc window is unavailable")?
                    .hwnd()
                    .map_err(|e| format!("Could not get clipboard owner: {e}"))?
                    .0,
            );
            let expected = match publish(owner, initial, &text, &is_current)? {
                Ok(generation) => generation,
                Err(outcome) => return Ok(outcome),
            };
            let current = owned_sequence(owner) == Some(expected);
            let front = foreground();
            let modifiers_released = modifiers_up();
            let integrity_allows = target.is_some_and(|target| {
                crate::utils::windows_target_allows_input(target.process)
            });
            let decision = plan(
                is_current(),
                target,
                front,
                modifiers_released && integrity_allows,
                current,
                &text,
            );
            if decision == Delivery::CopyOnly {
                // Categorical diagnostics only: never log clipboard data or
                // window titles, handles, or process identities.
                log::debug!(
                    "Windows paste skipped: original_target_known={}, foreground_known={}, target_matches={}, modifiers_released={}, integrity_allows={}, clipboard_current={}",
                    target.is_some(),
                    front.is_some(),
                    target.is_some() && target == front,
                    modifiers_released,
                    integrity_allows,
                    current,
                );
            }
            match decision {
                Delivery::Cancel => Ok(Outcome::Cancelled),
                Delivery::CopyOnly if !current => Ok(Outcome::Superseded),
                Delivery::CopyOnly => Ok(Outcome::Copied),
                Delivery::Paste => {
                    let events = chord(method);
                    if !is_current() {
                        return Ok(Outcome::Cancelled);
                    }
                    if owned_sequence(owner) != Some(expected) {
                        log::debug!("Windows paste skipped: clipboard changed before sending");
                        return Ok(Outcome::Superseded);
                    }
                    if foreground() != target || !modifiers_up() {
                        log::debug!("Windows paste skipped: focus or modifiers changed before sending");
                        return Ok(Outcome::Copied);
                    }
                    // SAFETY: Windows consumes this valid keyboard event batch
                    // synchronously and enforces desktop and integrity boundaries.
                    // No auto-submit or retry, and acceptance isn't a paste receipt.
                    let sent = unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
                    if sent as usize != events.len() {
                        log::warn!("Windows did not accept the full paste key sequence");
                        return Ok(Outcome::Copied);
                    }
                    Ok(Outcome::Requested)
                }
            }
        })();
        let _ = tx.send(outcome);
    })
    .map_err(|_| "Could not dispatch Windows paste".to_string())?;
    rx.recv()
        .map_err(|_| "Windows paste dispatch was closed".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Exercises the real clipboard transaction, not just its pure policy.
    /// Do not run this on a desktop where the clipboard belongs to a user.
    #[test]
    #[ignore = "writes synthetic clipboard data; run only on disposable GitHub-hosted Windows"]
    fn committed_clipboard_sequence_tracks_the_finalized_unicode_write() {
        use std::ffi::OsStr;
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WINDOW_STYLE,
        };

        assert_eq!(
            std::env::var_os("GITHUB_ACTIONS").as_deref(),
            Some(OsStr::new("true"))
        );
        assert_eq!(
            std::env::var_os("RUNNER_ENVIRONMENT").as_deref(),
            Some(OsStr::new("github-hosted"))
        );

        struct FixtureWindow(HWND);
        impl FixtureWindow {
            fn new() -> Self {
                // SAFETY: a private, initially invisible built-in static window.
                Self(
                    unsafe {
                        CreateWindowExW(
                            WINDOW_EX_STYLE(0),
                            w!("STATIC"),
                            w!("Monteblanc clipboard CI fixture"),
                            WINDOW_STYLE(0),
                            0,
                            0,
                            0,
                            0,
                            None,
                            None,
                            None,
                            None,
                        )
                    }
                    .expect("create clipboard fixture window"),
                )
            }
        }
        impl Drop for FixtureWindow {
            fn drop(&mut self) {
                // SAFETY: created on this test thread and not shared.
                let _ = unsafe { DestroyWindow(self.0) };
            }
        }

        let first = FixtureWindow::new();
        let second = FixtureWindow::new();
        // Initialize the clipboard counter even on a new hosted desktop.
        unsafe {
            OpenClipboard(Some(first.0)).expect("open fixture clipboard");
            let board = OpenBoard(true);
            EmptyClipboard().expect("clear fixture clipboard");
            board.close().expect("close fixture clipboard");
        }
        let original = sequence();
        let Some(generation) = publish(first.0, original, "ação 🏔️", &|| true)
            .expect("write Unicode fixture")
            .ok()
        else {
            panic!("our stable Unicode copy was rejected");
        };
        assert_eq!(Some(generation), owned_sequence(first.0));
        assert_eq!(generation, sequence());
        assert!(matches!(
            publish(second.0, original, "stale write", &|| true).expect("check stale fixture"),
            Err(Outcome::Superseded)
        ));
        assert_eq!(Some(generation), owned_sequence(first.0));

        let replacement = publish(second.0, generation, "new fixture", &|| true)
            .expect("write new fixture")
            .ok();
        assert!(replacement.is_some());
        assert_eq!(replacement, owned_sequence(second.0));
        assert_eq!(None, owned_sequence(first.0));
    }

    #[test]
    fn same_process_other_window_or_control_is_not_the_original_target() {
        let origin = Target {
            window: 1,
            focus: 2,
            process: 3,
            thread: 4,
        };
        for other in [
            Target {
                window: 5,
                ..origin
            },
            Target { focus: 6, ..origin },
            Target {
                thread: 7,
                ..origin
            },
        ] {
            assert_eq!(
                plan(true, Some(origin), Some(other), true, true, "ação"),
                Delivery::CopyOnly
            );
        }
    }

    #[test]
    fn native_chords_have_no_enter_and_release_each_modifier() {
        for (method, keys) in [
            (PasteMethod::CtrlV, vec![VK_CONTROL, VK_V, VK_V, VK_CONTROL]),
            (
                PasteMethod::CtrlShiftV,
                vec![VK_CONTROL, VK_SHIFT, VK_V, VK_V, VK_SHIFT, VK_CONTROL],
            ),
        ] {
            let events = chord(method);
            assert_eq!(events.len(), keys.len());
            for (i, (event, key)) in events.iter().zip(&keys).enumerate() {
                assert_eq!(event.r#type.0, INPUT_KEYBOARD.0);
                // SAFETY: each event is initialized with the keyboard member.
                let keyboard = unsafe { event.Anonymous.ki };
                assert_eq!(keyboard.wVk.0, key.0);
                assert_eq!(
                    keyboard.dwFlags.0,
                    if i < keys.len() / 2 {
                        0
                    } else {
                        KEYEVENTF_KEYUP.0
                    }
                );
            }
        }
    }
}
