//! The language of the interface: Czech or English.
//!
//! The language is chosen once at start (from `MELO_LANG`, the settings or
//! the system locale) and read everywhere through [`current`]. Texts are
//! written side by side with the [`tr!`](crate::tr) and [`trf!`](crate::trf)
//! macros, so a missing translation is a compile error, not a blank screen.
//!
//! Data stays the same in both languages: file names, settings keys,
//! ChordPro directives and the words stored in files are Czech, and
//! everything typed by the user is read in both languages.

use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

/// A language of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Cs,
    En,
}

/// The language of the whole program (0 = Czech, 1 = English).
static GLOBAL: AtomicU8 = AtomicU8::new(0);

thread_local! {
    /// A language for one thread only (tests run in parallel threads).
    static THREAD: Cell<Option<Lang>> = const { Cell::new(None) };
}

/// The language texts are shown in right now.
pub fn current() -> Lang {
    THREAD
        .with(Cell::get)
        .unwrap_or_else(|| match GLOBAL.load(Ordering::Relaxed) {
            1 => Lang::En,
            _ => Lang::Cs,
        })
}

/// Is the interface in English?
pub fn is_en() -> bool {
    current() == Lang::En
}

/// Sets the language of the whole program. A thread with its own language
/// (see [`set_for_thread`]) changes only its own.
pub fn set(lang: Lang) {
    if THREAD.with(Cell::get).is_some() {
        THREAD.with(|t| t.set(Some(lang)));
        return;
    }
    GLOBAL.store(
        match lang {
            Lang::Cs => 0,
            Lang::En => 1,
        },
        Ordering::Relaxed,
    );
}

/// Sets the language of the current thread only; `None` follows the
/// program again. Meant for tests.
pub fn set_for_thread(lang: Option<Lang>) {
    THREAD.with(|t| t.set(lang));
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Cs, Lang::En];

    /// The short code used in settings: `cs` or `en`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Cs => "cs",
            Lang::En => "en",
        }
    }

    /// The name of the language in itself.
    pub fn name(self) -> &'static str {
        match self {
            Lang::Cs => "čeština",
            Lang::En => "English",
        }
    }

    /// The other language.
    pub fn other(self) -> Lang {
        match self {
            Lang::Cs => Lang::En,
            Lang::En => Lang::Cs,
        }
    }

    /// Reads a language from a code or a name (`cs`, `cz`, `czech`,
    /// `čeština`, `en`, `english`, `angličtina`).
    pub fn parse(text: &str) -> Option<Lang> {
        let folded = crate::text::fold_diacritics(text.trim()).to_lowercase();
        match folded.as_str() {
            "cs" | "cz" | "czech" | "cestina" | "cesky" => Some(Lang::Cs),
            "en" | "eng" | "english" | "anglictina" | "anglicky" => Some(Lang::En),
            _ => None,
        }
    }

    /// The language for a system locale such as `cs_CZ.UTF-8` or `en_US`:
    /// Czech for Czech locales, English for everything else.
    pub fn from_locale(locale: &str) -> Lang {
        if locale.to_lowercase().starts_with("cs") {
            Lang::Cs
        } else {
            Lang::En
        }
    }
}

/// The language to start with: `MELO_LANG` wins, then the setting from
/// `melodilna.toml`, then the system locale (`LC_ALL`, `LC_MESSAGES`,
/// `LANG`). Without any of them: English.
pub fn choose(setting: Option<Lang>) -> Lang {
    choose_from(|name| std::env::var(name).ok(), setting)
}

/// [`choose`] with the environment passed in (for tests).
pub fn choose_from(env: impl Fn(&str) -> Option<String>, setting: Option<Lang>) -> Lang {
    if let Some(lang) = env("MELO_LANG").as_deref().and_then(Lang::parse) {
        return lang;
    }
    if let Some(lang) = setting {
        return lang;
    }
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| env(name))
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX")
        .map_or(Lang::En, |locale| Lang::from_locale(&locale))
}

/// English plural: `one` for 1, `many` otherwise.
pub fn plural_en<'a>(count: usize, one: &'a str, many: &'a str) -> &'a str {
    if count == 1 { one } else { many }
}

/// A text in the current language: `tr!("Czech", "English")`. Both sides
/// are any expressions of the same type.
#[macro_export]
macro_rules! tr {
    ($cs:expr, $en:expr $(,)?) => {
        if $crate::lang::is_en() { $en } else { $cs }
    };
}

/// A formatted text in the current language:
/// `trf!("Hraje {what}", "Playing {what}")` or with arguments
/// `trf!("{} písní", "{} songs", n)`. Gives a `String`.
#[macro_export]
macro_rules! trf {
    ($cs:literal, $en:literal $(, $($args:tt)*)?) => {
        if $crate::lang::is_en() {
            format!($en $(, $($args)*)?)
        } else {
            format!($cs $(, $($args)*)?)
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_follow_the_thread_language() {
        let name = "Grey morning";
        set_for_thread(Some(Lang::En));
        assert_eq!(crate::tr!("píseň", "song"), "song");
        assert_eq!(
            crate::trf!("Hraje {name}", "Playing {name}"),
            "Playing Grey morning"
        );
        assert_eq!(crate::trf!("{} písní", "{} songs", 5), "5 songs");
        set_for_thread(Some(Lang::Cs));
        assert_eq!(
            crate::trf!("Hraje {name}", "Playing {name}"),
            "Hraje Grey morning"
        );
        set_for_thread(None);
    }

    #[test]
    fn language_from_names_and_locales() {
        assert_eq!(Lang::parse("EN"), Some(Lang::En));
        assert_eq!(Lang::parse("čeština"), Some(Lang::Cs));
        assert_eq!(Lang::parse("klingon"), None);
        assert_eq!(Lang::from_locale("cs_CZ.UTF-8"), Lang::Cs);
        assert_eq!(Lang::from_locale("en_GB.UTF-8"), Lang::En);
        assert_eq!(Lang::from_locale("de_DE"), Lang::En);
    }

    #[test]
    fn choice_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(k, _)| *k == name)
                    .map(|(_, v)| v.to_string())
            }
        };
        // MELO_LANG beats the setting, the setting beats the locale.
        assert_eq!(
            choose_from(
                env(&[("MELO_LANG", "en"), ("LANG", "cs_CZ")]),
                Some(Lang::Cs)
            ),
            Lang::En
        );
        assert_eq!(
            choose_from(env(&[("LANG", "en_US")]), Some(Lang::Cs)),
            Lang::Cs
        );
        assert_eq!(choose_from(env(&[("LANG", "cs_CZ.UTF-8")]), None), Lang::Cs);
        assert_eq!(
            choose_from(env(&[("LC_ALL", "en_US"), ("LANG", "cs_CZ")]), None),
            Lang::En
        );
        // C or nothing at all: English.
        assert_eq!(choose_from(env(&[("LANG", "C")]), None), Lang::En);
        assert_eq!(choose_from(env(&[]), None), Lang::En);
    }

    #[test]
    fn english_plural() {
        assert_eq!(plural_en(1, "step", "steps"), "step");
        assert_eq!(plural_en(3, "step", "steps"), "steps");
    }
}
