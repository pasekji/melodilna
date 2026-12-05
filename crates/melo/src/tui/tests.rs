//! Screen tests: the interface rendered into a `TestBackend`, compared with
//! snapshots in `snapshots/`.

use super::app::{App, Clock, ScreenA, ScreenB, Side};
use super::theme::Palette;
use crate::player::Player;
use chrono::{Local, TimeZone};
use melodilna_core::ideas::{self, IdeaKind};
use melodilna_core::library::{self, IDEAS_DIR, Library};
use melodilna_core::progressions::builtin;
use melodilna_core::song::SongStatus;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub const WIDTH: u16 = 80;
pub const HEIGHT: u16 = 24;

/// A data folder with three songs and two ideas, and an app on top of it.
pub fn sample_app() -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    library::init(dir.path()).unwrap();
    let lib = Library::open(dir.path()).unwrap();
    let day = |d: &str| d.parse().unwrap();
    let mut first = lib
        .create_song("grey morning", &builtin()[0], 92, 4, day("2026-10-01"))
        .unwrap();
    first.song.append_lyrics(
        Some(0),
        &["[Am]Grey morning [F]light on the [C]kitchen [G]wall".to_string()],
    );
    first
        .song
        .set_status(SongStatus::InProgress, day("2026-10-05"));
    lib.save(&mut first).unwrap();
    lib.create_song("static", &builtin()[1], 70, 4, day("2026-10-03"))
        .unwrap();
    lib.create_song("no title yet", &builtin()[2], 126, 4, day("2026-10-04"))
        .unwrap();
    let moment = Local.with_ymd_and_hms(2026, 10, 11, 18, 0, 0).unwrap();
    ideas::capture(
        &dir.path().join(IDEAS_DIR),
        IdeaKind::Line,
        "the kettle sings before i do",
        Local.with_ymd_and_hms(2026, 10, 2, 9, 15, 0).unwrap(),
    )
    .unwrap();
    ideas::capture(
        &dir.path().join(IDEAS_DIR),
        IdeaKind::Title,
        "paper boats",
        Local.with_ymd_and_hms(2026, 10, 9, 21, 40, 0).unwrap(),
    )
    .unwrap();
    let app = App::new(
        lib,
        Player::silent("test"),
        Palette::BASIC,
        Clock::Fixed(moment),
    );
    (dir, app)
}

/// Renders the app and returns the screen as text.
pub fn render(app: &mut App) -> String {
    // Messages from opening (no sound) would make snapshots depend on setup.
    app.message = None;
    let screen = render_keep_message(app);
    assert_fits(&screen);
    screen
}

/// Every rendered row is exactly the terminal width, so no wide character
/// pushes a border out of place.
pub fn assert_fits(screen: &str) {
    for line in screen.lines() {
        let inner = line.trim_start_matches('"').trim_end_matches('"');
        assert_eq!(
            unicode_width::UnicodeWidthStr::width(inner),
            WIDTH as usize,
            "{inner}"
        );
    }
}

pub fn render_keep_message(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    terminal.backend().to_string()
}

pub fn press(app: &mut App, code: KeyCode) {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE));
}

pub fn ctrl(app: &mut App, c: char) {
    app.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
}

pub fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, KeyCode::Char(c));
    }
}

#[test]
fn cover_screen() {
    let (_dir, mut app) = sample_app();
    insta::assert_snapshot!(render(&mut app));
}

#[test]
fn cover_moves_with_vim_keys_and_arrows() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Down);
    assert_eq!(app.cover_selected, 2);
    press(&mut app, KeyCode::Char('k'));
    assert_eq!(app.cover_selected, 1);
    insta::assert_snapshot!(render(&mut app));
}

#[test]
fn empty_cover() {
    let dir = tempfile::tempdir().unwrap();
    library::init(dir.path()).unwrap();
    let lib = Library::open(dir.path()).unwrap();
    let moment = Local.with_ymd_and_hms(2026, 10, 11, 18, 0, 0).unwrap();
    let mut app = App::new(
        lib,
        Player::silent("test"),
        Palette::BASIC,
        Clock::Fixed(moment),
    );
    insta::assert_snapshot!(render(&mut app));
}

#[test]
fn new_song_from_the_cover() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('n'));
    type_text(&mut app, "paper boats");
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.songs.len(), 4);
    let (_, selected) = &app.songs[app.cover_selected];
    assert_eq!(selected.title(), "paper boats");
    assert_eq!(selected.song.progression().len(), 4);
    // The new song opens right away, ready to play.
    assert_eq!(app.screen_a, ScreenA::Song);
    insta::assert_snapshot!("new_song_opened", render(&mut app));
}

/// Opens the first song on the cover (grey morning).
fn open_first_song() -> (tempfile::TempDir, App) {
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen_a, ScreenA::Song);
    (dir, app)
}

fn song_file(dir: &tempfile::TempDir, slug: &str) -> String {
    std::fs::read_to_string(dir.path().join(format!("pisne/{slug}/pisen.cho"))).unwrap()
}

#[test]
fn song_preview_and_form() {
    let (_dir, mut app) = open_first_song();
    insta::assert_snapshot!(render(&mut app));
}

#[test]
fn writing_with_chord_key() {
    let (dir, mut app) = open_first_song();
    // Second section (chorus), then write.
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('e'));
    assert!(app.song_is_editing());
    // In the editor, letters are text, not commands.
    ctrl(&mut app, 'g');
    type_text(&mut app, "Paper ");
    ctrl(&mut app, 'g');
    type_text(&mut app, "boats on the sink");
    press(&mut app, KeyCode::Enter);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Esc);
    assert!(!app.song_is_editing());
    let text = song_file(&dir, "grey-morning");
    assert!(
        text.contains(
            "{start_of_chorus: refrén}\n[Am]Paper [F]boats on the sink\n\n{end_of_chorus}"
        ),
        "{text}"
    );
    insta::assert_snapshot!("writing_with_chord_key_preview", render(&mut app));
}

#[test]
fn transposing_shows_capo_advice() {
    let (dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('+'));
    press(&mut app, KeyCode::Char('+'));
    assert!(song_file(&dir, "grey-morning").contains("[Bm]Grey morning [G]light"));
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Char('-'));
    press(&mut app, KeyCode::Char('-'));
    assert!(song_file(&dir, "grey-morning").contains("{key: Am}"));
}

#[test]
fn picking_a_progression_by_mood() {
    let (dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('p'));
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Enter);
    let text = song_file(&dir, "grey-morning");
    assert!(
        text.contains("{start_of_chorus: refrén}\n{x_postup: C G Am F}\n{x_nalada: otevřená}"),
        "{text}"
    );
}

#[test]
fn custom_progression_from_fitting_chords() {
    let (dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('p'));
    for _ in 0..20 {
        press(&mut app, KeyCode::Char('j'));
    }
    press(&mut app, KeyCode::Enter);
    // Builder: Em (easiest), then Am, then the first again.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Backspace);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Char('u'));
    let text = song_file(&dir, "grey-morning");
    assert!(text.contains("{x_postup: Em Am}"), "{text}");
}

#[test]
fn sections_move_and_get_added() {
    let (dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('J'));
    let text = song_file(&dir, "grey-morning");
    assert!(text.find("start_of_chorus") < text.find("start_of_verse"));
    press(&mut app, KeyCode::Char('a'));
    // Offered: intro, sloka, refrén, bridge, outro; the picker starts on sloka.
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Enter);
    let text = song_file(&dir, "grey-morning");
    assert!(text.contains("{start_of_bridge: bridge}"), "{text}");
    assert_eq!(app.song_view.as_ref().unwrap().section, 2);
}

#[test]
fn tempo_and_meter_on_the_song() {
    let (dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('r'));
    press(&mut app, KeyCode::Char('b'));
    let text = song_file(&dir, "grey-morning");
    assert!(text.contains("{tempo: 126}"));
    assert!(text.contains("{time: 3/4}"));
}

#[test]
fn tab_keeps_the_editor_open() {
    let (_dir, mut app) = open_first_song();
    press(&mut app, KeyCode::Char('e'));
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.side, Side::B);
    press(&mut app, KeyCode::Tab);
    assert!(app.song_is_editing());
    type_text(&mut app, "q?");
    assert!(!app.quit);
    assert!(app.overlay.is_none());
}

#[test]
fn capture_from_anywhere() {
    let (dir, mut app) = sample_app();
    app.side = Side::B;
    ctrl(&mut app, 'o');
    type_text(&mut app, "salt on the window");
    press(&mut app, KeyCode::Down);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Enter);
    let all = ideas::open_ideas(&dir.path().join(IDEAS_DIR));
    assert_eq!(all.len(), 3);
    assert_eq!(all[2].kind, IdeaKind::Title);
    assert_eq!(all[2].text, "salt on the window");
}

#[test]
fn status_cycles_on_the_cover() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('j'));
    let slug = app.songs[1].1.slug.clone();
    press(&mut app, KeyCode::Char('s'));
    let entry = app.library.find_song(&slug).unwrap();
    assert_eq!(entry.song.status(), SongStatus::InProgress);
}

#[test]
fn review_assigns_and_discards() {
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(app.screen_a, ScreenA::Review);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Enter);
    insta::assert_snapshot!("review_picker", render(&mut app));
    press(&mut app, KeyCode::Enter);
    let notes = std::fs::read_to_string(dir.path().join("pisne/grey-morning/poznamky.md")).unwrap();
    assert!(notes.contains("the kettle sings before i do"));
    press(&mut app, KeyCode::Char('x'));
    assert!(app.ideas.is_empty());
    assert_eq!(app.screen_a, ScreenA::Cover);
}

#[test]
fn side_b_loop_screen() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.side, Side::B);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Char('l'));
    press(&mut app, KeyCode::Char('r'));
    press(&mut app, KeyCode::Char('b'));
    press(&mut app, KeyCode::Char('m'));
    press(&mut app, KeyCode::Char('i'));
    insta::assert_snapshot!("side_b_loop_changed", render(&mut app));
}

#[test]
fn help_with_glossary() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('?'));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('j'));
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Esc);
    assert!(app.overlay.is_none());
}

#[test]
fn playing_without_sound_says_why() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char(' '));
    let screen = render_keep_message(&app);
    assert!(screen.contains("Zvuk nehraje: test"), "{screen}");
}

#[test]
fn quit_with_q_and_ctrl_c() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('q'));
    assert!(app.quit);
    let (_dir, mut app) = sample_app();
    ctrl(&mut app, 'c');
    assert!(app.quit);
}

#[test]
fn every_screen_fits_the_frame() {
    // Each rendered row must be exactly the terminal width, so no wide
    // character pushes a border out of place.
    let (_dir, mut app) = sample_app();
    for side in [Side::A, Side::B] {
        app.side = side;
        let screen = render(&mut app);
        for line in screen.lines() {
            let inner = line.trim_start_matches('"').trim_end_matches('"');
            assert_eq!(
                unicode_width::UnicodeWidthStr::width(inner),
                WIDTH as usize,
                "{inner}"
            );
        }
    }
}

#[test]
fn workshop_game_from_start_to_song() {
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.screen_a, ScreenA::Workshop);
    insta::assert_snapshot!(render(&mut app));
    press(&mut app, KeyCode::Char('m'));
    press(&mut app, KeyCode::Enter);
    assert!(app.screen_takes_typing());
    type_text(&mut app, "the cup is coldd");
    // No deleting in this mode: backspace does nothing.
    press(&mut app, KeyCode::Backspace);
    press(&mut app, KeyCode::Enter);
    type_text(&mut app, "rim like a quiet moon");
    insta::assert_snapshot!("workshop_writing", render(&mut app));
    press(&mut app, KeyCode::Esc);
    let saved: Vec<_> = std::fs::read_dir(dir.path().join("napady/dilna"))
        .unwrap()
        .collect();
    assert_eq!(saved.len(), 1);
    insta::assert_snapshot!("workshop_select", render(&mut app));
    // Mark the second line, send it to the capture file and to song 02.
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char('c'));
    let open = ideas::open_ideas(&dir.path().join(IDEAS_DIR));
    assert!(open.iter().any(|i| i.text == "rim like a quiet moon"));
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Enter);
    let song = std::fs::read_to_string(dir.path().join("pisne/static/pisen.cho")).unwrap();
    assert!(
        song.ends_with("{comment: z dílny}\nrim like a quiet moon\n"),
        "{song}"
    );
    let first_line = &app.workshop.lines[0];
    assert_eq!(first_line, "the cup is coldd");
}

#[test]
fn workshop_minutes_and_custom_packs() {
    let (dir, mut app) = sample_app();
    std::fs::write(
        dir.path().join("hry/ráno.txt"),
        "Write about the first sound.\n",
    )
    .unwrap();
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(app.workshop.games.len(), 4);
    press(&mut app, KeyCode::Char('+'));
    assert_eq!(app.workshop.minutes, 11);
    for _ in 0..3 {
        press(&mut app, KeyCode::Char('j'));
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.workshop.prompt, "Write about the first sound.");
    // Esc right away: nothing written, nothing saved.
    press(&mut app, KeyCode::Esc);
    assert!(!dir.path().join("napady/dilna").exists());
}

#[test]
fn chords_on_side_b() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('2'));
    insta::assert_snapshot!(render(&mut app));
    // Chords for the song selected on the cover (grey morning, A moll), with capo 2.
    press(&mut app, KeyCode::Char('p'));
    press(&mut app, KeyCode::Char('+'));
    press(&mut app, KeyCode::Char('+'));
    press(&mut app, KeyCode::Char('j'));
    insta::assert_snapshot!("chords_for_song_with_capo", render(&mut app));
    press(&mut app, KeyCode::Char('1'));
    assert_eq!(app.screen_b, super::app::ScreenB::Loop);
}

#[test]
fn song_changed_elsewhere_is_not_overwritten() {
    let (dir, mut app) = open_first_song();
    let path = dir.path().join("pisne/grey-morning/pisen.cho");
    // Another editor changes the file while the song is open.
    let theirs = std::fs::read_to_string(&path)
        .unwrap()
        .replace("kitchen", "garden");
    std::fs::write(&path, &theirs).unwrap();

    press(&mut app, KeyCode::Char('e'));
    type_text(&mut app, "my new line");
    press(&mut app, KeyCode::Esc);

    assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);
    let kept =
        std::fs::read_to_string(dir.path().join("pisne/grey-morning/pisen.konflikt.cho")).unwrap();
    assert!(kept.contains("my new line"));
    assert!(kept.contains("kitchen"));
    let screen = render_keep_message(&app);
    assert!(screen.contains("nic jsem nepřepsal"), "{screen}");
    // The open song is now the version from disk, and saving works again.
    assert!(
        app.song_view
            .as_ref()
            .unwrap()
            .entry
            .song
            .to_text()
            .contains("garden")
    );
    assert!(app.last_conflict.is_some());
    press(&mut app, KeyCode::Char('r'));
    assert!(std::fs::read_to_string(&path).unwrap().contains("garden"));
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("{tempo: 126}")
    );
}

#[test]
fn editor_hides_metadata_and_keeps_it() {
    let (dir, mut app) = open_first_song();
    let path = dir.path().join("pisne/grey-morning/pisen.cho");
    let before = std::fs::read_to_string(&path).unwrap();
    press(&mut app, KeyCode::Char('e'));
    let shown = app.song_view.as_ref().unwrap().editor.lines().to_vec();
    assert!(shown.iter().all(|l| !l.contains('{')), "{shown:?}");
    assert_eq!(shown[0], "── sloka 1 ──");
    // Leaving without a change writes nothing.
    press(&mut app, KeyCode::Esc);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);

    // Breaking a section header keeps the editor open and the file untouched.
    press(&mut app, KeyCode::Char('e'));
    press(&mut app, KeyCode::Up);
    type_text(&mut app, "x");
    press(&mut app, KeyCode::Esc);
    assert!(app.song_is_editing());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    let screen = render_keep_message(&app);
    assert!(screen.contains("Řádky sekcí"), "{screen}");
}

#[test]
fn section_length_from_the_form_view() {
    let (dir, mut app) = open_first_song();
    let song = |dir: &tempfile::TempDir| song_file(dir, "grey-morning");
    // One line of lyrics: one pass. Two more passes by hand.
    press(&mut app, KeyCode::Char('>'));
    press(&mut app, KeyCode::Char('>'));
    assert!(song(&dir).contains("{start_of_verse: sloka 1}\n{x_opakovani: 3}\n"));
    insta::assert_snapshot!(render(&mut app));
    // Back to the default: the hand setting disappears.
    press(&mut app, KeyCode::Char('<'));
    press(&mut app, KeyCode::Char(','));
    press(&mut app, KeyCode::Char('<'));
    assert!(!song(&dir).contains("x_opakovani"));
    let view = app.song_view.as_ref().unwrap();
    assert_eq!(view.song().section_repeats(0), 1);
}

// ----- the first-song guide ------------------------------------------------

fn guide_step(app: &App) -> melodilna_core::guide::Step {
    app.guide.as_ref().expect("guide is open").state.step
}

/// Starts the guide on a new song called "paper boats".
fn start_guide() -> (tempfile::TempDir, App) {
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('p'));
    type_text(&mut app, "paper boats");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen_a, ScreenA::Guide);
    (dir, app)
}

/// Writes four lines in the theme game and marks them all.
fn write_and_mark(app: &mut App) {
    press(app, KeyCode::Enter);
    for line in [
        "paper boats on the sink",
        "salt on the window",
        "a key with no door",
        "late again",
        "the radio hums",
    ] {
        type_text(app, line);
        press(app, KeyCode::Enter);
    }
    press(app, KeyCode::Esc);
    for _ in 0..4 {
        press(app, KeyCode::Char(' '));
        press(app, KeyCode::Char('j'));
    }
}

#[test]
fn guide_walks_through_all_eight_steps() {
    use melodilna_core::guide::Step;
    let (dir, mut app) = start_guide();
    let file = |dir: &tempfile::TempDir| song_file(dir, "paper-boats");

    assert_eq!(guide_step(&app), Step::Mood);
    insta::assert_snapshot!("guide_1_mood", render(&mut app));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Right);
    assert_eq!(guide_step(&app), Step::Position);
    assert!(file(&dir).contains("{x_nalada: otevřená}"));

    press(&mut app, KeyCode::Char('+'));
    press(&mut app, KeyCode::Char('+'));
    insta::assert_snapshot!("guide_2_position", render(&mut app));
    press(&mut app, KeyCode::Right);
    assert!(file(&dir).contains("{key: D}"), "{}", file(&dir));

    assert_eq!(guide_step(&app), Step::Theme);
    insta::assert_snapshot!("guide_3_theme_choose", render(&mut app));
    write_and_mark(&mut app);
    // A fifth line can't be marked.
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(app.workshop.marked.iter().filter(|m| **m).count(), 4);
    insta::assert_snapshot!("guide_3_theme_marked", render(&mut app));
    press(&mut app, KeyCode::Right);

    assert_eq!(guide_step(&app), Step::Chorus);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char('o'));
    insta::assert_snapshot!("guide_4_chorus", render(&mut app));
    press(&mut app, KeyCode::Right);

    assert_eq!(guide_step(&app), Step::ChorusMelody);
    insta::assert_snapshot!("guide_5_chorus_melody", render(&mut app));
    press(&mut app, KeyCode::Right);

    assert_eq!(guide_step(&app), Step::Verse);
    press(&mut app, KeyCode::Char('v'));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('v'));
    press(&mut app, KeyCode::Char('e'));
    assert!(app.screen_takes_typing());
    press(&mut app, KeyCode::Enter);
    type_text(&mut app, "the kettle sings");
    press(&mut app, KeyCode::Enter);
    type_text(&mut app, "nobody calls");
    insta::assert_snapshot!("guide_6_verse_writing", render(&mut app));
    press(&mut app, KeyCode::Esc);
    insta::assert_snapshot!("guide_6_verse", render(&mut app));
    press(&mut app, KeyCode::Right);

    assert_eq!(guide_step(&app), Step::Form);
    insta::assert_snapshot!("guide_7_form", render(&mut app));
    let text = file(&dir);
    assert!(text.contains("{start_of_chorus: refrén}\n[D]salt on the window\n[D]paper boats on the sink\n{end_of_chorus}"), "{text}");
    assert!(
        text.contains("[D]a key with no door\n[D]late again\n[D]the kettle sings\n[D]nobody calls"),
        "{text}"
    );
    press(&mut app, KeyCode::Right);

    assert_eq!(guide_step(&app), Step::Done);
    insta::assert_snapshot!("guide_8_done", render(&mut app));
    let text = file(&dir);
    assert!(!text.contains("x_pruvodce"), "{text}");
    assert!(text.contains("{x_stav: rozestavěno}"));
    // The finished song is plain ChordPro: a round trip changes nothing.
    assert_eq!(
        melodilna_core::chordpro::Document::parse(&text).to_text(),
        text
    );
    // grey morning was already finished; this is the second sketch.
    assert_eq!(app.guide.as_ref().unwrap().finished_sketches, 2);

    // Open it in the editor.
    press(&mut app, KeyCode::Char('e'));
    assert_eq!(app.screen_a, ScreenA::Song);
    assert!(app.song_is_editing());
}

#[test]
fn guide_back_and_skip() {
    use melodilna_core::guide::Step;
    let (dir, mut app) = start_guide();
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Left);
    assert_eq!(guide_step(&app), Step::Mood);
    // The choice is remembered.
    assert_eq!(app.guide.as_ref().unwrap().selected, 2);
    // Skipping every step still ends with a playable song.
    for _ in 0..7 {
        press(&mut app, KeyCode::Char('x'));
    }
    assert_eq!(guide_step(&app), Step::Done);
    let text = song_file(&dir, "paper-boats");
    assert!(text.contains("{x_nalada: temná}"), "{text}");
    assert!(text.contains("{start_of_verse: sloka 2}"));
    assert!(!text.contains("x_pruvodce"));
}

/// A second app on the same folder, as after closing and starting again.
fn reopen(dir: &tempfile::TempDir) -> App {
    let lib = Library::open(dir.path()).unwrap();
    let moment = Local.with_ymd_and_hms(2026, 10, 12, 9, 0, 0).unwrap();
    App::new(
        lib,
        Player::silent("test"),
        Palette::BASIC,
        Clock::Fixed(moment),
    )
}

#[test]
fn guide_is_saved_on_leaving_and_resumes_at_the_same_step() {
    use melodilna_core::guide::Step;
    let (dir, mut app) = start_guide();
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Char('-'));
    press(&mut app, KeyCode::Right);
    write_and_mark(&mut app);
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Right);
    let before = app.guide.as_ref().unwrap().state.clone();
    assert_eq!(before.step, Step::ChorusMelody);
    // esc leaves the guide; the progress is in the song.
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.screen_a, ScreenA::Cover);
    assert!(song_file(&dir, "paper-boats").contains("{x_pruvodce: krok=5;"));

    let mut again = reopen(&dir);
    press(&mut again, KeyCode::Char('p'));
    insta::assert_snapshot!("guide_resume_offer", render(&mut again));
    press(&mut again, KeyCode::Enter);
    assert_eq!(again.screen_a, ScreenA::Guide);
    assert_eq!(again.guide.as_ref().unwrap().state, before);
    // The picker's last item starts a new song instead.
    let mut third = reopen(&dir);
    press(&mut third, KeyCode::Char('p'));
    press(&mut third, KeyCode::Char('j'));
    press(&mut third, KeyCode::Enter);
    type_text(&mut third, "low tide");
    press(&mut third, KeyCode::Enter);
    assert_eq!(third.guide.as_ref().unwrap().entry.slug, "low-tide");
}

#[test]
fn guide_keeps_unfinished_writing_when_the_app_closes() {
    use melodilna_core::guide::Step;
    let (dir, mut app) = start_guide();
    press(&mut app, KeyCode::Char('x'));
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(guide_step(&app), Step::Theme);
    press(&mut app, KeyCode::Enter);
    type_text(&mut app, "half a thought");
    // What the interface does when it closes (q or ctrl+c).
    app.flush_guide();
    assert!(song_file(&dir, "paper-boats").contains("zapis=half a thought"));

    let mut again = reopen(&dir);
    again.open_guide_for(Some("paper boats"));
    assert_eq!(guide_step(&again), Step::Theme);
    assert_eq!(again.workshop.lines, vec!["half a thought"]);
    insta::assert_snapshot!("guide_resumed_theme", render(&mut again));
}

#[test]
fn guide_from_the_shell_with_a_title() {
    let (dir, mut app) = sample_app();
    app.start_at(super::Start::Guide(Some("harbour lights".into())));
    assert_eq!(app.screen_a, ScreenA::Guide);
    assert!(song_file(&dir, "harbour-lights").contains("x_pruvodce"));
    // Without a title and nothing in progress, it asks for one.
    let (_dir, mut app) = sample_app();
    app.start_at(super::Start::Guide(None));
    assert!(matches!(
        app.overlay,
        Some(super::overlays::Overlay::Input(_))
    ));
}

#[test]
fn guide_uses_the_measured_voice_range() {
    let (dir, _app) = sample_app();
    melodilna_core::settings::save_voice_range(&dir.path().join("melodilna.toml"), 52, 66).unwrap();
    let mut app = reopen(&dir);
    app.start_at(super::Start::Guide(Some("low tide".into())));
    // melancholická (A moll): the range centre B3 suggests two steps down.
    press(&mut app, KeyCode::Right);
    assert_eq!(app.guide.as_ref().unwrap().state.shift, -2);
    insta::assert_snapshot!(render(&mut app));
}

// ----- Ozvěna ----------------------------------------------------------------

const MIC_RATE: u32 = 48_000;

/// A sung note (synthetic voice) with a slightly flat attack.
fn sung(midi: f32, seconds: f32) -> Vec<f32> {
    use std::f32::consts::TAU;
    let n = (seconds * MIC_RATE as f32) as usize;
    let mut phase = 0.0;
    (0..n)
        .map(|i| {
            let t = i as f32 / MIC_RATE as f32;
            let slide = (1.0 - t / 0.08).max(0.0) * -0.5;
            let hz = 440.0 * 2f32.powf((midi + slide - 69.0) / 12.0);
            phase += TAU * hz / MIC_RATE as f32;
            let fade = (t / 0.02).min(1.0) * ((seconds - t) / 0.03).clamp(0.0, 1.0);
            0.3 * fade * (phase.sin() + 0.3 * (2.0 * phase).sin())
        })
        .collect()
}

fn quiet(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * MIC_RATE as f32) as usize]
}

/// The sample app with a measured range (E3 to F#4) and a scripted microphone.
fn echo_app() -> (tempfile::TempDir, App) {
    let (dir, _) = sample_app();
    melodilna_core::settings::save_voice_range(&dir.path().join("melodilna.toml"), 52, 66).unwrap();
    let mut app = reopen(&dir);
    app.echo.mic = Some(crate::mic::Mic::scripted(MIC_RATE));
    (dir, app)
}

fn hear(app: &mut App, samples: &[f32]) {
    app.echo.mic.as_mut().unwrap().feed(samples);
    app.tick();
}

fn targets(app: &App) -> Vec<f32> {
    app.echo
        .task
        .as_ref()
        .unwrap()
        .notes
        .iter()
        .map(|&n| n as f32)
        .collect()
}

/// Sings a row back: each note 0.6 s with short pauses, filled up to `seconds`.
fn sing_row(app: &mut App, notes: &[f32], seconds: f32) {
    let mut samples = quiet(0.2);
    for &note in notes {
        samples.extend(sung(note, 0.6));
        samples.extend(quiet(0.2));
    }
    let rest = seconds - samples.len() as f32 / MIC_RATE as f32;
    samples.extend(quiet(rest.max(0.0) + 0.05));
    hear(app, &samples);
}

#[test]
fn echo_game_round_trip() {
    use super::echo::Phase;
    use melodilna_core::echo::Game;
    let (_dir, mut app) = echo_app();
    app.open_echo(Some(Game::Echo), None);
    assert_eq!(app.echo.phase, Phase::Listening);
    insta::assert_snapshot!("echo_ozvena_listening", render(&mut app));
    let notes = targets(&app);
    assert!(notes.iter().all(|&n| (52.0..=66.0).contains(&n)));
    sing_row(&mut app, &notes, 2.6);
    assert_eq!(app.echo.phase, Phase::Feedback);
    assert!(app.echo.outcome.as_ref().unwrap().hit);
    assert_eq!(app.counter(), 1);
    insta::assert_snapshot!("echo_ozvena_feedback", render(&mut app));

    // Next task has two notes; sung one step too high, then tried again right.
    press(&mut app, KeyCode::Enter);
    let notes = targets(&app);
    assert_eq!(notes.len(), 2);
    let high: Vec<f32> = notes.iter().map(|n| n + 1.0).collect();
    sing_row(&mut app, &high, 3.6);
    let outcome = app.echo.outcome.clone().unwrap();
    assert!(!outcome.hit);
    assert!(outcome.results.iter().all(|r| r.word() == "vysoko"));
    assert_eq!(app.echo.round.as_ref().unwrap().streak, 0);
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(app.echo.phase, Phase::Listening);
    sing_row(&mut app, &notes, 3.6);
    assert!(app.echo.outcome.as_ref().unwrap().hit);
    // The retry is practice: the streak stays at zero.
    assert_eq!(app.echo.round.as_ref().unwrap().streak, 0);
    assert_eq!(app.echo.round.as_ref().unwrap().tasks_done(), 2);
}

#[test]
fn echo_lift_shows_live_and_holds() {
    use super::echo::Phase;
    use melodilna_core::echo::Game;
    let (_dir, mut app) = echo_app();
    app.open_echo(Some(Game::Lift), None);
    let target = targets(&app)[0];
    // Comes in 60 cents low first: the indicator says low.
    hear(&mut app, &sung(target - 0.6, 0.7));
    assert_eq!(app.echo.phase, Phase::Listening);
    insta::assert_snapshot!("echo_vytah_live", render(&mut app));
    // Then holds it for over two seconds.
    hear(&mut app, &sung(target, 2.4));
    assert_eq!(app.echo.phase, Phase::Feedback);
    assert!(app.echo.outcome.as_ref().unwrap().hit);
    insta::assert_snapshot!("echo_vytah_feedback", render(&mut app));
}

#[test]
fn echo_find_by_humming() {
    use super::echo::Phase;
    use melodilna_core::echo::Game;
    let (_dir, mut app) = echo_app();
    app.open_echo(
        Some(Game::Find),
        Some(melodilna_core::echo::Strictness::Medium),
    );
    let target = targets(&app)[0];
    hear(&mut app, &sung(target + 2.0, 0.8));
    hear(&mut app, &sung(target + 0.1, 0.6));
    insta::assert_snapshot!("echo_najdi_live", render(&mut app));
    hear(&mut app, &sung(target + 0.1, 0.9));
    assert_eq!(app.echo.phase, Phase::Feedback);
    assert!(app.echo.outcome.as_ref().unwrap().hit);
}

#[test]
fn echo_alternate_pairs_get_faster() {
    use super::echo::Phase;
    use melodilna_core::echo::{Game, PAIR_SECONDS};
    let (_dir, mut app) = echo_app();
    app.open_echo(Some(Game::Alternate), None);
    let notes = targets(&app);
    for (pair, seconds) in PAIR_SECONDS.iter().enumerate() {
        assert_eq!(app.echo.pair, pair);
        let window = 2.0 * seconds + 1.4;
        let mut samples = quiet(0.15);
        samples.extend(sung(notes[0], seconds.max(0.45)));
        samples.extend(quiet(0.15));
        samples.extend(sung(notes[1], seconds.max(0.45)));
        let rest = window - samples.len() as f32 / MIC_RATE as f32;
        samples.extend(quiet(rest.max(0.0) + 0.05));
        hear(&mut app, &samples);
        if pair == 0 {
            insta::assert_snapshot!("echo_stridacka_after_first_pair", render(&mut app));
        }
    }
    assert_eq!(app.echo.phase, Phase::Feedback);
    let outcome = app.echo.outcome.clone().unwrap();
    assert_eq!(outcome.results.len(), 8);
    assert!(outcome.hit, "{outcome:?}");
}

#[test]
fn echo_round_ends_with_a_note_and_a_log_entry() {
    use super::echo::Phase;
    use melodilna_core::echo::Game;
    let (dir, mut app) = echo_app();
    app.open_echo(Some(Game::Echo), None);
    let notes = targets(&app);
    sing_row(&mut app, &notes, 2.6);
    // The first x leaves the answer (that task is done), then nine skips.
    for _ in 0..10 {
        press(&mut app, KeyCode::Char('x'));
    }
    assert_eq!(app.echo.phase, Phase::Summary);
    insta::assert_snapshot!("echo_summary", render(&mut app));
    let (records, _) = melodilna_core::session::read(&dir.path().join("cviceni/sezeni.jsonl"));
    let round = records.last().unwrap().ozvena.clone().unwrap();
    assert_eq!(round.hra, "ozvena");
    assert_eq!(round.uloh, 10);
    assert_eq!(round.nejdelsi_serie, 1);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.echo.phase, Phase::Setup);
}

#[test]
fn echo_measures_the_range_first() {
    use super::echo::Phase;
    let (dir, mut app) = sample_app();
    app.echo.mic = Some(crate::mic::Mic::scripted(MIC_RATE));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('3'));
    insta::assert_snapshot!("echo_setup", render(&mut app));
    // No range yet: starting a round measures first.
    press(&mut app, KeyCode::Enter);
    assert_eq!(
        app.echo.phase,
        Phase::Measure {
            high: false,
            listening: false
        }
    );
    insta::assert_snapshot!("echo_measure", render(&mut app));
    press(&mut app, KeyCode::Enter);
    hear(
        &mut app,
        &[quiet(0.3), sung(50.0, 3.5), quiet(0.4)].concat(),
    );
    assert_eq!(
        app.echo.phase,
        Phase::Measure {
            high: true,
            listening: false
        }
    );
    press(&mut app, KeyCode::Enter);
    hear(
        &mut app,
        &[quiet(0.3), sung(64.0, 3.5), quiet(0.4)].concat(),
    );
    assert_eq!(app.echo.phase, Phase::Measured);
    let settings = Library::open(dir.path()).unwrap().settings().unwrap();
    assert_eq!(settings.hlas.nejnizsi, Some(50));
    assert_eq!(settings.hlas.nejvyssi, Some(64));
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.echo.phase, Phase::Listening);
    let round = app.echo.round.as_ref().unwrap();
    assert_eq!(round.range.low, 50);
}

#[test]
fn echo_skipping_the_measurement_uses_the_careful_range() {
    use super::echo::Phase;
    use melodilna_core::voice::VoiceRange;
    let (_dir, mut app) = sample_app();
    app.echo.mic = Some(crate::mic::Mic::scripted(MIC_RATE));
    app.open_echo(Some(melodilna_core::echo::Game::Lift), None);
    assert!(matches!(app.echo.phase, Phase::Measure { .. }));
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(app.echo.phase, Phase::Listening);
    assert_eq!(app.echo.round.as_ref().unwrap().range, VoiceRange::DEFAULT);
}

// ----- English ----------------------------------------------------------

/// Czech letters left on an English screen, apart from the program's name
/// and the name of the other language.
fn czech_letters(screen: &str) -> Vec<String> {
    let cleaned = screen
        .replace("MELODÍLNA", "")
        .replace("Melodílna", "")
        .replace("čeština", "");
    cleaned
        .lines()
        .filter(|line| {
            line.chars()
                .any(|c| "áčďéěíňóřšťúůýžÁČĎÉĚÍŇÓŘŠŤÚŮÝŽ".contains(c))
        })
        .map(str::to_string)
        .collect()
}

fn english_app() -> (tempfile::TempDir, App) {
    melodilna_core::lang::set_for_thread(Some(melodilna_core::lang::Lang::En));
    sample_app()
}

fn assert_english(name: &str, app: &mut App) {
    let screen = render(app);
    let left = czech_letters(&screen);
    assert!(left.is_empty(), "{name}: {left:#?}");
    insta::assert_snapshot!(name, screen);
}

#[test]
fn english_side_a() {
    let (dir, mut app) = english_app();
    let settings = std::fs::read_to_string(dir.path().join("melodilna.toml")).unwrap();
    assert!(settings.contains("jazyk = \"en\""), "{settings}");
    assert_english("en_cover", &mut app);
    press(&mut app, KeyCode::Enter);
    assert_english("en_song", &mut app);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('r'));
    assert_english("en_review", &mut app);
    press(&mut app, KeyCode::Esc);
    press(&mut app, KeyCode::Char('d'));
    assert_english("en_workshop", &mut app);
    melodilna_core::lang::set_for_thread(None);
}

#[test]
fn english_guide() {
    let (_dir, mut app) = english_app();
    press(&mut app, KeyCode::Char('p'));
    type_text(&mut app, "paper boats");
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen_a, ScreenA::Guide);
    assert_english("en_guide_mood", &mut app);
    press(&mut app, KeyCode::Right);
    assert_english("en_guide_position", &mut app);
    melodilna_core::lang::set_for_thread(None);
}

#[test]
fn english_side_b() {
    let (_dir, mut app) = english_app();
    press(&mut app, KeyCode::Tab);
    assert_english("en_loop", &mut app);
    press(&mut app, KeyCode::Char('2'));
    assert_english("en_chords", &mut app);
    press(&mut app, KeyCode::Char('?'));
    assert_english("en_help", &mut app);
    melodilna_core::lang::set_for_thread(None);
}

#[test]
fn english_echo() {
    melodilna_core::lang::set_for_thread(Some(melodilna_core::lang::Lang::En));
    let (_dir, mut app) = echo_app();
    app.open_echo(None, None);
    assert_english("en_echo_setup", &mut app);
    app.open_echo(Some(melodilna_core::echo::Game::Echo), None);
    assert_english("en_echo_listening", &mut app);
    melodilna_core::lang::set_for_thread(None);
}

#[test]
fn language_switches_in_the_help() {
    melodilna_core::lang::set_for_thread(Some(melodilna_core::lang::Lang::Cs));
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('?'));
    press(&mut app, KeyCode::Char('l'));
    assert!(melodilna_core::lang::is_en());
    let settings = std::fs::read_to_string(dir.path().join("melodilna.toml")).unwrap();
    assert!(settings.contains("jazyk = \"en\""), "{settings}");
    let screen = render_keep_message(&app);
    assert!(screen.contains("terms"), "{screen}");
    press(&mut app, KeyCode::Char('l'));
    assert!(!melodilna_core::lang::is_en());
    let settings = std::fs::read_to_string(dir.path().join("melodilna.toml")).unwrap();
    assert!(settings.contains("jazyk = \"cs\""), "{settings}");
    melodilna_core::lang::set_for_thread(None);
}

// ----- screenshots ------------------------------------------------------

/// The screen as an SVG picture in the cassette colors, for the README.
fn screen_svg(app: &mut App) -> String {
    use ratatui::style::{Color, Modifier};
    app.palette = Palette::TRUE_COLOR;
    app.message = None;
    let mut terminal = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).unwrap();
    terminal.draw(|frame| app.draw(frame)).unwrap();
    let buffer = terminal.backend().buffer().clone();

    const CELL_W: f32 = 10.0;
    const CELL_H: f32 = 20.0;
    const PAD: f32 = 20.0;
    let background = "#0D0C0A";
    let text = "#E8DFC8";
    let hex = |color: Color, fallback: &str| match color {
        Color::Rgb(r, g, b) => format!("#{r:02X}{g:02X}{b:02X}"),
        _ => fallback.to_string(),
    };
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };

    let width = WIDTH as f32 * CELL_W + 2.0 * PAD;
    let height = HEIGHT as f32 * CELL_H + 2.0 * PAD;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"{background}\"/>\n\
         <g font-family=\"'DejaVu Sans Mono', Menlo, Consolas, monospace\" font-size=\"16\">\n"
    );
    for y in 0..HEIGHT {
        let mut x = 0;
        while x < WIDTH {
            let cell = &buffer[(x, y)];
            let style = (cell.fg, cell.bg, cell.modifier);
            let start = x;
            let mut run = String::new();
            while x < WIDTH && {
                let c = &buffer[(x, y)];
                (c.fg, c.bg, c.modifier) == style
            } {
                run.push_str(buffer[(x, y)].symbol());
                x += 1;
            }
            let (mut fg, mut bg) = (hex(style.0, text), hex(style.1, background));
            if style.2.contains(Modifier::REVERSED) {
                std::mem::swap(&mut fg, &mut bg);
            }
            let top = PAD + y as f32 * CELL_H;
            if bg != background {
                svg += &format!(
                    "<rect x=\"{:.1}\" y=\"{top:.1}\" width=\"{:.1}\" height=\"{CELL_H:.1}\" fill=\"{bg}\"/>\n",
                    PAD + start as f32 * CELL_W,
                    (x - start) as f32 * CELL_W
                );
            }
            let weight = if style.2.contains(Modifier::BOLD) {
                " font-weight=\"bold\""
            } else {
                ""
            };
            // One <text> per word: browsers collapse runs of spaces, so every
            // word gets its own position and width in cells. Frame lines are
            // drawn as lines, so they join up between rows.
            let chars: Vec<char> = run.chars().collect();
            let mut i = 0;
            while i < chars.len() {
                if chars[i] == ' ' {
                    i += 1;
                    continue;
                }
                if let Some(arms) = frame_arms(chars[i]) {
                    let left = PAD + (start as usize + i) as f32 * CELL_W;
                    let (cx, cy) = (left + CELL_W / 2.0, top + CELL_H / 2.0);
                    let ends = [
                        (cx, top),
                        (cx, top + CELL_H),
                        (left, cy),
                        (left + CELL_W, cy),
                    ];
                    for (arm, (ex, ey)) in arms.iter().zip(ends) {
                        if *arm {
                            svg += &format!(
                                "<line x1=\"{cx:.1}\" y1=\"{cy:.1}\" x2=\"{ex:.1}\" y2=\"{ey:.1}\" stroke=\"{fg}\" stroke-width=\"1.4\" stroke-linecap=\"square\"/>\n"
                            );
                        }
                    }
                    i += 1;
                    continue;
                }
                let from = i;
                while i < chars.len() && chars[i] != ' ' && frame_arms(chars[i]).is_none() {
                    i += 1;
                }
                let word: String = chars[from..i].iter().collect();
                svg += &format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{fg}\"{weight} textLength=\"{:.1}\" lengthAdjust=\"spacingAndGlyphs\">{}</text>\n",
                    PAD + (start as usize + from) as f32 * CELL_W,
                    top + CELL_H * 0.75,
                    (i - from) as f32 * CELL_W,
                    escape(&word)
                );
            }
        }
    }
    svg += "</g>\n</svg>\n";
    svg
}

/// Which arms of a frame character are drawn: up, down, left, right.
fn frame_arms(c: char) -> Option<[bool; 4]> {
    Some(match c {
        '│' => [true, true, false, false],
        '─' => [false, false, true, true],
        '┌' => [false, true, false, true],
        '┐' => [false, true, true, false],
        '└' => [true, false, false, true],
        '┘' => [true, false, true, false],
        '├' => [true, true, false, true],
        '┤' => [true, true, true, false],
        _ => return None,
    })
}

/// Writes the README screenshots to `assets/screenshots/`.
/// Run: `cargo test -p melo -- --ignored screenshots`
#[test]
#[ignore]
fn screenshots() {
    use melodilna_core::lang::{Lang, set_for_thread};
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/screenshots");
    std::fs::create_dir_all(&out).unwrap();
    let save = |name: &str, lang: Lang, app: &mut App| {
        let path = out.join(format!("{name}-{}.svg", lang.code()));
        std::fs::write(path, screen_svg(app)).unwrap();
    };
    for lang in Lang::ALL {
        set_for_thread(Some(lang));
        let (_dir, mut app) = sample_app();
        save("cover", lang, &mut app);
        press(&mut app, KeyCode::Enter);
        save("song", lang, &mut app);

        let (_dir, mut app) = sample_app();
        press(&mut app, KeyCode::Tab);
        save("loop", lang, &mut app);
        press(&mut app, KeyCode::Char('2'));
        press(&mut app, KeyCode::Char('p'));
        save("chords", lang, &mut app);

        let (_dir, mut app) = sample_app();
        press(&mut app, KeyCode::Char('p'));
        type_text(&mut app, "paper boats");
        press(&mut app, KeyCode::Enter);
        save("guide", lang, &mut app);

        let (_dir, mut app) = sample_app();
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Char('4'));
        press(&mut app, KeyCode::Char('k'));
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Char('j'));
        save("pedal", lang, &mut app);

        let (_dir, mut app) = echo_app();
        app.open_echo(Some(melodilna_core::echo::Game::Lift), None);
        let note = targets(&app)[0];
        let mut samples = quiet(0.3);
        samples.extend(sung(note + 0.2, 1.2));
        hear(&mut app, &samples);
        save("echo", lang, &mut app);
    }
    set_for_thread(None);
}

// ----- pedal --------------------------------------------------------------

#[test]
fn pedal_screen_chooses_and_saves_effects() {
    let (dir, mut app) = sample_app();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('4'));
    assert_eq!(app.screen_b, ScreenB::Pedal);
    // The reverb (last effect) is selected and on by default.
    insta::assert_snapshot!("pedal_screen", render(&mut app));
    // Echo on, on the beat, a little more of it.
    press(&mut app, KeyCode::Char('k'));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Char('+'));
    let echo = app
        .pedal
        .rig
        .settings
        .slot(melodilna_core::audio::effects::Effect::Echo);
    assert!(echo.on);
    assert_eq!(echo.variant, 1);
    assert_eq!(echo.amount, 6);
    let saved: melodilna_core::settings::LocalSettings =
        melodilna_core::settings::load_toml(&dir.path().join("mistni.toml")).unwrap();
    assert_eq!(saved.pedal.echo.druh.as_deref(), Some("v-rytmu"));
    assert!(saved.pedal.echo.zapnuto);
    // A new app reads them back.
    let again = App::new(
        Library::open(dir.path()).unwrap(),
        Player::silent("test"),
        Palette::BASIC,
        Clock::Fixed(Local.with_ymd_and_hms(2026, 10, 11, 18, 0, 0).unwrap()),
    );
    assert_eq!(again.pedal.rig.settings.slots, app.pedal.rig.settings.slots);
}

#[test]
fn stomping_without_sound_says_why() {
    let (_dir, mut app) = sample_app();
    press(&mut app, KeyCode::Char('f'));
    assert!(!app.pedal.rig.is_on());
    let message = app.message.as_ref().expect("a message");
    assert!(message.error);
    // In the editor, f is just a letter.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('e'));
    app.message = None;
    press(&mut app, KeyCode::Char('f'));
    assert!(app.message.is_none());
}

#[test]
fn english_pedal() {
    let (_dir, mut app) = english_app();
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('4'));
    assert_english("en_pedal", &mut app);
    melodilna_core::lang::set_for_thread(None);
}
