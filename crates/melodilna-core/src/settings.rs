//! Shared settings (`melodilna.toml`) and per-machine settings (`mistni.toml`).
//!
//! Both files are read leniently: unknown keys are ignored and missing keys
//! fall back to defaults, so hand-edited files keep working.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Shared settings stored in `melodilna.toml` and versioned with git.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    pub rytmus: Rhythm,
    pub doprovod: Accompaniment,
    pub dilna: Workshop,
    pub hlas: VoiceSettings,
    pub rozhrani: Interface,
}

/// The interface (`[rozhrani]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Interface {
    /// Language of the interface: `cs` or `en` (names like `english` work
    /// too). Not set: `MELO_LANG` or the system decides.
    pub jazyk: Option<String>,
}

impl Interface {
    /// The configured language, if it is set and known.
    pub fn language(&self) -> Option<crate::lang::Lang> {
        self.jazyk.as_deref().and_then(crate::lang::Lang::parse)
    }
}

/// The measured comfortable voice range (`[hlas]`), as MIDI note numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VoiceSettings {
    pub nejnizsi: Option<u8>,
    pub nejvyssi: Option<u8>,
}

/// How often the author wants to finish a sketch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rhythm {
    /// How many sketches per period.
    pub pocet: u32,
    /// Period: `tyden` (week) or `mesic` (month).
    pub obdobi: Period,
}

impl Default for Rhythm {
    fn default() -> Self {
        Rhythm {
            pocet: 1,
            obdobi: Period::Tyden,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Tyden,
    Mesic,
}

impl Rhythm {
    /// Rhythm in words, e.g. "jedna týdně", "dvě za měsíc".
    pub fn describe(&self) -> String {
        if crate::lang::is_en() {
            let count = match self.pocet {
                1 => "one".to_string(),
                2 => "two".to_string(),
                3 => "three".to_string(),
                4 => "four".to_string(),
                n => n.to_string(),
            };
            return match self.obdobi {
                Period::Tyden => format!("{count} a week"),
                Period::Mesic => format!("{count} a month"),
            };
        }
        let count = match self.pocet {
            1 => "jedna".to_string(),
            2 => "dvě".to_string(),
            3 => "tři".to_string(),
            4 => "čtyři".to_string(),
            n => n.to_string(),
        };
        match self.obdobi {
            Period::Tyden => format!("{count} týdně"),
            Period::Mesic => format!("{count} za měsíc"),
        }
    }
}

/// Accompaniment defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Accompaniment {
    /// `kytara` or `piano`.
    pub nastroj: String,
    /// `auto` (SoundFont when a file is in `zvuky/`), `vestaveny` or `soundfont`.
    pub zvuk: String,
    /// Metronome on by default.
    pub metronom: bool,
}

impl Default for Accompaniment {
    fn default() -> Self {
        Accompaniment {
            nastroj: "kytara".to_string(),
            zvuk: "auto".to_string(),
            metronom: true,
        }
    }
}

/// Writing games defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Workshop {
    /// Length of a game in minutes.
    pub minuty: u32,
}

impl Default for Workshop {
    fn default() -> Self {
        Workshop { minuty: 10 }
    }
}

/// Per-machine settings stored in `mistni.toml` (ignored by git).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LocalSettings {
    pub zvuk: LocalAudio,
    pub pedal: LocalPedal,
}

/// One effect of the voice pedal as stored in `mistni.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PedalSlot {
    pub zapnuto: bool,
    /// The variant, e.g. `sal` for the reverb.
    pub druh: Option<String>,
    /// How much, 0 to 10.
    pub mnozstvi: Option<u8>,
}

/// The voice pedal of this machine (`[pedal]` in `mistni.toml`). The room
/// and the speakers decide how much effect sounds good, so it is per machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LocalPedal {
    /// Level of the pedal, 0 to 10.
    pub hlasitost: u8,
    /// Also play the plain voice (otherwise it comes from the sound card).
    pub suchy: bool,
    pub vysilacka: PedalSlot,
    pub zkresleni: PedalSlot,
    pub kruh: PedalSlot,
    pub tremolo: PedalSlot,
    pub leslie: PedalSlot,
    pub zdvojeni: PedalSlot,
    pub echo: PedalSlot,
    pub dozvuk: PedalSlot,
}

impl Default for LocalPedal {
    fn default() -> Self {
        LocalPedal {
            hlasitost: 7,
            suchy: false,
            vysilacka: PedalSlot::default(),
            zkresleni: PedalSlot::default(),
            kruh: PedalSlot::default(),
            tremolo: PedalSlot::default(),
            leslie: PedalSlot::default(),
            zdvojeni: PedalSlot::default(),
            echo: PedalSlot::default(),
            dozvuk: PedalSlot {
                zapnuto: true,
                druh: Some("sal".into()),
                mnozstvi: Some(4),
            },
        }
    }
}

impl LocalPedal {
    /// The effects in the order of the chain (as in `audio::effects::Effect::ALL`).
    pub fn slots(&self) -> [&PedalSlot; 8] {
        [
            &self.vysilacka,
            &self.zkresleni,
            &self.kruh,
            &self.tremolo,
            &self.leslie,
            &self.zdvojeni,
            &self.echo,
            &self.dozvuk,
        ]
    }
}

/// Audio device choice for this machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct LocalAudio {
    /// Output device id, e.g. `pipewire`, `pulse`, `default` or `alsa:hw:0,0`.
    pub vystup: Option<String>,
    /// Input device id.
    pub vstup: Option<String>,
    /// Input channel with the microphone, counted from 1. Sound cards with
    /// two inputs deliver them as two channels (AudioBox GO: 1 = Mic/Line,
    /// 2 = Inst), so mixing them would halve the voice and add the other
    /// input's hiss. Not set means the first channel.
    pub vstup_kanal: Option<u16>,
    /// Block size of the sound streams in frames. Smaller blocks mean less
    /// delay for the voice pedal and more work for the computer; not set,
    /// the device decides.
    pub blok: Option<u32>,
    /// Round-trip latency in milliseconds (measured from phase 2 on).
    pub zpozdeni_ms: Option<f32>,
}

impl LocalAudio {
    /// The microphone channel as an index from 0 (the first one when not set).
    pub fn input_channel(&self) -> usize {
        usize::from(self.vstup_kanal.unwrap_or(1).max(1)) - 1
    }
}

/// Error while reading a settings file.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("{}", crate::trf!(
        "soubor {} nejde přečíst: {}",
        "file {} can't be read: {}",
        .path,
        .source
    ))]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("{}", crate::trf!(
        "v souboru {} je chyba: {}",
        "file {} has an error: {}",
        .path,
        .message
    ))]
    Parse { path: String, message: String },
}

/// Reads a TOML settings file. A missing file gives the defaults.
pub fn load_toml<T>(path: &Path) -> Result<T, SettingsError>
where
    T: for<'de> Deserialize<'de> + Default,
{
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(T::default()),
        Err(source) => {
            return Err(SettingsError::Io {
                path: path.display().to_string(),
                source,
            });
        }
    };
    toml::from_str(&text).map_err(|e| SettingsError::Parse {
        path: path.display().to_string(),
        message: e.message().to_string(),
    })
}

/// Default content of a fresh `melodilna.toml` in the language of the
/// interface, with that language set.
pub fn settings_template() -> String {
    let lang = crate::lang::current();
    let template = crate::tr!(SETTINGS_TEMPLATE, SETTINGS_TEMPLATE_EN);
    template.replace(
        &format!("# jazyk = \"{}\"", lang.code()),
        &format!("jazyk = \"{}\"", lang.code()),
    )
}

/// Default content of a fresh `mistni.toml` in the language of the interface.
pub fn local_template() -> &'static str {
    crate::tr!(LOCAL_TEMPLATE, LOCAL_TEMPLATE_EN)
}

/// Default content of a fresh `melodilna.toml`, with comments.
pub const SETTINGS_TEMPLATE: &str = r#"# Melodílna: společné nastavení. Soubor patří do gitu.

[rytmus]
# Kolik skic chceš dokončit a za jak dlouho (obdobi = "tyden" nebo "mesic").
pocet = 1
obdobi = "tyden"

[doprovod]
# Nástroj doprovodu: "kytara" nebo "piano".
nastroj = "kytara"
# Zvuk: "auto" použije SoundFont ze složky zvuky/, když tam je, jinak vestavěný zvuk.
# Dál jde "vestaveny" nebo "soundfont".
zvuk = "auto"
metronom = true

[dilna]
# Délka psací hry v minutách.
minuty = 10

[rozhrani]
# Jazyk rozhraní: "cs" (čeština) nebo "en" (English). Bez nastavení podle systému.
# jazyk = "cs"
"#;

/// English `melodilna.toml`. The keys stay Czech in both languages, so the
/// same folder works in either.
pub const SETTINGS_TEMPLATE_EN: &str = r#"# Melodílna: shared settings. This file belongs in git.
# The keys are Czech in both languages; the comments say what they mean.

[rytmus]
# Rhythm: how many sketches (pocet) you want to finish per period
# (obdobi = "tyden" for a week or "mesic" for a month).
pocet = 1
obdobi = "tyden"

[doprovod]
# Accompaniment instrument (nastroj): "kytara" (guitar) or "piano".
nastroj = "kytara"
# Sound (zvuk): "auto" uses a SoundFont from the zvuky/ folder when there is one,
# otherwise the built-in sound. Also "vestaveny" (built-in) or "soundfont".
zvuk = "auto"
metronom = true

[dilna]
# Length of a writing game in minutes.
minuty = 10

[rozhrani]
# Interface language (jazyk): "cs" (čeština) or "en" (English). Not set: from the system.
# jazyk = "en"
"#;

/// Writes the `[hlas]` section of `melodilna.toml`, keeping everything else
/// in the file (comments included) as it was.
pub fn save_voice_range(path: &Path, lowest: u8, highest: u8) -> std::io::Result<()> {
    let comment = crate::tr!(
        "# Pohodlný rozsah hlasu jako čísla tónů (MIDI), změřený příkazem melo rozsah.",
        "# Comfortable voice range as note numbers (MIDI), measured with melo range."
    );
    replace_section(
        path,
        "hlas",
        &format!("{comment}\nnejnizsi = {lowest}\nnejvyssi = {highest}\n"),
    )
}

/// Writes the `[pedal]` section of `mistni.toml`, keeping everything else
/// in the file as it was.
pub fn save_pedal(path: &Path, pedal: &LocalPedal) -> std::io::Result<()> {
    let mut body = String::new();
    body.push_str(crate::tr!(
        "# Efekty na zpěv: melo pedal, na straně B klávesa 4, šlapka f.\n\
         # U každého efektu: zapnuto, druh a množství od 0 do 10.\n",
        "# Voice effects: melo pedal, key 4 on side B, f stomps.\n\
         # Every effect: zapnuto (on), druh (variant) and mnozstvi (amount, 0 to 10).\n"
    ));
    body.push_str(&format!("hlasitost = {}\n", pedal.hlasitost));
    body.push_str(&format!("suchy = {}\n", pedal.suchy));
    let names = [
        "vysilacka",
        "zkresleni",
        "kruh",
        "tremolo",
        "leslie",
        "zdvojeni",
        "echo",
        "dozvuk",
    ];
    for (name, slot) in names.iter().zip(pedal.slots()) {
        let mut fields = vec![format!("zapnuto = {}", slot.zapnuto)];
        if let Some(druh) = &slot.druh {
            fields.push(format!("druh = \"{druh}\""));
        }
        if let Some(mnozstvi) = slot.mnozstvi {
            fields.push(format!("mnozstvi = {mnozstvi}"));
        }
        body.push_str(&format!("{name} = {{ {} }}\n", fields.join(", ")));
    }
    replace_section(path, "pedal", &body)
}

/// Writes the `[rozhrani]` section with the interface language, keeping
/// everything else in the file as it was. The comment is in the new language.
pub fn save_language(path: &Path, lang: crate::lang::Lang) -> std::io::Result<()> {
    let comment = match lang {
        crate::lang::Lang::Cs => "# Jazyk rozhraní: \"cs\" (čeština) nebo \"en\" (English).",
        crate::lang::Lang::En => "# Interface language: \"cs\" (čeština) or \"en\" (English).",
    };
    replace_section(
        path,
        "rozhrani",
        &format!("{comment}\njazyk = \"{}\"\n", lang.code()),
    )
}

/// Replaces (or adds at the end) the section `[name]` of a TOML file with
/// `body`, keeping the other sections and their comments.
fn replace_section(path: &Path, name: &str, body: &str) -> std::io::Result<()> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let header = format!("[{name}]");
    let mut kept: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            inside = trimmed == header;
        }
        if !inside {
            kept.push(line);
        }
    }
    while kept.last().is_some_and(|l| l.trim().is_empty()) {
        kept.pop();
    }
    let mut out = kept.join("\n");
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(&header);
    out.push('\n');
    out.push_str(body);
    crate::library::write_atomic(path, &out)
}

/// Default content of a fresh `mistni.toml`, with comments.
pub const LOCAL_TEMPLATE: &str = r#"# Melodílna: nastavení tohoto počítače. Soubor do gitu nepatří.

[zvuk]
# Zvukové zařízení. Seznam ukáže příkaz: melo zvuk
# Bez nastavení se na Linuxu zkouší pipewire, pulse a default.
# vystup = "pipewire"
# vstup = "pipewire"
# Kanál vstupu s mikrofonem, počítá se od 1. Zvukovka se dvěma vstupy jich posílá
# víc (AudioBox GO: 1 = Mic/Line, 2 = Inst). Který kanál má signál, ukáže melo zvuk.
# vstup_kanal = 1
# Velikost bloku zvuku ve vzorcích. Menší blok = menší zpoždění pedálu, ale víc
# práce pro počítač; když to praská, zvětši ho. Bez nastavení rozhoduje zařízení.
# blok = 128
"#;

/// English `mistni.toml` (the keys stay Czech).
pub const LOCAL_TEMPLATE_EN: &str = r#"# Melodílna: settings of this computer. This file stays out of git.

[zvuk]
# Sound devices: vystup = output, vstup = input. The list: melo sound
# Not set: on Linux pipewire, pulse and default are tried.
# vystup = "pipewire"
# vstup = "pipewire"
# Input channel with the microphone (vstup_kanal), counted from 1. A sound card with
# two inputs sends more channels (AudioBox GO: 1 = Mic/Line, 2 = Inst).
# melo sound shows which channel has a signal.
# vstup_kanal = 1
# Block size of the sound in frames (blok). Smaller blocks mean less delay for the
# pedal but more work for the computer; if it crackles, make it bigger.
# Not set: the device decides.
# blok = 128
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_parse_to_defaults() {
        for template in [SETTINGS_TEMPLATE, SETTINGS_TEMPLATE_EN] {
            let shared: Settings = toml::from_str(template).unwrap();
            assert_eq!(shared, Settings::default());
        }
        for template in [LOCAL_TEMPLATE, LOCAL_TEMPLATE_EN] {
            let local: LocalSettings = toml::from_str(template).unwrap();
            assert_eq!(local, LocalSettings::default());
        }
    }

    #[test]
    fn pedal_is_saved_without_losing_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mistni.toml");
        std::fs::write(
            &path,
            LOCAL_TEMPLATE.replace("# vstup_kanal = 1", "vstup_kanal = 2"),
        )
        .unwrap();
        let mut pedal = LocalPedal::default();
        pedal.echo.zapnuto = true;
        pedal.echo.druh = Some("v-rytmu".into());
        pedal.hlasitost = 5;
        save_pedal(&path, &pedal).unwrap();
        save_pedal(&path, &pedal).unwrap();
        let read: LocalSettings = load_toml(&path).unwrap();
        assert_eq!(read.pedal, pedal);
        assert_eq!(read.zvuk.vstup_kanal, Some(2));
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("[pedal]").count(), 1, "{text}");
    }

    #[test]
    fn new_folder_keeps_the_language_it_was_made_in() {
        use crate::lang::{Lang, set_for_thread};
        set_for_thread(Some(Lang::En));
        let english: Settings = toml::from_str(&settings_template()).unwrap();
        set_for_thread(Some(Lang::Cs));
        let czech: Settings = toml::from_str(&settings_template()).unwrap();
        set_for_thread(None);
        assert_eq!(english.rozhrani.language(), Some(Lang::En));
        assert_eq!(czech.rozhrani.language(), Some(Lang::Cs));
    }

    #[test]
    fn language_is_saved_without_losing_the_rest() {
        use crate::lang::Lang;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("melodilna.toml");
        std::fs::write(&path, SETTINGS_TEMPLATE).unwrap();
        save_language(&path, Lang::En).unwrap();
        save_language(&path, Lang::Cs).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("[rozhrani]").count(), 1);
        let settings: Settings = load_toml(&path).unwrap();
        assert_eq!(settings.rozhrani.language(), Some(Lang::Cs));
        assert_eq!(settings.dilna.minuty, 10);
        let lenient: Settings = toml::from_str("[rozhrani]\njazyk = \"English\"").unwrap();
        assert_eq!(lenient.rozhrani.language(), Some(Lang::En));
    }

    #[test]
    fn partial_and_unknown_keys_are_tolerated() {
        let s: Settings =
            toml::from_str("[rytmus]\npocet = 2\nneznamy = 5\n[jine]\nx = 1").unwrap();
        assert_eq!(s.rytmus.pocet, 2);
        assert_eq!(s.rytmus.obdobi, Period::Tyden);
        assert_eq!(s.dilna.minuty, 10);
    }

    #[test]
    fn input_channel_counts_from_one() {
        assert_eq!(LocalAudio::default().input_channel(), 0);
        let local: LocalSettings = toml::from_str("[zvuk]\nvstup_kanal = 2\n").unwrap();
        assert_eq!(local.zvuk.input_channel(), 1);
        // Zero is a slip of the finger, not a channel: it means the first one.
        let local: LocalSettings = toml::from_str("[zvuk]\nvstup_kanal = 0\n").unwrap();
        assert_eq!(local.zvuk.input_channel(), 0);
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let s: LocalSettings = load_toml(&dir.path().join("mistni.toml")).unwrap();
        assert_eq!(s, LocalSettings::default());
    }

    #[test]
    fn broken_file_reports_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("melodilna.toml");
        std::fs::write(&path, "[rytmus\n").unwrap();
        let err = load_toml::<Settings>(&path).unwrap_err().to_string();
        assert!(err.contains("melodilna.toml"), "{err}");
    }

    #[test]
    fn voice_range_is_written_without_losing_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("melodilna.toml");
        std::fs::write(&path, SETTINGS_TEMPLATE).unwrap();
        save_voice_range(&path, 45, 64).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(SETTINGS_TEMPLATE.trim_end()));
        let settings: Settings = load_toml(&path).unwrap();
        assert_eq!(settings.hlas.nejnizsi, Some(45));
        assert_eq!(settings.hlas.nejvyssi, Some(64));
        assert_eq!(settings.dilna.minuty, 10);
        // Measuring again replaces the section instead of adding one.
        save_voice_range(&path, 48, 67).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("[hlas]").count(), 1);
        let settings: Settings = load_toml(&path).unwrap();
        assert_eq!(settings.hlas.nejvyssi, Some(67));
        // A section after [hlas] stays.
        std::fs::write(&path, "[hlas]\nnejnizsi = 1\n\n[dilna]\nminuty = 5\n").unwrap();
        save_voice_range(&path, 50, 60).unwrap();
        let settings: Settings = load_toml(&path).unwrap();
        assert_eq!(settings.dilna.minuty, 5);
        assert_eq!(settings.hlas.nejnizsi, Some(50));
    }

    #[test]
    fn rhythm_in_words() {
        assert_eq!(Rhythm::default().describe(), "jedna týdně");
        let r = Rhythm {
            pocet: 2,
            obdobi: Period::Mesic,
        };
        assert_eq!(r.describe(), "dvě za měsíc");
    }
}
