//! Targeted paste delivery. This uses normal macOS event-posting authorization;
//! insufficient authorization leaves the completed text available for manual paste.
use crate::delivery_policy::{plan, Delivery};
use crate::settings::PasteMethod;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString, NSWorkspace};
use objc2_foundation::{NSDictionary, NSString};
use std::ffi::c_void;
use std::sync::mpsc;
use tauri::AppHandle;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPostToPid(pid: i32, event: *mut c_void);
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(value: *const c_void);
}

pub(crate) fn frontmost_pid() -> Option<i32> {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map(|app| app.processIdentifier())
        .filter(|&pid| pid > 0)
}

/// macOS 27.3 supports grants for individual destination apps. Its scoped
/// trust query is more precise than the legacy, process-wide PostEvent check.
fn may_post_to(pid: i32) -> bool {
    // Optional public SDK constant, looked up at runtime for older macOS builds.
    let key_symbol = unsafe {
        libc::dlsym(
            libc::RTLD_DEFAULT,
            c"kAXTrustedCheckOptionTargetBundleIdentifier".as_ptr(),
        )
    };
    if key_symbol.is_null() {
        return unsafe { CGPreflightPostEventAccess() };
    }
    let Some(front) = NSWorkspace::sharedWorkspace().frontmostApplication() else {
        return false;
    };
    if front.processIdentifier() != pid {
        return false;
    }
    let Some(bundle) = front.bundleIdentifier() else {
        return false;
    };
    // SAFETY: The public symbol is a process-lifetime CFStringRef constant;
    // NSString and NSDictionary are toll-free bridged to their CF counterparts.
    let Some(key) = (unsafe { (*key_symbol.cast::<*const NSString>()).as_ref() }) else {
        return false;
    };
    let options = NSDictionary::from_slices(&[key], &[&*bundle]);
    // No prompt, no broad grant, and no AX requests to the destination.
    unsafe {
        AXIsProcessTrustedWithOptions((&*options as *const NSDictionary<NSString, NSString>).cast())
            != 0
    }
}

fn on_main<T: Send + 'static>(
    app: &AppHandle,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let (tx, rx) = mpsc::sync_channel(1);
    app.run_on_main_thread(move || {
        let _ = tx.send(work());
    })
    .map_err(|_| "Could not dispatch paste to the main thread".to_string())?;
    rx.recv()
        .map_err(|_| "Paste dispatch was closed".to_string())?
}

struct OwnedEvent(*mut c_void);

impl OwnedEvent {
    fn new(key: u16, flags: u64, down: bool) -> Result<Self, String> {
        // SAFETY: We own the retained event, and set flags only on a non-null event.
        let event = unsafe { CGEventCreateKeyboardEvent(std::ptr::null(), key, down) };
        if event.is_null() {
            return Err("Could not create macOS paste event".into());
        }
        let event = Self(event);
        unsafe { CGEventSetFlags(event.0, flags) };
        Ok(event)
    }
}

impl Drop for OwnedEvent {
    fn drop(&mut self) {
        // SAFETY: CGEventCreateKeyboardEvent returns a retained CF object.
        unsafe { CFRelease(self.0) };
    }
}

pub(crate) enum Outcome {
    Requested,
    Copied,
    Superseded,
    Cancelled,
}

pub(crate) fn deliver(
    app: &AppHandle,
    text: String,
    target: Option<i32>,
    method: PasteMethod,
    delay_ms: u64,
    is_current: impl Fn() -> bool + Send + 'static,
) -> Result<Outcome, String> {
    if !is_current() || text.trim().is_empty() {
        return Ok(Outcome::Cancelled);
    }
    let initial_generation = on_main(app, || Ok(NSPasteboard::generalPasteboard().changeCount()))?;

    // Wait *before* publishing. This leaves both cancelled dictations and any
    // copy made while the shortcut settles out of the clipboard transaction.
    std::thread::sleep(std::time::Duration::from_millis(delay_ms));

    on_main(app, move || {
        if !is_current() {
            return Ok(Outcome::Cancelled);
        }
        let board = NSPasteboard::generalPasteboard();
        if board.changeCount() != initial_generation {
            return Ok(Outcome::Superseded);
        }
        // Capture the generation assigned to this write, not an unrelated
        // writer's generation observed after the text has been set.
        let expected_generation = board.clearContents();
        if !board.setString_forType(&NSString::from_str(&text), unsafe {
            NSPasteboardTypeString
        }) {
            return Err("Could not copy the completed dictation".into());
        }
        let clipboard_current = board.changeCount() == expected_generation;
        let front = frontmost_pid();
        let may_post = target.is_some_and(|pid| Some(pid) == front && may_post_to(pid));
        if !may_post {
            let reason = match (target, front) {
                (None, _) => "no original destination",
                (Some(origin), Some(active)) if origin == active => "destination not authorized",
                _ => "destination changed",
            };
            log::info!("Automatic paste skipped: {reason}");
        }
        match plan(
            is_current(),
            target,
            front,
            may_post,
            clipboard_current,
            &text,
        ) {
            Delivery::Cancel => Ok(Outcome::Cancelled),
            Delivery::CopyOnly if !clipboard_current => Ok(Outcome::Superseded),
            Delivery::CopyOnly => Ok(Outcome::Copied),
            Delivery::Paste => {
                // The key event itself carries its modifiers. No global modifier
                // down/up sequence, no simulated Return, and no blind retry.
                const COMMAND: u64 = 1 << 20;
                const SHIFT: u64 = 1 << 17;
                let flags = COMMAND
                    | if method == PasteMethod::CtrlShiftV {
                        SHIFT
                    } else {
                        0
                    };
                let key = crate::input::macos_command_v_keycode();
                let down = OwnedEvent::new(key, flags, true)?;
                let up = OwnedEvent::new(key, flags, false)?;
                let Some(pid) = target else {
                    return Ok(Outcome::Copied);
                };
                if !is_current() {
                    return Ok(Outcome::Cancelled);
                }
                if board.changeCount() != expected_generation {
                    return Ok(Outcome::Superseded);
                }
                if frontmost_pid() != Some(pid) {
                    return Ok(Outcome::Copied);
                }
                // SAFETY: Both events remain owned for the calls and the destination
                // is the still-active original process. macOS enforces permissions.
                unsafe {
                    CGEventPostToPid(pid, down.0);
                    CGEventPostToPid(pid, up.0);
                }
                Ok(Outcome::Requested)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGEventGetFlags(event: *const c_void) -> u64;
        fn CGEventGetType(event: *const c_void) -> u32;
        fn CGEventGetIntegerValueField(event: *const c_void, field: u32) -> i64;
    }

    #[test]
    fn native_pasteboard_generation_is_the_one_assigned_by_clear() {
        let board = NSPasteboard::pasteboardWithUniqueName();
        let generation = board.clearContents();
        assert!(
            board.setString_forType(&NSString::from_str("ação 🏔️\nsegunda linha"), unsafe {
                NSPasteboardTypeString
            })
        );
        assert_eq!(board.changeCount(), generation);
        assert_ne!(board.clearContents(), generation);
    }

    #[test]
    fn paste_chord_carries_modifiers_without_posting_any_event() {
        const COMMAND: u64 = 1 << 20;
        const SHIFT: u64 = 1 << 17;
        const V: u16 = 9;
        const KEYCODE_FIELD: u32 = 9;
        for flags in [COMMAND, COMMAND | SHIFT] {
            for (down, event_type) in [(true, 10), (false, 11)] {
                let event = OwnedEvent::new(V, flags, down).expect("native keyboard event");
                // SAFETY: These read fields from our valid event without posting it.
                unsafe {
                    assert_eq!(CGEventGetFlags(event.0), flags);
                    assert_eq!(CGEventGetType(event.0), event_type);
                    assert_eq!(
                        CGEventGetIntegerValueField(event.0, KEYCODE_FIELD),
                        i64::from(V)
                    );
                }
            }
        }
    }
}
