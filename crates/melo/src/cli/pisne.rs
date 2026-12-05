//! Song commands: `init`, `nova`, `pisne`, `stav`, `nahled`, `posun`, `sekce`.

use super::Context;
use anyhow::{Context as _, Result, anyhow, bail};
use melodilna_core::library::{self, Library, SaveOutcome, SongEntry};
use melodilna_core::music::tempo::TempoWord;
use melodilna_core::progressions;
use melodilna_core::song::{PreviewLine, SectionKind, Song, SongStatus};
use melodilna_core::text::{count_songs, fold_diacritics};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Today's date on this machine.
pub fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

/// Opens the library or explains how to create it.
pub fn open_library(context: &Context) -> Result<Library> {
    match &context.root {
        Some(root) => Ok(Library::open(root)?),
        None => {
            let place = melodilna_core::folder::find_root_from_env()
                .map(|(root, _)| root.display().to_string())
                .unwrap_or_else(|| "~/melodilna".into());
            bail!(
                "{}",
                trf!(
                    "Složka Melodílny ještě neexistuje. Založ ji: melo init {place}",
                    "The Melodílna folder doesn't exist yet. Create it: melo init {place}"
                )
            )
        }
    }
}

/// Explains a save conflict: what happened and what to do.
pub fn conflict_message(kept: &Path, changed_at: Option<SystemTime>) -> String {
    let when = changed_at
        .map(|t| {
            trf!(
                " (v {})",
                " (at {})",
                chrono::DateTime::<chrono::Local>::from(t).format("%H:%M")
            )
        })
        .unwrap_or_default();
    let name = kept
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    trf!(
        "Píseň se mezitím změnila mimo Melodílnu{when}, nic jsem nepřepsal. \
         Tvoje verze je vedle v {name}; porovnej ji s pisen.cho a přenes, co chceš zachovat.",
        "The song changed outside Melodílna in the meantime{when}, I overwrote nothing. Your version is next to it in {name}; compare it with pisen.cho and carry over what you want to keep."
    )
}

/// Saves a song; a conflict becomes an error with the explanation.
pub fn save_or_explain(library: &Library, entry: &mut SongEntry) -> Result<()> {
    match library.save(entry)? {
        SaveOutcome::Saved => Ok(()),
        SaveOutcome::Conflict { kept, changed_at } => {
            bail!("{}", conflict_message(&kept, changed_at))
        }
    }
}

fn find(library: &Library, query: &str) -> Result<SongEntry> {
    library.find_song(query).ok_or_else(|| {
        anyhow!("{}", trf!("Píseň „{query}“ nemám. Seznam ukáže melo pisne, píseň jde zadat číslem.", "I don't have the song “{query}”. melo songs shows the list; a song can be given by its number."))
    })
}

pub fn init(path: Option<PathBuf>) -> Result<()> {
    let root = match path {
        Some(p) => p,
        None => melodilna_core::folder::find_root_from_env()
            .map(|(root, _)| root)
            .ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr!(
                        "Nevím, kde je domovská složka. Zadej cestu: melo init ~/melodilna",
                        "I don't know where the home folder is. Give a path: melo init ~/melodilna"
                    )
                )
            })?,
    };
    let report = library::init(&root).with_context(|| {
        trf!(
            "Složku {} nejde založit",
            "The folder {} can't be created",
            root.display()
        )
    })?;
    let shown = root.display();
    if report.created.is_empty() {
        println!(
            "{}",
            trf!(
                "Složka {shown} už je připravená, nic jsem neměnil.",
                "The folder {shown} is ready already, I changed nothing."
            )
        );
    } else {
        println!(
            "{}",
            trf!(
                "Složka Melodílny je v {shown}.",
                "The Melodílna folder is in {shown}."
            )
        );
        println!(
            "{}",
            trf!("Založil jsem: {}", "Created: {}", report.created.join(", "))
        );
    }
    let default_root = melodilna_core::folder::user_home_dir().map(|h| h.join("melodilna"));
    if default_root.as_deref() != Some(root.as_path())
        && std::env::var_os(melodilna_core::folder::HOME_VAR).is_none()
    {
        println!(
            "{}",
            trf!(
                "Melo tuhle složku najde, když v ní spustíš příkaz, nebo když nastavíš MELODILNA_HOME={shown}.",
                "melo finds this folder when you run a command inside it, or when you set MELODILNA_HOME={shown}."
            )
        );
    }
    if !root.join(".git").exists() {
        println!(
            "{}",
            trf!(
                "Verze textů pohlídá git: cd {shown} && git init",
                "Let git keep the versions of your lyrics: cd {shown} && git init"
            )
        );
    }
    println!(
        "{}",
        tr!(
            "První píseň: melo nova \"název\"",
            "First song: melo new \"title\""
        )
    );
    Ok(())
}

pub fn nova(title: &str, mood: Option<&str>, tempo: Option<&str>) -> Result<()> {
    let context = Context::load();
    let library = open_library(&context)?;
    let list = context.progressions();
    let progression = match mood {
        Some(m) => progressions::find_by_mood(&list, m)
            .cloned()
            .ok_or_else(|| {
                anyhow!(
                    "{}",
                    trf!(
                        "Náladu „{m}“ nemám. Seznam ukáže melo postupy.",
                        "I don't have the mood “{m}”. melo progressions shows the list."
                    )
                )
            })?,
        None => list
            .first()
            .cloned()
            .unwrap_or_else(|| progressions::builtin()[0].clone()),
    };
    let bpm = match tempo {
        Some(t) => super::smycka::parse_tempo(t)?,
        None => TempoWord::Medium.default_bpm(),
    };
    let entry = library.create_song(title, &progression, bpm, 4, today())?;
    let number = library
        .songs()
        .iter()
        .position(|e| e.slug == entry.slug)
        .map_or(0, |i| i + 1);
    println!(
        "{}",
        trf!(
            "Píseň {number:02} {} je založená · {} · {}.",
            "Song {number:02} {} is created · {} · {}.",
            entry.title(),
            progression.mood(),
            TempoWord::from_bpm(bpm).adjective()
        )
    );
    println!("{}", trf!("Soubor: {}", "File: {}", entry.path.display()));
    println!(
        "{}",
        trf!(
            "Přehraješ ji: melo smycka --pisen {number}",
            "Play it: melo loop --song {number}"
        )
    );
    Ok(())
}

/// Lines of the library listing.
pub fn library_lines(library: &Library, today: chrono::NaiveDate) -> Vec<String> {
    let songs = library.songs_by_status();
    let mut lines = vec![trf!("obal · {}", "cover · {}", count_songs(songs.len()))];
    let mut current = None;
    for (number, entry) in &songs {
        let status = entry.song.status();
        if current != Some(status) {
            lines.push(String::new());
            lines.push(status.word().to_string());
            current = Some(status);
        }
        lines.push(format!(
            "  {number:02} {:<24} [{}]  {}",
            entry.title(),
            status.word(),
            entry.song.next_step()
        ));
    }
    lines.push(String::new());
    lines.push(library.stats(today).describe());
    lines
}

pub fn pisne() -> Result<()> {
    let library = open_library(&Context::load())?;
    if library.songs().is_empty() {
        println!(
            "{}",
            tr!(
                "Obal je zatím prázdný. První píseň: melo nova \"název\"",
                "The cover is empty so far. First song: melo new \"title\""
            )
        );
        return Ok(());
    }
    for line in library_lines(&library, today()) {
        println!("{line}");
    }
    Ok(())
}

pub fn stav(query: &str, status: &str) -> Result<()> {
    let library = open_library(&Context::load())?;
    let mut entry = find(&library, query)?;
    let Some(status) = SongStatus::parse(status) else {
        bail!(
            "{}",
            trf!(
                "Stav „{status}“ neznám. Zvol skica, rozestaveno, hotovo nebo odlozeno.",
                "I don't know the state “{status}”. Choose sketch, in-progress, done or shelved."
            )
        );
    };
    entry.song.set_status(status, today());
    save_or_explain(&library, &mut entry)?;
    println!(
        "{}",
        trf!(
            "{} je teď [{}].",
            "{} is now [{}].",
            entry.title(),
            status.word()
        )
    );
    Ok(())
}

/// The preview as plain text lines.
pub fn preview_lines(song: &Song) -> Vec<String> {
    let mut lines = Vec::new();
    for line in song.preview() {
        match line {
            PreviewLine::Heading { text, .. } => lines.push(format!("[{text}]")),
            PreviewLine::Lyrics { line, .. } => {
                if !line.chords.is_empty() {
                    lines.push(format!("  {}", line.chords));
                }
                lines.push(format!("  {}", line.lyrics));
            }
            PreviewLine::Note(text) => lines.push(format!("  ({text})")),
            PreviewLine::Blank => lines.push(String::new()),
        }
    }
    lines
}

/// The header line: mood, tempo, key in words.
pub fn song_summary(song: &Song) -> String {
    let bpm = song.tempo();
    let mood = song
        .mood()
        .map(|m| melodilna_core::progressions::mood_word(&m).to_string())
        .unwrap_or_else(|| tr!("vlastní", "own").into());
    let key = song.key().map(|k| k.display_name()).unwrap_or_default();
    trf!(
        "{mood} · {} · nálada {key} · tempo {bpm} BPM · {} doby v taktu",
        "{mood} · {} · key {key} · tempo {bpm} BPM · {} beats per bar",
        TempoWord::from_bpm(bpm).adjective(),
        song.beats_per_bar()
    )
}

pub fn nahled(query: &str) -> Result<()> {
    let library = open_library(&Context::load())?;
    let entry = find(&library, query)?;
    println!("{} [{}]", entry.title(), entry.song.status().word());
    println!("{}", song_summary(&entry.song));
    println!();
    for line in preview_lines(&entry.song) {
        println!("{line}");
    }
    Ok(())
}

/// Parses "+1", "-2", "vys", "niz".
fn parse_steps(text: &str) -> Result<i32> {
    match fold_diacritics(text.trim()).to_lowercase().as_str() {
        "vys" | "nahoru" | "up" => Ok(1),
        "niz" | "dolu" | "down" => Ok(-1),
        other => other.trim_start_matches('+').parse::<i32>().map_err(|_| {
            anyhow!(
                "{}",
                trf!(
                    "Posun „{text}“ nerozumím. Napiš třeba +1, -1, vys nebo niz.",
                    "I don't understand the shift “{text}”. Write +1, -1, up or down, for example."
                )
            )
        }),
    }
}

pub fn posun(query: &str, steps: &str) -> Result<()> {
    let library = open_library(&Context::load())?;
    let mut entry = find(&library, query)?;
    let steps = parse_steps(steps)?;
    let capo = entry.song.transpose(steps);
    save_or_explain(&library, &mut entry)?;
    let direction = if steps >= 0 {
        tr!("výš", "up")
    } else {
        tr!("níž", "down")
    };
    let key = entry
        .song
        .key()
        .map(|k| trf!(" · teď {}", " · now {}", k.display_name()))
        .unwrap_or_default();
    println!(
        "{}",
        trf!(
            "{} je o {} {} {direction}{key}.",
            "{} is {} {} {direction}{key}.",
            entry.title(),
            steps.abs(),
            tr!(
                melodilna_core::text::plural(
                    steps.unsigned_abs() as usize,
                    "krok",
                    "kroky",
                    "kroků"
                ),
                melodilna_core::lang::plural_en(steps.unsigned_abs() as usize, "step", "steps")
            )
        )
    );
    let progression: Vec<String> = entry
        .song
        .progression()
        .iter()
        .map(|c| c.to_string())
        .collect();
    println!(
        "{}",
        trf!("Postup: {}", "Progression: {}", progression.join(" "))
    );
    if let Some(capo) = capo {
        let shapes: Vec<String> = capo.shapes.iter().map(|c| c.to_string()).collect();
        println!(
            "{}",
            trf!(
                "Některé hmaty jsou těžké. S kapodastrem na {}. pražci hraješ lehčí tvary: {}",
                "Some shapes are hard. With a capo on fret {} you play easier shapes: {}",
                capo.capo,
                shapes.join(" ")
            )
        );
    }
    Ok(())
}

/// Options of `melo sekce`.
#[derive(Debug, Default)]
pub struct SectionOptions {
    pub move_from: Option<usize>,
    pub move_to: Option<usize>,
    pub mood_for: Option<usize>,
    pub mood: Option<String>,
    pub add: Option<String>,
    pub remove: Option<usize>,
    /// Section whose length to set...
    pub length_for: Option<usize>,
    /// ...to this many passes of its progression.
    pub passes: Option<u32>,
}

fn parse_kind(text: &str) -> Result<SectionKind> {
    match fold_diacritics(text.trim()).to_lowercase().as_str() {
        "intro" => Ok(SectionKind::Intro),
        "sloka" | "verse" => Ok(SectionKind::Verse),
        "refren" | "chorus" => Ok(SectionKind::Chorus),
        "bridge" => Ok(SectionKind::Bridge),
        "outro" => Ok(SectionKind::Outro),
        _ => bail!(
            "{}",
            trf!(
                "Sekci „{text}“ neznám. Zvol intro, sloka, refren, bridge nebo outro.",
                "I don't know the section “{text}”. Choose intro, verse, chorus, bridge or outro."
            )
        ),
    }
}

/// Section list lines.
pub fn section_lines(song: &Song) -> Vec<String> {
    song.sections()
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let chords: Vec<String> = song
                .section_progression(i)
                .iter()
                .map(|c| c.to_string())
                .collect();
            format!(
                "  {}. {:<12} {:<16} {} · {}×",
                i + 1,
                s.name(),
                song.section_mood(i)
                    .map(|m| melodilna_core::progressions::mood_word(&m).to_string())
                    .unwrap_or_default(),
                chords.join(" "),
                song.section_repeats(i)
            )
        })
        .collect()
}

pub fn sekce(query: &str, options: &SectionOptions) -> Result<()> {
    let context = Context::load();
    let library = open_library(&context)?;
    let mut entry = find(&library, query)?;
    let count = entry.song.sections().len();
    let check = |n: usize| -> Result<usize> {
        if n == 0 || n > count {
            bail!(
                "{}",
                trf!(
                    "Sekce {n} neexistuje, píseň má {count}.",
                    "Section {n} doesn't exist, the song has {count}."
                )
            );
        }
        Ok(n - 1)
    };
    let mut changed = false;
    if let (Some(from), Some(to)) = (options.move_from, options.move_to) {
        let mut index = check(from)?;
        let target = check(to)?;
        while index != target {
            let delta = if target > index { 1 } else { -1 };
            index = entry.song.move_section(index, delta).ok_or_else(|| {
                anyhow!(
                    "{}",
                    tr!(
                        "Sekce bez začátku a konce nejde přesunout.",
                        "A section without a start and an end can't be moved."
                    )
                )
            })?;
        }
        changed = true;
    }
    if let (Some(n), Some(mood)) = (options.mood_for, &options.mood) {
        let index = check(n)?;
        let list = context.progressions();
        let progression = progressions::find_by_mood(&list, mood).ok_or_else(|| {
            anyhow!(
                "{}",
                trf!(
                    "Náladu „{mood}“ nemám. Seznam ukáže melo postupy.",
                    "I don't have the mood “{mood}”. melo progressions shows the list."
                )
            )
        })?;
        entry.song.set_section_progression(index, progression);
        changed = true;
    }
    if let (Some(n), Some(passes)) = (options.length_for, options.passes) {
        let index = check(n)?;
        entry.song.set_section_repeats(index, passes);
        changed = true;
    }
    if let Some(kind) = &options.add {
        let kind = parse_kind(kind)?;
        entry.song.add_section(kind, None);
        changed = true;
    }
    if let Some(n) = options.remove {
        let index = check(n)?;
        if !entry.song.remove_section(index) {
            bail!(
                "{}",
                tr!(
                    "Tahle sekce nejde odebrat.",
                    "This section can't be removed."
                )
            );
        }
        changed = true;
    }
    if changed {
        save_or_explain(&library, &mut entry)?;
    }
    println!("{}", trf!("{} · forma", "{} · form", entry.title()));
    for line in section_lines(&entry.song) {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflict_message_says_what_to_do() {
        let message = conflict_message(Path::new("/x/pisen.konflikt.cho"), None);
        assert!(message.contains("nic jsem nepřepsal"));
        assert!(message.contains("pisen.konflikt.cho"));
        assert!(message.contains("porovnej"));
        assert!(!message.contains('!'));
    }

    #[test]
    fn steps_parse() {
        assert_eq!(parse_steps("+1").unwrap(), 1);
        assert_eq!(parse_steps("-2").unwrap(), -2);
        assert_eq!(parse_steps("výš").unwrap(), 1);
        assert_eq!(parse_steps("niz").unwrap(), -1);
        assert!(parse_steps("hodně").is_err());
    }

    #[test]
    fn listing_and_preview() {
        let dir = tempfile::tempdir().unwrap();
        library::init(dir.path()).unwrap();
        let library = Library::open(dir.path()).unwrap();
        let day = "2026-10-11".parse().unwrap();
        let mut entry = library
            .create_song("grey morning", &progressions::builtin()[0], 92, 4, day)
            .unwrap();
        entry
            .song
            .append_lyrics(Some(0), &["[Am]Grey morning [F]light".to_string()]);
        library.save(&mut entry).unwrap();
        let lines = library_lines(&library, day);
        assert_eq!(lines[0], "obal · 1 píseň");
        assert!(lines[3].contains("01 grey morning"));
        assert!(lines[3].contains("[skica]"));
        let preview = preview_lines(&entry.song);
        assert_eq!(preview[0], "[sloka 1]");
        assert_eq!(preview[1], "  Am           F");
        assert!(song_summary(&entry.song).contains("nálada A moll"));
        let sections = section_lines(&entry.song);
        assert!(sections[0].contains("melancholická"));
        assert!(sections[0].contains("Am F C G"));
    }
}
