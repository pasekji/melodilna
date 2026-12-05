//! Explanations of every technical word the interface uses: one sentence
//! and a sound demo each. Teaching theory is out of scope; only words the
//! tool itself shows are here.

use crate::audio::effects::{Effect, demo_voice, effect_demo};
use crate::audio::engine::{Event, EventKind, Pattern};
use crate::audio::sequencer::{PlaySettings, build_loop, chord_preview, note_sequence};
use crate::audio::synth::Instrument;
use crate::music::chord::{Chord, parse_chord_list};

/// What a demo plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Demo {
    /// One chord, strummed.
    Chord(&'static str),
    /// Two chords one after the other.
    TwoChords(&'static str, &'static str),
    /// A progression played once with the metronome.
    Progression(&'static str, u32),
    /// Single notes (MIDI numbers) one after another.
    Notes(&'static [u8]),
    /// The metronome alone: tempo and beats per bar, two bars.
    Metronome(u32, u32),
    /// A sung phrase through one effect of the pedal.
    Effect(Effect),
    /// The same phrase without effects.
    Voice,
}

/// What a demo plays: a pattern for the engine, or prepared samples.
pub enum DemoSound {
    Pattern(Pattern),
    Samples(Vec<f32>),
}

/// One glossary entry, in Czech and English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Term {
    word: [&'static str; 2],
    sentence: [&'static str; 2],
    pub demo: Demo,
}

impl Term {
    /// The word in the language of the interface.
    pub fn word(&self) -> &'static str {
        crate::tr!(self.word[0], self.word[1])
    }

    /// The sentence in the language of the interface.
    pub fn sentence(&self) -> &'static str {
        crate::tr!(self.sentence[0], self.sentence[1])
    }
}

/// All entries, in the order shown in the help.
pub const TERMS: &[Term] = &[
    Term {
        word: ["akord", "chord"],
        sentence: [
            "Několik tónů zahraných najednou; na kytaře je to jeden hmat přes struny.",
            "Several notes played at once; on guitar it is one shape across the strings.",
        ],
        demo: Demo::Chord("C"),
    },
    Term {
        word: ["hmat", "shape"],
        sentence: [
            "Jak prsty stojí na strunách, aby zazněl akord.",
            "How your fingers sit on the strings so a chord sounds.",
        ],
        demo: Demo::Chord("Em"),
    },
    Term {
        word: ["tabulatura", "tab"],
        sentence: [
            "Zápis hmatu: šest linek jsou struny (nahoře tenká e), číslo je pražec, x se nehraje.",
            "A shape written down: the six lines are strings (thin e on top), a number is the fret, x is not played.",
        ],
        demo: Demo::Chord("G"),
    },
    Term {
        word: ["pražec", "fret"],
        sentence: [
            "Kovová příčka na krku kytary; číslo v tabulatuře říká, u kterého pražce strunu zmáčkneš.",
            "A metal bar across the guitar neck; the number in a tab says at which fret you press the string.",
        ],
        demo: Demo::Notes(&[40, 41, 42, 43]),
    },
    Term {
        word: ["barré", "barre"],
        sentence: [
            "Hmat, při kterém jeden prst drží několik strun najednou; je těžší než ostatní.",
            "A shape where one finger holds several strings at once; harder than the others.",
        ],
        demo: Demo::Chord("F"),
    },
    Term {
        word: ["postup", "progression"],
        sentence: [
            "Řada akordů, která se v písni opakuje pořád dokola.",
            "A row of chords that repeats over and over in a song.",
        ],
        demo: Demo::Progression("Am F C G", 92),
    },
    Term {
        word: ["nálada", "mood"],
        sentence: [
            "Jak postup působí; podle ní vybíráš postup místo jmen akordů.",
            "How a progression feels; you choose progressions by mood instead of chord names.",
        ],
        demo: Demo::Progression("Am G F E", 80),
    },
    Term {
        word: ["smyčka", "loop"],
        sentence: [
            "Postup, který hraje dokola, dokud ho nezastavíš; zpíváš nebo píšeš nad ním.",
            "A progression that plays round and round until you stop it; you sing or write over it.",
        ],
        demo: Demo::Progression("C G Am F", 100),
    },
    Term {
        word: ["tónina", "key"],
        sentence: [
            "Domácí tón písně, ke kterému se melodie i akordy vracejí; měníš ji posunem výš a níž.",
            "The home note of a song that the melody and chords come back to; you change it by moving up and down.",
        ],
        demo: Demo::Notes(&[57, 59, 60, 62, 64, 65, 67, 69]),
    },
    Term {
        word: ["moll", "minor"],
        sentence: [
            "Tónina nebo akord s tmavším, smutnějším zvukem.",
            "A key or chord with a darker, sadder sound.",
        ],
        demo: Demo::TwoChords("Am", "Em"),
    },
    Term {
        word: ["dur", "major"],
        sentence: [
            "Tónina nebo akord s jasným, světlejším zvukem.",
            "A key or chord with a bright, lighter sound.",
        ],
        demo: Demo::TwoChords("A", "E"),
    },
    Term {
        word: ["posun", "shift"],
        sentence: [
            "Přesune celou píseň o krok výš nebo níž; krok je nejmenší rozdíl dvou tónů, jeden pražec.",
            "Moves the whole song a step up or down; a step is the smallest distance between two notes, one fret.",
        ],
        demo: Demo::Notes(&[57, 58, 59]),
    },
    Term {
        word: ["kapodastr", "capo"],
        sentence: [
            "Svorka přes všechny struny; posune kytaru výš, takže hraješ lehké hmaty a zní to výš.",
            "A clamp across all strings; it moves the guitar higher, so you play easy shapes and it sounds higher.",
        ],
        demo: Demo::TwoChords("G", "A"),
    },
    Term {
        word: ["tempo", "tempo"],
        sentence: [
            "Jak rychle píseň plyne: pomalu, středně nebo rychle.",
            "How fast the song flows: slow, medium or fast.",
        ],
        demo: Demo::Metronome(92, 4),
    },
    Term {
        word: ["BPM", "BPM"],
        sentence: [
            "Počet dob za minutu; 60 BPM je jedna doba za sekundu.",
            "Beats per minute; 60 BPM is one beat per second.",
        ],
        demo: Demo::Metronome(60, 4),
    },
    Term {
        word: ["doba", "beat"],
        sentence: [
            "Jeden úder pulzu písně, ten, na který bys ťukal nohou.",
            "One pulse of the song, the one you would tap your foot to.",
        ],
        demo: Demo::Metronome(80, 4),
    },
    Term {
        word: ["takt", "bar"],
        sentence: [
            "Skupina dob, která se opakuje; první doba taktu zní výš a v písni je nejsilnější.",
            "A group of beats that repeats; the first beat of a bar sounds higher and is the strongest.",
        ],
        demo: Demo::Metronome(100, 3),
    },
    Term {
        word: ["metronom", "metronome"],
        sentence: [
            "Pravidelné cvakání, které drží tempo.",
            "A steady click that keeps the tempo.",
        ],
        demo: Demo::Metronome(110, 4),
    },
    Term {
        word: ["sekce", "section"],
        sentence: [
            "Část písně, třeba sloka nebo refrén; každá může mít vlastní postup.",
            "A part of the song, such as a verse or a chorus; each can have its own progression.",
        ],
        demo: Demo::Progression("Am F C G", 110),
    },
    Term {
        word: ["forma", "form"],
        sentence: [
            "Pořadí sekcí v písni od začátku do konce.",
            "The order of the sections in a song from start to end.",
        ],
        demo: Demo::Progression("Am F C G C G Am F", 120),
    },
    Term {
        word: ["intro", "intro"],
        sentence: [
            "Krátký úvod, než se začne zpívat.",
            "A short opening before the singing starts.",
        ],
        demo: Demo::Progression("Am G", 92),
    },
    Term {
        word: ["sloka", "verse"],
        sentence: [
            "Část, kde se vypráví; každá sloka má jiná slova na stejný postup.",
            "The part that tells the story; each verse has new words over the same progression.",
        ],
        demo: Demo::Progression("Am F C G", 92),
    },
    Term {
        word: ["refrén", "chorus"],
        sentence: [
            "Část, která se vrací se stejnými slovy; bývá nejsilnější.",
            "The part that comes back with the same words; usually the strongest.",
        ],
        demo: Demo::Progression("C G Am F", 92),
    },
    Term {
        word: ["bridge", "bridge"],
        sentence: [
            "Jiná část, která jednou za píseň změní směr, než se vrátí refrén.",
            "A different part that changes direction once in a song before the chorus returns.",
        ],
        demo: Demo::Progression("F G Em Am", 92),
    },
    Term {
        word: ["outro", "outro"],
        sentence: [
            "Závěr písně, kde doznívá.",
            "The end of the song, where it fades out.",
        ],
        demo: Demo::Progression("F G Am", 80),
    },
    Term {
        word: ["tón", "note"],
        sentence: [
            "Jedna znějící výška, kterou zahraje nástroj nebo zazpíváš ty.",
            "One sounding pitch, played by an instrument or sung by you.",
        ],
        demo: Demo::Notes(&[60]),
    },
    Term {
        word: ["rozsah", "range"],
        sentence: [
            "Tóny od nejnižšího po nejvyšší, které pohodlně zazpíváš; Ozvěna hraje jen z nich.",
            "The notes from lowest to highest that you sing comfortably; Echo only plays notes from it.",
        ],
        demo: Demo::Notes(&[55, 57, 59, 60, 62, 64]),
    },
    Term {
        word: ["interval", "interval"],
        sentence: [
            "Vzdálenost mezi dvěma tóny: malý zní jako krok vedle, velký jako skok.",
            "The distance between two notes: a small one sounds like a step next door, a big one like a jump.",
        ],
        demo: Demo::Notes(&[60, 62, 60, 67]),
    },
    Term {
        word: ["cent", "cent"],
        sentence: [
            "Setina kroku mezi dvěma sousedními tóny; podle centů je vidět, o kolik tón ujel.",
            "A hundredth of a step between two neighbouring notes; cents show how far a note drifted.",
        ],
        demo: Demo::Notes(&[60, 61]),
    },
    Term {
        word: ["SoundFont", "SoundFont"],
        sentence: [
            "Soubor s nahranými zvuky nástrojů; když ho dáš do složky zvuky/, doprovod zní podle něj.",
            "A file with recorded instrument sounds; put it in the zvuky/ folder and the accompaniment sounds like it.",
        ],
        demo: Demo::Chord("D"),
    },
    Term {
        word: ["pedál", "pedal"],
        sentence: [
            "Krabička efektů na hlas, kterou zapínáš šlápnutím; tady ji zapne klávesa f a hlas z mikrofonu jde přes efekty do beden.",
            "A box of voice effects you switch on with your foot; here the f key does it and the microphone goes through the effects to the speakers.",
        ],
        demo: Demo::Effect(Effect::Reverb),
    },
    Term {
        word: ["suchý hlas", "dry voice"],
        sentence: [
            "Hlas bez efektů; do beden ho obvykle posílá rovnou zvukovka, bez zpoždění.",
            "Your voice without effects; the sound card usually sends it straight to the speakers, without delay.",
        ],
        demo: Demo::Voice,
    },
    Term {
        word: ["vysílačka", "radio"],
        sentence: [
            "Jen střed hlasu, úzký a přebuzený, jako z vysílačky nebo telefonu.",
            "Only the middle of your voice, narrow and overdriven, as from a radio or a phone.",
        ],
        demo: Demo::Effect(Effect::Radio),
    },
    Term {
        word: ["zkreslení", "distortion"],
        sentence: [
            "Přebuzený hlas, který chrčí a řeže, jako když zesilovači dojde místo.",
            "An overdriven voice that growls and cuts, as when an amplifier runs out of room.",
        ],
        demo: Demo::Effect(Effect::Distortion),
    },
    Term {
        word: ["kruhová modulace", "ring modulation"],
        sentence: [
            "Hlas se násobí jiným tónem a zní kovově, jako robot nebo zvon.",
            "Your voice is multiplied by another tone and sounds metallic, like a robot or a bell.",
        ],
        demo: Demo::Effect(Effect::RingMod),
    },
    Term {
        word: ["pulzování", "pulsing"],
        sentence: [
            "Hlas se v rytmu ztišuje a zesiluje, až se rozseká na pulzy.",
            "Your voice gets quieter and louder in a rhythm until it is chopped into pulses.",
        ],
        demo: Demo::Effect(Effect::Tremolo),
    },
    Term {
        word: ["točící se repro", "rotating speaker"],
        sentence: [
            "Reproduktor, který se otáčí, takže se hlas vlní ve výšce i v síle.",
            "A speaker that spins, so your voice wavers in pitch and in strength.",
        ],
        demo: Demo::Effect(Effect::Leslie),
    },
    Term {
        word: ["zdvojení", "double"],
        sentence: [
            "Druhá kopie hlasu o pár tisícin sekundy později, takže to zní jako dva zpěváci.",
            "A second copy of your voice a few thousandths of a second later, so it sounds like two singers.",
        ],
        demo: Demo::Effect(Effect::Double),
    },
    Term {
        word: ["echo", "tape echo"],
        sentence: [
            "Hlas se po chvíli vrátí, jednou nebo několikrát a pokaždé tišeji, jako z pásky.",
            "Your voice comes back after a moment, once or a few times and quieter each time, as from tape.",
        ],
        demo: Demo::Effect(Effect::Echo),
    },
    Term {
        word: ["dozvuk", "reverb"],
        sentence: [
            "Zvuk místnosti, který po hlase ještě chvíli zní, jako ve velkém sále.",
            "The sound of a room that keeps ringing after your voice, as in a big hall.",
        ],
        demo: Demo::Effect(Effect::Reverb),
    },
];

/// Finds a term by word in either language (ignoring case and diacritics).
pub fn find(word: &str) -> Option<&'static Term> {
    let wanted = crate::text::fold_diacritics(word.trim()).to_lowercase();
    TERMS.iter().find(|t| {
        t.word
            .iter()
            .any(|w| crate::text::fold_diacritics(w).to_lowercase() == wanted)
    })
}

fn chord(name: &str) -> Chord {
    Chord::parse(name).expect("glossary chords are valid")
}

/// The sound of a demo at a sample rate.
pub fn demo_sound(demo: Demo, instrument: Instrument, sample_rate: u32) -> DemoSound {
    match demo {
        Demo::Effect(effect) => DemoSound::Samples(effect_demo(effect, sample_rate)),
        Demo::Voice => DemoSound::Samples(demo_voice(sample_rate)),
        _ => DemoSound::Pattern(demo_pattern(demo, instrument, sample_rate)),
    }
}

/// The pattern that plays a demo (effect demos have none: see [`demo_sound`]).
fn demo_pattern(demo: Demo, instrument: Instrument, sample_rate: u32) -> Pattern {
    match demo {
        Demo::Effect(_) | Demo::Voice => Pattern::default(),
        Demo::Chord(name) => chord_preview(&chord(name), instrument, sample_rate),
        Demo::TwoChords(first, second) => {
            let mut pattern = chord_preview(&chord(first), instrument, sample_rate);
            let second = chord_preview(&chord(second), instrument, sample_rate);
            let offset = pattern.length;
            pattern.events.extend(second.events.iter().map(|e| Event {
                at: e.at + offset,
                kind: e.kind,
            }));
            pattern.length += second.length;
            pattern
        }
        Demo::Progression(chords, bpm) => {
            let chords = parse_chord_list(chords).expect("glossary chords are valid");
            let settings = PlaySettings {
                bpm,
                instrument,
                ..PlaySettings::default()
            };
            let mut pattern = build_loop(&chords, &settings, sample_rate).pattern;
            pattern.looping = false;
            pattern.length += sample_rate as u64;
            pattern
        }
        Demo::Notes(notes) => note_sequence(notes, 0.45, instrument, sample_rate),
        Demo::Metronome(bpm, beats) => {
            let settings = PlaySettings {
                bpm,
                beats_per_bar: beats,
                accompaniment: false,
                instrument,
                ..PlaySettings::default()
            };
            let one_bar = build_loop(&[chord("C")], &settings, sample_rate).pattern;
            let mut pattern = Pattern {
                events: one_bar.events.clone(),
                length: one_bar.length * 2,
                looping: false,
            };
            pattern.events.extend(one_bar.events.iter().map(|e| Event {
                at: e.at + one_bar.length,
                kind: e.kind,
            }));
            pattern
                .events
                .retain(|e| !matches!(e.kind, EventKind::Marker(_)));
            pattern
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::analysis::rms;
    use crate::audio::engine::{Engine, render_pattern};

    #[test]
    fn every_term_has_one_sentence_and_an_audible_demo() {
        for term in TERMS {
            for sentence in term.sentence {
                assert!(sentence.ends_with('.'), "{:?}", term.word);
                assert_eq!(sentence.matches(". ").count(), 0, "{:?}", term.word);
                assert!(!sentence.contains('!'));
            }
            let out = match demo_sound(term.demo, Instrument::Guitar, 24_000) {
                DemoSound::Pattern(pattern) => {
                    assert!(!pattern.looping);
                    let mut engine = Engine::new(24_000);
                    render_pattern(&mut engine, pattern, 1, 0.2)
                }
                DemoSound::Samples(samples) => samples,
            };
            let peak = out.iter().fold(0.0_f32, |a, s| a.max(s.abs()));
            assert!(
                peak > 0.1 && rms(&out) > 0.001,
                "{} demo is silent",
                term.word()
            );
        }
    }

    #[test]
    fn interface_words_are_explained() {
        for word in [
            "akord",
            "postup",
            "nálada",
            "tónina",
            "moll",
            "dur",
            "tempo",
            "BPM",
            "takt",
            "doba",
            "metronom",
            "smyčka",
            "tabulatura",
            "kapodastr",
            "pražec",
            "barré",
            "posun",
            "sekce",
            "forma",
            "intro",
            "sloka",
            "refrén",
            "bridge",
            "outro",
            "hmat",
            "SoundFont",
            "pedál",
            "suchý hlas",
        ] {
            assert!(find(word).is_some(), "{word}");
        }
        assert!(find("napeti").is_none());
        for effect in Effect::ALL {
            for lang in [crate::lang::Lang::Cs, crate::lang::Lang::En] {
                crate::lang::set_for_thread(Some(lang));
                assert!(find(effect.word()).is_some(), "{}", effect.word());
            }
        }
        crate::lang::set_for_thread(None);
    }
}
