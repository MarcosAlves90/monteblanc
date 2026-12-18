//! Human- and agent-editable settings, separate from the private application store.
use crate::settings::{AppSettings, PasteMethod};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};
use tauri::AppHandle;

const VERSION: u32 = 1;
const MAX_BYTES: u64 = 1024 * 1024;
const NAME: &str = "config.json";
const FIELDS: &[&str] = &[
    "app_language",
    "theme",
    "show_tray_icon",
    "start_hidden",
    "selected_model",
    "selected_language",
    "spoken_languages",
    "selected_microphone",
    "selected_channel",
    "selected_output_device",
    "translate_to_english",
    "audio_feedback",
    "audio_feedback_volume",
    "sound_theme",
    "mute_while_recording",
    "overlay_style",
    "overlay_position",
    "shortcut_activation",
    "hold_threshold_ms",
    "keyboard_implementation",
    "append_trailing_space",
    "clipboard_handling",
    "paste_method",
    "paste_delay_ms",
    "paste_delay_after_ms",
    "custom_words",
    "filler_word_removal_enabled",
    "custom_filler_words",
    "vad_enabled",
    "vad_backend",
    "post_process_enabled",
    "post_process_prompts",
    "post_process_selected_prompt_id",
];

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    schema_version: u32,
    settings: Map<String, Value>,
}

fn read(path: &Path) -> Result<Option<Config>, &'static str> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Ok(meta) if meta.file_type().is_file() && meta.len() <= MAX_BYTES => {}
        _ => return Err("config.json is not a regular file of at most 1 MiB"),
    }
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut data))
        .map_err(|_| "could not read config.json")?;
    if data.len() as u64 > MAX_BYTES {
        return Err("config.json is too large");
    }
    let cfg: Config =
        serde_json::from_slice(&data).map_err(|_| "config.json is not valid versioned JSON")?;
    if cfg.schema_version != VERSION {
        return Err("unsupported config.json schema version");
    }
    Ok(Some(cfg))
}

fn snapshot(settings: &AppSettings) -> Config {
    let all = serde_json::to_value(settings).expect("app settings serialize");
    let mut exposed: Map<String, Value> = FIELDS
        .iter()
        .map(|&k| (k.to_string(), all[k].clone()))
        .collect();
    exposed.insert(
        "shortcuts".into(),
        Value::Object(
            settings
                .bindings
                .iter()
                .map(|(k, v)| (k.clone(), Value::String(v.current_binding.clone())))
                .collect(),
        ),
    );
    Config {
        schema_version: VERSION,
        settings: exposed,
    }
}

fn apply(cfg: Config, base: &AppSettings) -> Result<AppSettings, &'static str> {
    let mut merged = serde_json::to_value(base).map_err(|_| "could not read base settings")?;
    let map = merged
        .as_object_mut()
        .ok_or("base settings are not an object")?;
    let mut shortcuts = None;
    for (key, value) in cfg.settings {
        if key == "shortcuts" {
            shortcuts = Some(value);
        } else if FIELDS.contains(&key.as_str()) {
            map.insert(key, value);
        } else {
            return Err("config.json contains a protected or unknown setting");
        }
    }
    let mut result: AppSettings =
        serde_json::from_value(merged).map_err(|_| "config.json contains an invalid value")?;
    if result.paste_method == PasteMethod::ExternalScript
        && base.paste_method != PasteMethod::ExternalScript
    {
        return Err("external-script mode must be configured in the app");
    }
    if result.paste_delay_ms > 10_000
        || result.paste_delay_after_ms > 10_000
        || !(0.0..=1.0).contains(&result.audio_feedback_volume)
    {
        return Err("config.json contains an out-of-range delay or volume");
    }
    if let Some(id) = result.post_process_selected_prompt_id.as_ref() {
        if result
            .post_process_prompts
            .iter()
            .filter(|p| &p.id == id)
            .count()
            != 1
        {
            return Err("selected prompt ID does not refer to exactly one prompt");
        }
    }
    if let Some(shortcuts) = shortcuts {
        for (id, chord) in shortcuts.as_object().ok_or("shortcuts must be an object")? {
            let binding = result.bindings.get_mut(id).ok_or("unknown shortcut ID")?;
            let chord = chord.as_str().ok_or("shortcut must be text")?;
            binding.current_binding = chord.to_string();
        }
    }
    if !matches!(
        result.keyboard_implementation,
        crate::settings::KeyboardImplementation::None
    ) {
        let mut seen = std::collections::HashSet::new();
        for binding in result.bindings.values() {
            let chord = binding.current_binding.trim();
            if chord.is_empty() {
                continue;
            }
            if !seen.insert(chord.to_ascii_lowercase())
                || crate::shortcut::validate_shortcut_for_implementation(
                    chord,
                    result.keyboard_implementation,
                )
                .is_err()
            {
                return Err("invalid or duplicate shortcut in config.json");
            }
        }
    }
    Ok(result)
}

fn save(path: &Path, config: &Config) -> io::Result<()> {
    let bytes = serde_json::to_vec_pretty(config)?;
    if bytes.len() as u64 >= MAX_BYTES {
        return Err(io::Error::other("config.json is too large"));
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("missing config directory"))?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(&bytes)?;
    tmp.write_all(b"\n")?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// Import once before GUI startup. A bad file never replaces the working store.
pub(crate) fn initialize(app: &AppHandle, base: AppSettings) -> AppSettings {
    let Ok(path) = crate::portable::resolve_app_data(app, NAME) else {
        return base;
    };
    match read(&path).and_then(|file| file.map(|cfg| apply(cfg, &base)).transpose()) {
        Ok(Some(settings)) => {
            if snapshot(&settings) != snapshot(&base) {
                if !crate::settings::persist_imported_settings(app, &settings) {
                    return base;
                }
            }
            if save(&path, &snapshot(&settings)).is_err() {
                log::warn!("Could not export config.json");
            }
            settings
        }
        Ok(None) => {
            if save(&path, &snapshot(&base)).is_err() {
                log::warn!("Could not create config.json");
            }
            base
        }
        Err(reason) => {
            log::warn!("Ignoring config.json: {reason}; existing settings were kept");
            base
        }
    }
}

/// Mirror GUI saves only if the file is still in sync, so an externally
/// edited file is not deliberately overwritten while the app is open.
pub(crate) fn mirror(app: &AppHandle, before: &AppSettings, after: &AppSettings) {
    let Ok(path) = crate::portable::resolve_app_data(app, NAME) else {
        return;
    };
    let old = snapshot(before);
    let new = snapshot(after);
    if old == new {
        return;
    }
    if matches!(read(&path), Ok(Some(file)) if file == old) && save(&path, &new).is_err() {
        log::warn!("Could not update config.json");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn snapshot_has_no_keys_endpoints_scripts_or_auto_submit() {
        let snap = snapshot(&AppSettings::default());
        for key in [
            "post_process_api_keys",
            "post_process_providers",
            "external_script_path",
            "auto_submit",
        ] {
            assert!(!snap.settings.contains_key(key));
        }
        assert!(snap.settings.contains_key("shortcuts"));
    }

    #[test]
    fn apply_changes_language_and_keeps_private_settings() {
        let base = AppSettings::default();
        let file: Config =
            serde_json::from_value(json!({"schema_version":1,"settings":{"app_language":"pt-BR"}}))
                .unwrap();
        let new = apply(file, &base).unwrap();
        assert_eq!(new.app_language, "pt-BR");
        let private =
            |s: &AppSettings| serde_json::to_value(s).unwrap()["post_process_api_keys"].clone();
        assert_eq!(private(&base), private(&new));
    }

    #[test]
    fn reject_protected_fields_invalid_types_and_duplicate_chords() {
        for settings in [
            json!({"post_process_api_keys":{}}),
            json!({"paste_method":"external_script"}),
            json!({"theme":7}),
            json!({"shortcuts":{"transcribe":"option+shift+f8","transcribe_with_post_process":"option+shift+f8"},
                   "keyboard_implementation":"tauri"}),
            json!({"post_process_selected_prompt_id":"missing"}),
            json!({"paste_delay_ms":10001}),
        ] {
            let cfg =
                serde_json::from_value(json!({"schema_version":1,"settings":settings})).unwrap();
            assert!(apply(cfg, &AppSettings::default()).is_err());
        }
    }

    #[test]
    fn round_trip_versioned_file_and_reject_invalid_input_without_replacing_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(NAME);
        let cfg = snapshot(&AppSettings::default());
        save(&path, &cfg).unwrap();
        assert_eq!(read(&path).unwrap(), Some(cfg));
        fs::write(&path, b"broken").unwrap();
        assert!(read(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"broken");
    }

    #[cfg(unix)]
    #[test]
    fn symlink_is_not_an_editable_config() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        fs::write(&target, b"untouched").unwrap();
        let path = dir.path().join(NAME);
        std::os::unix::fs::symlink(&target, &path).unwrap();
        assert!(read(&path).is_err());
    }
}
