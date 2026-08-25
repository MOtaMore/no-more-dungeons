//! Runtime translation system.
//!
//! Strings are looked up by their English text (gettext-style): `t("Attack")`
//! returns the English text itself when the active language is English, or
//! the translated string when a dictionary entry exists for the active
//! language. Missing keys silently fall back to the English text, so partial
//! translation coverage never breaks the UI.
//!
//! Dictionaries are embedded at compile time (`include_str!`) as small JSON
//! files under `src/i18n/<lang>/*.json`, one per source module, and merged
//! into a single lookup table per language the first time it's needed.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Language {
    En,
    Es,
    Pt,
}

impl Language {
    pub const ALL: &[Language] = &[Language::En, Language::Es, Language::Pt];

    pub fn label(self) -> &'static str {
        match self {
            Language::En => "English",
            Language::Es => "Español",
            Language::Pt => "Português",
        }
    }

    fn code(self) -> u8 {
        match self {
            Language::En => 0,
            Language::Es => 1,
            Language::Pt => 2,
        }
    }

    fn from_code(v: u8) -> Self {
        match v {
            1 => Language::Es,
            2 => Language::Pt,
            _ => Language::En,
        }
    }

    pub fn next(self) -> Self {
        Self::from_code((self.code() + 1) % Self::ALL.len() as u8)
    }

    pub fn prev(self) -> Self {
        Self::from_code((self.code() + Self::ALL.len() as u8 - 1) % Self::ALL.len() as u8)
    }
}

impl Default for Language {
    fn default() -> Self {
        Language::En
    }
}

static CURRENT_LANG: AtomicU8 = AtomicU8::new(0);

pub fn set_language(lang: Language) {
    CURRENT_LANG.store(lang.code(), Ordering::Relaxed);
}

pub fn current_language() -> Language {
    Language::from_code(CURRENT_LANG.load(Ordering::Relaxed))
}

// ── Dictionaries ──
//
// Every JSON fragment below is a flat `{"English source text": "translation"}`
// map for one source module, merged into one HashMap per language the first
// time that language is needed. Keys must match the English string passed to
// `t`/`tf` exactly.

fn build_dict(sources: &[&str]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for src in sources {
        if let Ok(serde_json::Value::Object(obj)) = serde_json::from_str::<serde_json::Value>(src)
        {
            for (k, v) in obj {
                if let serde_json::Value::String(s) = v {
                    map.insert(k, s);
                }
            }
        }
    }
    map
}

fn load_lang_dict(lang: Language) -> HashMap<String, String> {
    let sources: &[&str] = match lang {
        Language::En => return HashMap::new(),
        Language::Es => &[
            include_str!("../i18n/es/menu.json"),
            include_str!("../i18n/es/draw.json"),
            include_str!("../i18n/es/combat_action.json"),
            include_str!("../i18n/es/state_save.json"),
            include_str!("../i18n/es/items.json"),
            include_str!("../i18n/es/chargen.json"),
            include_str!("../i18n/es/map.json"),
            include_str!("../i18n/es/misc.json"),
            include_str!("../i18n/es/app.json"),
        ],
        Language::Pt => &[
            include_str!("../i18n/pt/menu.json"),
            include_str!("../i18n/pt/draw.json"),
            include_str!("../i18n/pt/combat_action.json"),
            include_str!("../i18n/pt/state_save.json"),
            include_str!("../i18n/pt/items.json"),
            include_str!("../i18n/pt/chargen.json"),
            include_str!("../i18n/pt/map.json"),
            include_str!("../i18n/pt/misc.json"),
            include_str!("../i18n/pt/app.json"),
        ],
    };
    build_dict(sources)
}

fn dict_for(lang: Language) -> &'static HashMap<String, String> {
    static ES: OnceLock<HashMap<String, String>> = OnceLock::new();
    static PT: OnceLock<HashMap<String, String>> = OnceLock::new();
    match lang {
        Language::En => unreachable!("t() short-circuits for English"),
        Language::Es => ES.get_or_init(|| load_lang_dict(Language::Es)),
        Language::Pt => PT.get_or_init(|| load_lang_dict(Language::Pt)),
    }
}

/// Translate `key` (the English source text) into the active language.
/// Falls back to `key` itself when the language is English or the key has
/// no translation yet.
pub fn t(key: &str) -> String {
    let lang = current_language();
    if lang == Language::En {
        return key.to_string();
    }
    match dict_for(lang).get(key) {
        Some(s) => s.clone(),
        None => key.to_string(),
    }
}

/// Translate a template string containing `{name}` placeholders and
/// substitute each with the matching value from `args`.
pub fn tf(key: &str, args: &[(&str, &str)]) -> String {
    let mut s = t(key);
    for (name, value) in args {
        let pat = format!("{{{}}}", name);
        s = s.replace(&pat, value);
    }
    s
}

/// Translate a compound display name assembled from two dictionary-known
/// parts at item-creation time (e.g. `"{Material} {WeaponBaseName}"`, such
/// as "Copper War Hammer"). A plain `t()` lookup only matches whole strings,
/// so an assembled name with no matching whole-string key falls through to
/// English untranslated even though both halves are individually known.
/// This tries an exact whole-string match first, then every word-boundary
/// split point, translating and rejoining the two halves when both are
/// found in the dictionary.
pub fn t_compound(s: &str) -> String {
    let lang = current_language();
    if lang == Language::En {
        return s.to_string();
    }
    let dict = dict_for(lang);
    if let Some(v) = dict.get(s) {
        return v.clone();
    }
    for (i, ch) in s.char_indices() {
        if ch != ' ' {
            continue;
        }
        let prefix = &s[..i];
        let suffix = &s[i + ch.len_utf8()..];
        if let (Some(p), Some(sf)) = (dict.get(prefix), dict.get(suffix)) {
            return format!("{} {}", p, sf);
        }
    }
    s.to_string()
}

/// Clamp `s` to at most `max_chars` characters, appending `...` when
/// truncated (the bitmap font has no single-glyph ellipsis). Translated
/// strings are often longer than their English source (Spanish/Portuguese
/// run 15-30% longer on average), so any UI slot with a fixed character
/// budget should pass its rendered text through this before printing to
/// avoid spilling into neighboring elements.
pub fn fit(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    if max_chars <= 3 {
        return s.chars().take(max_chars).collect();
    }
    let take = max_chars - 3;
    let mut truncated: String = s.chars().take(take).collect();
    truncated.push_str("...");
    truncated
}
