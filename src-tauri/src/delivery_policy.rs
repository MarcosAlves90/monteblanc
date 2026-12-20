//! Pure policy for a completed dictation. Never publish stale work or
//! manufacture a keyboard event when the destination cannot be established.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Delivery {
    Cancel,
    CopyOnly,
    Paste,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) enum Outcome {
    Requested,
    Copied,
    Superseded,
    Cancelled,
}

pub(crate) fn plan<T: Eq>(
    active: bool,
    origin: Option<T>,
    front: Option<T>,
    may_post: bool,
    clipboard_current: bool,
    text: &str,
) -> Delivery {
    if !active || text.trim().is_empty() {
        return Delivery::Cancel;
    }
    if !clipboard_current
        || !may_post
        || origin.is_none()
        || origin != front
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r'))
    {
        return Delivery::CopyOnly;
    }
    Delivery::Paste
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_multiline_is_one_paste() {
        assert_eq!(
            plan(
                true,
                Some(4),
                Some(4),
                true,
                true,
                "ação 🌨️\nsegunda linha\tOK"
            ),
            Delivery::Paste
        );
    }

    #[test]
    fn cancelled_stale_or_empty_never_publish() {
        for text in ["", " ", "\r\n\t"] {
            assert_eq!(
                plan(true, Some(4), Some(4), true, true, text),
                Delivery::Cancel
            );
        }
        assert_eq!(
            plan(false, Some(4), Some(4), true, true, "text"),
            Delivery::Cancel
        );
    }

    #[test]
    fn changed_app_or_unknown_target_never_inject() {
        for (from, to) in [
            (Some(1), Some(2)),
            (None, None),
            (Some(4), None),
            (None, Some(4)),
        ] {
            assert_eq!(
                plan(true, from, to, true, true, "texto"),
                Delivery::CopyOnly
            );
        }
    }

    #[test]
    fn permission_denial_is_not_bypassed() {
        assert_eq!(
            plan(true, Some(4), Some(4), false, true, "texto"),
            Delivery::CopyOnly
        );
    }

    #[test]
    fn a_new_user_copy_prevents_paste() {
        assert_eq!(
            plan(true, Some(4), Some(4), true, false, "texto"),
            Delivery::CopyOnly
        );
    }

    #[test]
    fn control_sequences_are_not_injected() {
        for c in ['\0', '\u{1b}', '\u{7f}', '\u{009b}'] {
            assert_eq!(
                plan(true, Some(4), Some(4), true, true, &format!("a{c}b")),
                Delivery::CopyOnly
            );
        }
    }
}
