//! `melo akordy`: chord shapes as tablature.

use anyhow::{Result, bail};
use melodilna_core::music::chord::{Chord, parse_chord_list};
use melodilna_core::music::key::Key;
use melodilna_core::music::shapes::{dictionary, shape_for, sort_by_ease};
use melodilna_core::music::tab::render_tab;
use melodilna_core::music::transpose::shapes_with_capo;

/// Chords per row of tablature.
const PER_ROW: usize = 6;

/// What to show.
pub struct Options {
    pub names: Vec<String>,
    pub key: Option<String>,
    pub capo: Option<u8>,
    /// Chords that fit this song (number or title).
    pub song: Option<String>,
}

/// Chords selected by the options, easiest first when listing a key.
pub fn select(options: &Options) -> Result<(Vec<Chord>, String)> {
    if let Some(query) = &options.song {
        let library = super::pisne::open_library(&super::Context::load())?;
        let Some(entry) = library.find_song(query) else {
            bail!(
                "{}",
                trf!(
                    "Píseň „{query}“ nemám. Seznam ukáže melo pisne.",
                    "I don't have the song “{query}”. melo songs shows the list."
                )
            );
        };
        let Some(key) = entry.song.key() else {
            bail!(
                "{}",
                trf!(
                    "Píseň {} nemá tóninu ani postup.",
                    "The song {} has no key and no progression.",
                    entry.title()
                )
            );
        };
        let mut chords = key.fitting_chords();
        sort_by_ease(&mut chords);
        return Ok((
            chords,
            trf!(
                "Akordy, které sedí k písni {} · tónina {}",
                "Chords that fit the song {} · key {}",
                entry.title(),
                key.display_name()
            ),
        ));
    }
    if let Some(key_name) = &options.key {
        let Some(key) = Key::parse(key_name) else {
            bail!(
                "{}",
                trf!(
                    "„{key_name}“ neznám jako tóninu. Zkus třeba Am nebo C.",
                    "I don't know “{key_name}” as a key. Try Am or C, for example."
                )
            );
        };
        let mut chords = key.fitting_chords();
        sort_by_ease(&mut chords);
        return Ok((
            chords,
            trf!(
                "Akordy, které k sobě sedí · tónina {}",
                "Chords that fit together · key {}",
                key.display_name()
            ),
        ));
    }
    if options.names.is_empty() {
        let chords = dictionary().into_iter().map(|(c, _)| c).collect();
        return Ok((
            chords,
            tr!(
                "Slovník akordů, od nejlehčích",
                "Chord dictionary, easiest first"
            )
            .to_string(),
        ));
    }
    match parse_chord_list(&options.names.join(" ")) {
        Ok(chords) => Ok((chords, String::new())),
        Err(word) => bail!(
            "{}",
            trf!(
                "„{word}“ není akord. Akordy se píšou anglicky, třeba Am, C, F#m.",
                "“{word}” is not a chord. Chords use English names, like Am, C, F#m."
            )
        ),
    }
}

/// Renders chords as rows of tablature with difficulty words underneath.
pub fn render(chords: &[Chord], capo: Option<u8>) -> Vec<String> {
    let mut lines = Vec::new();
    let shown: Vec<(Chord, Chord)> = match capo {
        Some(fret) if fret > 0 => chords
            .iter()
            .cloned()
            .zip(shapes_with_capo(chords, fret))
            .collect(),
        _ => chords.iter().map(|c| (c.clone(), c.clone())).collect(),
    };
    for row in shown.chunks(PER_ROW) {
        let columns: Vec<(String, _)> = row
            .iter()
            .filter_map(|(_, shape_chord)| {
                shape_for(shape_chord).map(|s| (shape_chord.to_string(), s))
            })
            .collect();
        lines.extend(render_tab(&columns));
        let words: Vec<String> = row
            .iter()
            .filter_map(|(sound, shape_chord)| {
                let shape = shape_for(shape_chord)?;
                Some(if sound != shape_chord {
                    trf!(
                        "{} zní jako {sound}",
                        "{} sounds like {sound}",
                        shape.difficulty.word()
                    )
                } else {
                    shape.difficulty.word().to_string()
                })
            })
            .collect();
        lines.push(format!("  {}", words.join(" · ")));
        let missing: Vec<String> = row
            .iter()
            .filter(|(_, c)| shape_for(c).is_none())
            .map(|(_, c)| c.to_string())
            .collect();
        if !missing.is_empty() {
            lines.push(trf!(
                "  bez hmatu: {}",
                "  no shape: {}",
                missing.join(", ")
            ));
        }
        lines.push(String::new());
    }
    lines
}

pub fn run(options: &Options) -> Result<()> {
    let (chords, title) = select(options)?;
    if !title.is_empty() {
        println!("{title}");
    }
    if let Some(capo) = options.capo.filter(|&c| c > 0) {
        println!(
            "{}",
            trf!(
                "Kapodastr na {capo}. pražci: hraješ tvary nahoře, zní to jako původní akordy.",
                "Capo on fret {capo}: you play the shapes above, it sounds like the original chords."
            )
        );
    }
    println!();
    for line in render(&chords, options.capo) {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_listing_is_sorted_by_ease() {
        let options = Options {
            names: vec![],
            key: Some("Am".into()),
            capo: None,
            song: None,
        };
        let (chords, title) = select(&options).unwrap();
        assert_eq!(chords[0].to_string(), "Em");
        assert_eq!(chords.last().unwrap().to_string(), "F");
        assert!(title.contains("A moll"));
    }

    #[test]
    fn capo_rendering_names_the_sound() {
        let chords = parse_chord_list("Bm").unwrap();
        let lines = render(&chords, Some(2));
        assert!(lines[0].contains("Am"));
        assert!(lines[7].contains("zní jako Bm"), "{lines:?}");
    }

    #[test]
    fn bad_names_are_reported() {
        let options = Options {
            names: vec!["Hello".into()],
            key: None,
            capo: None,
            song: None,
        };
        assert!(select(&options).is_err());
    }
}
