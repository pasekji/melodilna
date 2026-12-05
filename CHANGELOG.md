# Changelog

All notable changes are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[semantic versioning](https://semver.org/).

## [0.1.0] - unreleased

The first public version.

### Side A: write

- The cover: songs by status with a next step for each and a writing rhythm.
- Songs as ChordPro with chords above the words, a chord key that inserts and plays the next chord,
  sections and form, a progression per section by mood, shifting up and down with a capo hint,
  playing the whole form.
- First song guide: eight steps from a blank page to a sketch, can be paused and resumed.
- Lyrics workshop: senses, a letter you won't send, ten titles and custom prompt packs, with a
  no-delete mode.
- Notes for the cover and a weekly review of ideas.

### Side B: practise

- Chord loop with a metronome, built-in synthesis or a SoundFont.
- Chords as tablature: the dictionary, chords for a key or a song, capo shapes.
- Echo: pitch-matching games within the measured voice range, no headphones needed.
- The voice pedal: eight effects on the singing voice, live to the speakers or on a recording
  (`melo pedal`), each documented as used by The Beatles, Nine Inch Nails or Marilyn Manson.
  `f` stomps from anywhere, a guard switches it off when the speakers howl.

### Everywhere

- Czech and English interface: `MELO_LANG`, `[rozhrani] jazyk`, the system locale; `l` in the
  help or `melo language` switches it. English names for every subcommand and option.
- One input channel for the microphone (`vstup_kanal`) and levels per channel in `melo sound`, for
  interfaces like the PreSonus AudioBox GO.
- A block size for the sound streams (`blok` in `mistni.toml`) for a shorter delay.
- `NO_COLOR` support.
- A user manual in Czech, typeset with Typst (`docs/prirucka/`) and attached to each release
  as a PDF.
- Automatic commits in the data folder only touch that folder.
