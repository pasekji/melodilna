//! Chord progressions chosen by mood ("postupy"), stored in `postupy.toml`.

use crate::music::chord::{Chord, parse_chord_list};
use crate::music::key::Key;
use crate::text::fold_diacritics;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// One progression: a mood word, one sentence and the chords.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progression {
    /// Mood word, e.g. "melancholická" (or "melancholic" in a folder made
    /// in English). Shown through [`Progression::mood`].
    pub nalada: String,
    /// One sentence describing how it feels.
    #[serde(default)]
    pub popis: String,
    /// Chord names, e.g. `["Am", "F", "C", "G"]`.
    pub akordy: Vec<String>,
}

impl Progression {
    pub fn new(mood: &str, description: &str, chords: &str) -> Self {
        Progression {
            nalada: mood.to_string(),
            popis: description.to_string(),
            akordy: chords.split_whitespace().map(String::from).collect(),
        }
    }

    /// The mood for the interface: built-in moods in the language of the
    /// interface, your own words as you wrote them.
    pub fn mood(&self) -> &str {
        mood_word(&self.nalada)
    }

    /// The sentence for the interface, translated like [`Progression::mood`].
    pub fn description(&self) -> &str {
        BUILTIN
            .iter()
            .find(|(_, _, cs, en, _)| self.popis == *cs || self.popis == *en)
            .map_or(&self.popis, |(_, _, cs, en, _)| crate::tr!(*cs, *en))
    }

    /// The chords; invalid names are skipped.
    pub fn chords(&self) -> Vec<Chord> {
        self.akordy.iter().filter_map(|n| Chord::parse(n)).collect()
    }

    /// The key, guessed from the first chord.
    pub fn key(&self) -> Option<Key> {
        Key::guess_from(&self.chords())
    }

    /// The same progression moved so it fits `key`: the home chord lands on
    /// the key's home note, or on its relative major/minor when the moods
    /// differ (a bright progression in a minor song starts three steps up).
    pub fn in_key(&self, key: Key) -> Progression {
        let Some(own) = self.key() else {
            return self.clone();
        };
        let target = match (own.minor, key.minor) {
            (false, true) => key.tonic.transpose(3),
            (true, false) => key.tonic.transpose(-3),
            _ => key.tonic,
        };
        let shift = own.tonic.interval_to(target) as i32;
        let shift = if shift > 6 { shift - 12 } else { shift };
        let moved_key = Key {
            tonic: target,
            minor: own.minor,
        };
        let akordy = self
            .chords()
            .iter()
            .map(|c| {
                c.transposed(
                    shift,
                    crate::music::transpose::spelling_after(c, 0, Some(moved_key)),
                )
                .to_string()
            })
            .collect();
        Progression {
            nalada: self.nalada.clone(),
            popis: self.popis.clone(),
            akordy,
        }
    }

    /// Chords as one line, e.g. "Am F C G".
    pub fn chord_line(&self) -> String {
        self.akordy.join(" ")
    }
}

/// The built-in moods: Czech word, English word, Czech sentence, English
/// sentence, chords.
const BUILTIN: [(&str, &str, &str, &str, &str); 10] = [
    (
        "melancholická",
        "melancholic",
        "Tesklivá, ale na konci kruhu prosvítá naděje.",
        "Wistful, but hope shines through at the end of the circle.",
        "Am F C G",
    ),
    (
        "otevřená",
        "open",
        "Široká a jasná, jako výhled z kopce.",
        "Wide and bright, like the view from a hill.",
        "C G Am F",
    ),
    (
        "temná",
        "dark",
        "Schází dolů po schodech a na konci zůstane napětí.",
        "Walks down the stairs and leaves tension at the end.",
        "Am G F E",
    ),
    (
        "něžná",
        "tender",
        "Měkká a blízká, hodí se na tichý zpěv.",
        "Soft and close, made for quiet singing.",
        "G Em C D",
    ),
    (
        "zasněná",
        "dreamy",
        "Pomalu se houpe sem a tam, jako v rozmazané vzpomínce.",
        "Sways slowly back and forth, like a blurred memory.",
        "C Am F G",
    ),
    (
        "vzdorovitá",
        "defiant",
        "Tlačí dopředu a nedá se zastavit.",
        "Pushes forward and won't be stopped.",
        "Em C G D",
    ),
    (
        "klidná",
        "calm",
        "Usazená a jistá, jako cesta domů.",
        "Settled and sure, like the way home.",
        "D G D A",
    ),
    (
        "tesklivá",
        "longing",
        "Ohlíží se zpátky, ale jde dál.",
        "Looks back, but keeps walking.",
        "Em Am D G",
    ),
    (
        "napjatá",
        "tense",
        "Drží dech a vrací se tam, kde začala.",
        "Holds its breath and comes back to where it started.",
        "Am Dm E Am",
    ),
    (
        "rozjetá",
        "driving",
        "Lehká a rychlá, jako jízda s otevřeným oknem.",
        "Light and quick, like a ride with the window down.",
        "A D E D",
    ),
];

/// The progressions every new data folder starts with, in the language of
/// the interface.
pub fn builtin() -> Vec<Progression> {
    BUILTIN
        .iter()
        .map(|(mood_cs, mood_en, text_cs, text_en, chords)| {
            Progression::new(
                crate::tr!(*mood_cs, *mood_en),
                crate::tr!(*text_cs, *text_en),
                chords,
            )
        })
        .collect()
}

/// A mood word for the interface: a built-in mood in the language of the
/// interface (a song from a Czech folder shows "melancholic" in English),
/// any other word as it was written.
pub fn mood_word(mood: &str) -> &str {
    let wanted = fold_diacritics(mood.trim()).to_lowercase();
    BUILTIN
        .iter()
        .find(|(cs, en, ..)| fold_diacritics(cs) == wanted || *en == wanted)
        .map_or(mood, |(cs, en, ..)| crate::tr!(*cs, *en))
}

/// The built-in mood in the other language, so `melancholic` finds
/// `melancholická` in a Czech file and the other way round.
fn mood_in_other_language(mood: &str) -> Option<&'static str> {
    let wanted = fold_diacritics(mood.trim()).to_lowercase();
    BUILTIN.iter().find_map(|(cs, en, ..)| {
        if fold_diacritics(cs) == wanted {
            Some(*en)
        } else if *en == wanted {
            Some(*cs)
        } else {
            None
        }
    })
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct ProgressionFile {
    #[serde(default, rename = "postup")]
    postupy: Vec<Progression>,
}

/// Comment at the top of `postupy.toml`.
const FILE_HEADER_CS: &str = "# Postupy akordů podle nálady.
# Vlastní postup přidáš tak, že zkopíruješ jeden blok [[postup]] a změníš ho.
# Akordy se píšou anglicky (B, ne H), oddělené čárkou v uvozovkách.
";

const FILE_HEADER_EN: &str = "# Chord progressions by mood.
# Add your own by copying one [[postup]] block and changing it
# (nalada = mood, popis = one sentence, akordy = chords).
# Chords use English names (B, not H), in quotes, separated by commas.
";

/// Text of a `postupy.toml` file with the given progressions.
pub fn file_text(progressions: &[Progression]) -> String {
    let mut text = String::from(crate::tr!(FILE_HEADER_CS, FILE_HEADER_EN));
    for p in progressions {
        text.push('\n');
        text.push_str(&block_text(p));
    }
    text
}

fn block_text(p: &Progression) -> String {
    let chords: Vec<String> = p.akordy.iter().map(|c| format!("{c:?}")).collect();
    format!(
        "[[postup]]\nnalada = {:?}\npopis = {:?}\nakordy = [{}]\n",
        p.nalada,
        p.popis,
        chords.join(", ")
    )
}

/// Progressions loaded from a file, with notes about skipped entries.
#[derive(Debug, Clone, PartialEq)]
pub struct Loaded {
    pub progressions: Vec<Progression>,
    pub warnings: Vec<String>,
}

/// Loads `postupy.toml`. A missing file gives the built-in list; a broken
/// file gives the built-in list and a warning; progressions with unknown
/// chord names are skipped with a warning.
pub fn load(path: &Path) -> Loaded {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => {
            return Loaded {
                progressions: builtin(),
                warnings: Vec::new(),
            };
        }
    };
    match toml::from_str::<ProgressionFile>(&text) {
        Ok(file) => {
            let mut warnings = Vec::new();
            let mut progressions = Vec::new();
            for p in file.postupy {
                match parse_chord_list(&p.akordy.join(" ")) {
                    Ok(chords) if !chords.is_empty() => progressions.push(p),
                    Ok(_) => warnings.push(crate::trf!(
                        "postup „{}“ nemá žádné akordy",
                        "progression “{}” has no chords",
                        p.nalada
                    )),
                    Err(word) => warnings.push(crate::trf!(
                        "postup „{}“ přeskakuju, „{word}“ není akord",
                        "skipping progression “{}”, “{word}” is not a chord",
                        p.nalada
                    )),
                }
            }
            if progressions.is_empty() {
                warnings.push(
                    crate::tr!(
                        "v postupy.toml není žádný použitelný postup, beru vestavěné",
                        "postupy.toml has no usable progression, using the built-in ones"
                    )
                    .into(),
                );
                progressions = builtin();
            }
            Loaded {
                progressions,
                warnings,
            }
        }
        Err(e) => Loaded {
            progressions: builtin(),
            warnings: vec![crate::trf!(
                "postupy.toml nejde přečíst ({}), beru vestavěné",
                "postupy.toml can't be read ({}), using the built-in ones",
                e.message()
            )],
        },
    }
}

/// Appends a progression to `postupy.toml` without touching the rest of the file.
pub fn append(path: &Path, progression: &Progression) -> std::io::Result<()> {
    let mut text = std::fs::read_to_string(path).unwrap_or_else(|_| file_text(&builtin()));
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push('\n');
    text.push_str(&block_text(progression));
    std::fs::write(path, text)
}

/// Finds a progression by mood, ignoring case and diacritics. A built-in
/// mood is found in either language.
pub fn find_by_mood<'a>(list: &'a [Progression], mood: &str) -> Option<&'a Progression> {
    let same = |wanted: &str| {
        let wanted = fold_diacritics(wanted.trim()).to_lowercase();
        list.iter()
            .find(|p| fold_diacritics(&p.nalada).to_lowercase() == wanted)
    };
    same(mood).or_else(|| mood_in_other_language(mood).and_then(same))
}

/// Finds a progression with exactly these chords.
pub fn find_by_chords<'a>(list: &'a [Progression], chords: &[String]) -> Option<&'a Progression> {
    list.iter().find(|p| p.akordy == chords)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_in_english_and_mood_in_either_language() {
        crate::lang::set_for_thread(Some(crate::lang::Lang::En));
        let english = builtin();
        crate::lang::set_for_thread(None);
        assert_eq!(english[0].nalada, "melancholic");
        assert_eq!(english[0].akordy, builtin()[0].akordy);
        let czech = builtin();
        assert_eq!(czech[0].nalada, "melancholická");
        // An English mood finds the Czech progression and back.
        assert_eq!(
            find_by_mood(&czech, "Melancholic").unwrap().nalada,
            "melancholická"
        );
        crate::lang::set_for_thread(Some(crate::lang::Lang::En));
        assert_eq!(czech[0].mood(), "melancholic");
        assert!(czech[0].description().starts_with("Wistful"));
        assert_eq!(mood_word("my own"), "my own");
        crate::lang::set_for_thread(None);
        assert_eq!(
            find_by_mood(&english, "melancholicka").unwrap().nalada,
            "melancholic"
        );
        assert!(find_by_mood(&czech, "purple").is_none());
    }

    #[test]
    fn builtin_progressions_are_valid_and_easy_enough() {
        let list = builtin();
        assert!(list.len() >= 10);
        for p in &list {
            assert_eq!(p.chords().len(), p.akordy.len(), "{}", p.nalada);
            assert!(p.key().is_some());
            assert!(!p.popis.is_empty());
        }
        assert_eq!(list[0].chord_line(), "Am F C G");
        assert_eq!(list[0].key().unwrap().display_name(), "A moll");
    }

    #[test]
    fn file_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("postupy.toml");
        std::fs::write(&path, file_text(&builtin())).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.progressions, builtin());
        assert!(loaded.warnings.is_empty());

        let mine = Progression::new("moje", "Zkouška.", "Em G");
        append(&path, &mine).unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.progressions.last(), Some(&mine));
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("# Postupy")
        );
    }

    #[test]
    fn broken_entries_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("postupy.toml");
        std::fs::write(
            &path,
            "[[postup]]\nnalada = \"divná\"\nakordy = [\"Am\", \"blbost\"]\n\n[[postup]]\nnalada = \"dobrá\"\nakordy = [\"C\", \"G\"]\n",
        )
        .unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.progressions.len(), 1);
        assert_eq!(loaded.progressions[0].nalada, "dobrá");
        assert_eq!(loaded.warnings.len(), 1);

        std::fs::write(&path, "tohle není toml [").unwrap();
        let loaded = load(&path);
        assert_eq!(loaded.progressions, builtin());
        assert_eq!(loaded.warnings.len(), 1);
    }

    #[test]
    fn progressions_follow_the_song_key() {
        let list = builtin();
        let dark = &list[2]; // Am G F E
        let b_minor = Key::parse("Bm").unwrap();
        assert_eq!(dark.in_key(b_minor).chord_line(), "Bm A G F#");
        let open = &list[1]; // C G Am F
        let a_minor = Key::parse("Am").unwrap();
        assert_eq!(open.in_key(a_minor).chord_line(), "C G Am F");
        assert_eq!(open.in_key(b_minor).chord_line(), "D A Bm G");
        let f_major = Key::parse("F").unwrap();
        assert_eq!(dark.in_key(f_major).chord_line(), "Dm C Bb A");
    }

    #[test]
    fn find_ignoring_diacritics() {
        let list = builtin();
        assert_eq!(find_by_mood(&list, "nezna").unwrap().nalada, "něžná");
        assert!(find_by_mood(&list, "veselá").is_none());
    }
}
