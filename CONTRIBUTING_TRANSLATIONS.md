# Translating Monteblanc

Translations live in `src/i18n/locales/<language-tag>/translation.json`. English (`en`) is the fallback and source for new message keys. Keep locale values aligned with the app's actual behavior and leave the project name **Monteblanc** unchanged.

## Add or edit a locale

1. Find the matching locale folder. For a new locale, copy the English catalog to a folder named for the appropriate language tag and add metadata in [src/i18n/languages.ts](src/i18n/languages.ts). The application discovers catalogs automatically.
2. Translate values, not keys. Preserve interpolation keys such as `{{name}}`, embedded component tags such as `<relaunch>`, and literal shortcuts or command options where the UI expects them.
3. Supply plural forms for the target language. Preserve the structure of plural keys and check display direction for right-to-left languages.
4. Run `bun run check:translations` and `bun run lint`. Test the changed screens in the [development app](BUILD.md#development-and-local-bundle), including longer labels, narrow windows, and any altered accessibility messages.

Prefer short, idiomatic instructions. Preserve explicit project or dependency names in credit notices and avoid promises about performance or permissions not made in the source string.
