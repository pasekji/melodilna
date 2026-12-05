# Contributing

Thanks for wanting to help. Melodílna is a small tool with a strong opinion about what it is, so
please read [docs/design.md](docs/design.md) first; the house rules below follow from it.
Decisions the design leaves open are logged in [docs/rozhodnuti.md](docs/rozhodnuti.md).

Bug reports and ideas are welcome as issues. For a larger change, open an issue before the pull
request so we can agree on the direction.

## Before every commit

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI also builds without the audio device (`--no-default-features`), checks the minimum Rust
version (1.88) and the native PipeWire backend.

## What the tool does and doesn't do

1. The author writes the lyrics and melodies. Nothing generates finished lyrics or melodies, and
   nothing grades the singing of songs. The tool gives prompts, measures and keeps notes.
2. No music theory needed. Everything can be chosen by ear; the tool uses everyday words and shows
   the technical term only as a small label.
3. One sound engine (`melodilna_core::audio::Engine`) serves every feature.
4. Everything is files: ChordPro, Markdown, TOML, JSON Lines, WAV. No database.
5. Keyboard first, and every feature runs as a subcommand too. A feature is built as a subcommand
   first and gets a screen afterwards.
6. Collecting and writing are separate from judging and fixing.
7. Every phase is usable on its own. Don't add features from a later phase.

## No theory

- The everyday word first, the technical name small next to it ("melancholic", small
  "mood · A minor").
- Chords appear only as six-line tablature (top line is the e string), never as a diagram. Every
  chord can be played.
- Chords are inserted into lyrics with a key from the section's progression, never typed.
- The key is never chosen by name; the song moves up and down by semitones.
- Tempo is tapped or chosen by word (slow, medium, fast). Four beats to a bar until changed.
- Every technical term in the interface needs an entry in `melodilna_core::glossary` (a sentence
  and a sound example) in both languages.
- English notation as in tabs: strings e B G D A E, the note B (not H).

## The audio thread

- `Engine::render` never allocates, locks or calls anything blocking.
- Commands reach the engine through `rtrb`. Large data (patterns) arrives as a `Box` and the old
  one goes back on a "garbage" channel, so it is freed outside the audio thread.
- Synth voices are preallocated (a fixed number, delay lines with fixed capacity).
- Never assume a sample rate; compute everything from the device's rate. Input and output may
  differ.
- Everything audible renders into a buffer and to WAV without a device; tests use rendered data.
- Code for the sound device (cpal) lives only in the `melo` crate behind the `device` feature.

## Language and voice

- Identifiers, comments and commit messages are in English.
- The interface speaks Czech and English. Every text the user sees goes through
  `tr!("česky", "in English")` or `trf!("… {x} …", "… {x} …")` from `melodilna_core::lang`;
  write both versions together.
- Data stays Czech in both languages: file and folder names, settings keys, ChordPro directives
  and the words stored in them. Parsers accept the English words too.
- Subcommands have Czech names without diacritics (`melo zachyt`) and an English alias in
  `crates/melo/src/cli/help.rs`, together with the English help.
- The voice of the interface: short notes as if written on a cassette cover, informal, no
  exclamation marks, no emoji. Tape deck labels in English capitals: REC, PLAY, STOP. Errors say
  plainly what happened and what to do.
- Red only for a running recording and for errors.
- Tests and sample data never use lyrics or titles of existing songs.

## Screens

Screens are tested with insta snapshots in `crates/melo/src/tui/snapshots/`, in both languages
(the English ones start with `en_`). After a deliberate change of the look:

```sh
INSTA_UPDATE=always cargo test
git diff crates/melo/src/tui/snapshots/
```

The README screenshots in `assets/screenshots/` are generated from the same test setup:

```sh
cargo test -p melo -- --ignored screenshots
```

## Code style

Write readable, idiomatic Rust without clever tricks; the code is meant to be read by people who
are still learning the language. Prefer a plain `match` and a named helper over a dense chain.
Keep pure logic in `melodilna-core` and everything that touches the terminal or the sound card in
`melo`.

## Recording a decision

When you decide something the design doesn't cover, add one sentence with the reason to
`docs/rozhodnuti.md` under the matching heading (in Czech, like the rest of the log; ask in the
pull request if you'd like a hand with the wording).
