# Monteblanc on Ubuntu GNOME Wayland

This is a compatibility checklist for the inherited Linux backend, not a claim that this Monteblanc build has been tested on Ubuntu. The macOS shortcut and clipboard changes don't change the Wayland backend.

- Check that the desktop session is Wayland (`echo "$XDG_SESSION_TYPE"`) and that the required Wayland clipboard tooling is available. `wl-clipboard` supplies `wl-copy` on Ubuntu.
- If global shortcuts do not register, check whether the session exposes a desktop shortcut mechanism. Monteblanc can also be started with `monteblanc --toggle-transcription` from a shortcut you set up in the desktop's own settings. The same user session must own both the app and the shortcut.
- If the overlay takes focus, set **Overlay** to **None** and retest in a scratch field. Confirm that transcription succeeds in History before treating it as a clipboard failure.
- If simulated input isn't supported in your configuration, use clipboard-only output and paste manually. Don't relax `/dev/uinput` permissions or grant broad input privileges simply to make this work.

Use an ordinary, unprivileged test field and a neutral phrase. Keep application switching, layout, and clipboard-manager effects separate in your observations.
