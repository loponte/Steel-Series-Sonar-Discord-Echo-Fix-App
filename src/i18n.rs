//! Translations. The strings live in `locales/*.json` and are embedded at build time.

use crate::config::Lang;
use std::collections::HashMap;
use std::sync::OnceLock;

type Table = HashMap<String, String>;

struct Tables {
    en: Table,
    pt: Table,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| Tables {
        en: serde_json::from_str(include_str!("../locales/en.json")).expect("locales/en.json"),
        pt: serde_json::from_str(include_str!("../locales/pt-BR.json")).expect("locales/pt-BR.json"),
    })
}

/// Translated string for `key`; falls back to English, then to the key itself.
pub fn t(lang: Lang, key: &str) -> String {
    let t = tables();
    let table = match lang {
        Lang::PtBr => &t.pt,
        Lang::En => &t.en,
    };
    table.get(key).or_else(|| t.en.get(key)).cloned().unwrap_or_else(|| key.to_string())
}

/// Like [`t`], replacing `{name}` placeholders.
pub fn tf(lang: Lang, key: &str, params: &[(String, String)]) -> String {
    let mut s = t(lang, key);
    for (k, v) in params {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// Language to suggest before the user chooses: Portuguese if Windows UI is Portuguese.
pub fn system_default() -> Lang {
    use windows::Win32::Globalization::GetUserDefaultUILanguage;
    let id = unsafe { GetUserDefaultUILanguage() };
    if id & 0x3ff == 0x16 {
        Lang::PtBr
    } else {
        Lang::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(s: &str) -> Vec<String> {
        let mut out: Vec<String> =
            s.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_string())).collect();
        out.sort();
        out
    }

    #[test]
    fn both_languages_define_the_same_keys() {
        let t = tables();
        let mut en: Vec<_> = t.en.keys().collect();
        let mut pt: Vec<_> = t.pt.keys().collect();
        en.sort();
        pt.sort();
        assert_eq!(en, pt, "locales/en.json and locales/pt-BR.json must have identical keys");
    }

    #[test]
    fn translations_keep_the_same_placeholders() {
        let t = tables();
        for (key, en) in &t.en {
            assert_eq!(placeholders(en), placeholders(&t.pt[key]), "placeholders differ for `{key}`");
        }
    }

    #[test]
    fn placeholders_are_replaced() {
        let s = tf(Lang::PtBr, "p_n", &[("n".into(), "3".into())]);
        assert!(s.starts_with("3 sessões"), "{s}");
    }

    #[test]
    fn unknown_keys_fall_back_to_the_key() {
        assert_eq!(t(Lang::En, "no_such_key"), "no_such_key");
    }
}
