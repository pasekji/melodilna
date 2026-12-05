//! Subcommands. Every feature exists as a subcommand first.

pub mod akordy;
pub mod help;
pub mod hra;
pub mod jazyk;
pub mod napady;
pub mod pedal;
pub mod pisne;
pub mod postupy;
pub mod rozsah;
pub mod smycka;
pub mod tempo;
pub mod zvuk;

use melodilna_core::folder;
use melodilna_core::lang::{self, Lang};
use melodilna_core::progressions::{self, Progression};
use melodilna_core::settings::{LocalSettings, Settings, load_toml};
use std::path::PathBuf;

/// Settings and the data folder, loaded leniently: a missing folder or a
/// broken settings file falls back to defaults with a warning.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// The data folder, when it exists.
    pub root: Option<PathBuf>,
    pub settings: Settings,
    #[cfg_attr(not(feature = "device"), allow(dead_code))]
    pub local: LocalSettings,
}

/// The language to start in: `MELO_LANG`, then `[rozhrani] jazyk` from
/// `melodilna.toml`, then the system. Reads the settings quietly, before
/// anything is printed; [`Context::load`] reports problems later.
pub fn startup_language() -> Lang {
    let setting = folder::find_root_from_env()
        .map(|(root, _)| root.join(folder::SETTINGS_FILE))
        .and_then(|path| load_toml::<Settings>(&path).ok())
        .and_then(|settings| settings.rozhrani.language());
    lang::choose(setting)
}

impl Context {
    /// Loads the context of the current environment. Warnings go to stderr.
    pub fn load() -> Context {
        let root = folder::find_root_from_env()
            .map(|(root, _)| root)
            .filter(|root| root.join(folder::SETTINGS_FILE).is_file());
        let Some(root) = root else {
            return Context::default();
        };
        let settings = load_toml(&root.join(folder::SETTINGS_FILE)).unwrap_or_else(|e| {
            eprintln!(
                "{}",
                trf!(
                    "Pozor: {e}. Beru výchozí nastavení.",
                    "Note: {e}. Using the default settings."
                )
            );
            Settings::default()
        });
        let local = load_toml(&root.join(folder::LOCAL_FILE)).unwrap_or_else(|e| {
            eprintln!(
                "{}",
                trf!(
                    "Pozor: {e}. Beru výchozí nastavení tohoto počítače.",
                    "Note: {e}. Using the default settings of this computer."
                )
            );
            LocalSettings::default()
        });
        Context {
            root: Some(root),
            settings,
            local,
        }
    }

    /// Progressions from `postupy.toml`, or the built-in ones.
    pub fn progressions(&self) -> Vec<Progression> {
        match &self.root {
            Some(root) => {
                let loaded = progressions::load(&root.join("postupy.toml"));
                for warning in &loaded.warnings {
                    eprintln!("{}", trf!("Pozor: {warning}", "Note: {warning}"));
                }
                loaded.progressions
            }
            None => progressions::builtin(),
        }
    }

    /// The SoundFont to use, following the `zvuk` setting.
    pub fn soundfont(&self) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        melodilna_core::audio::soundfont::choose_soundfont(
            &root.join("zvuky"),
            &self.settings.doprovod.zvuk,
        )
    }
}
