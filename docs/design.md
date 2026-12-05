# Melodílna: design

What the tool is for, the rules every screen follows, and how it is built. Decisions that this
document leaves open are recorded, one sentence each with its reason, in
[rozhodnuti.md](rozhodnuti.md) (Czech).

## Who it is for

Melodílna is a terminal tool in Rust for Linux and macOS (14.2 and newer), started with `melo`.
It does two things: writing your own songs (side A) and practising guitar and voice (side B).

It was made for one person first, and that person sets the bar:

- They take singing and guitar lessons but don't know music theory. They can't read chord symbols
  or chord diagrams; they read guitar tablature.
- They write lyrics in English.
- They don't play and sing at the same time yet, so the tool plays the accompaniment and they
  sing over it.
- They read code and keep developing the tool, while still learning Rust.

The yardstick: a first sketch can be created and played without a single music term or chord
name.

## Principles

1. **The author writes the lyrics and melodies.** The tool doesn't generate finished lyrics or
   melodies and doesn't grade singing of songs. It only gives prompts, measures and keeps notes.
2. **No theory needed.** Everything can be chosen by listening. The tool uses everyday words and
   shows the technical term only as a small label.
3. **One sound engine** (`melodilna_core::audio::Engine`) serves every feature: loop, metronome,
   pitch detection, the voice pedal.
4. **Everything is files.** Songs in ChordPro, notes in Markdown, settings in TOML, logs in JSON
   Lines, recordings in WAV. Git keeps the versions. No database.
5. **Keyboard first, shell too.** Every feature can be run as a subcommand. A feature is built as
   a subcommand first and gets a screen afterwards, so it is usable and testable right away.
6. **Collecting and writing are separate from judging and fixing.**
7. **Every phase is usable on its own.** Nothing is added before its phase.

## No theory: rules for every screen and every text

- The everyday word first, the technical name small next to it: big "melancholic", small
  "mood · A minor"; big "medium", small "tempo · 92 BPM".
- Guitar chords appear only as six-line tablature (top line is the e string), never as chord
  diagrams. The chord name is just a label, and every chord can be played.
- Chords in lyrics are never typed. A key inserts the next chord of the section's progression at
  the cursor and plays it.
- A progression is chosen from ready-made progressions by mood and by ear. When you build your
  own, only chords that fit together are offered, easiest shapes first.
- The key is never chosen by name. The song moves up and down step by step until it is
  comfortable to sing.
- Tempo is tapped or chosen by word: slow, medium, fast. The time is four beats to a bar until you
  change it.
- A new song can be created and played without any setting: progression, tempo and time are
  preset.
- Every technical term that appears in the interface has a one-sentence explanation and a sound
  example under `?` (`melodilna_core::glossary`).
- Notation is English, as in tabs: strings e B G D A E, the note B (not H). Keys are words:
  "A minor", "C major" (Czech: "A moll", "C dur").
- Teaching theory is out of scope. The tool explains only the terms it uses itself.

## Identity: the cassette

Melodílna is a home four-track tape deck in the terminal, the place where demos get made. The
interface speaks the language of the cassette (the code keeps plain English names):

| Feature | In the interface |
| --- | --- |
| Writing | Side A |
| Practice | Side B |
| Library | The cassette cover with numbered songs |
| Capturing an idea | A note for the cover |
| Timer of the writing games | The tape counter, 000 to 999 |
| Recording | A red dot and REC |
| Playing and the loop | Rewind, play, stop buttons |
| Latency calibration | Head alignment |

**Colours.** The app paints its own black background.

| Role | Colour | Where |
| --- | --- | --- |
| Background | black, `#0D0C0A` | everywhere |
| Text and frames | cream, `#E8DFC8` | text, frames, the cover |
| Muted text | muted cream, `#A39C8A` | small labels, song numbers, key hints |
| Signal | red, `#D0342C` | only a running recording and errors |

Terminals with full colour get these values, others the nearest basic colours, `NO_COLOR` none.
The selected row and the active chord are reversed (cream background, black text). Red is never
decoration.

**Voice.** Short notes, as if written by hand on a cassette cover. Informal, no exclamation marks,
no emoji. The tape deck labels stay English capitals: REC, PLAY, STOP. Errors say plainly what
happened and what to do.

**Layout.** The cover with the songs at the top, the work in the middle, the tape deck bar at the
bottom, the key hints under the frame. Song statuses are stamps in square brackets. No rounded
frames and no retro styling beyond the cassette.

## Architecture

| Layer | Choice |
| --- | --- |
| Interface | ratatui and crossterm |
| Text editing | ratatui-textarea, for songs, games and capture |
| Sound | cpal, rtrb for passing data to the audio thread |
| Accompaniment | built-in synthesis without files (default), or a SoundFont through rustysynth |
| Files | serde, toml, hound |
| Commands | clap |

Two crates:

- `melodilna-core`: pure logic without system dependencies. Music (notes, chords, keys, shapes as
  tablature, shifting, capo), ChordPro (reading, writing, preview layout), progressions, synthesis
  and a sequencer that render into `f32` buffers, pitch detection, the data folder, writing games,
  the two interface languages.
- `melo`: the binary. Commands through clap, the ratatui interface, the sound device through cpal
  behind the `device` feature.

**Audio rules.**

- The audio callback never allocates, locks or calls anything blocking. Commands go to the engine
  through `rtrb`; large data (patterns) arrives boxed and the old one goes back on a "garbage"
  channel to be freed outside the audio thread. Synth voices are preallocated.
- The sample rate is never assumed; input and output may differ.
- Everything audible can be rendered to a buffer and to WAV without a device; tests work on
  rendered data.
- On Linux the default backend is ALSA, trying the devices `pipewire`, `pulse` and `default` in
  that order; native PipeWire is an optional feature. On macOS CoreAudio is used, and the
  terminal gets the microphone permission.
- `melo capture` must be fast: it never starts sound or the interface.

## Data on disk

Everything lives in one folder that git can version: `melodilna.toml` in the current directory
or a parent, then `MELODILNA_HOME`, then `~/melodilna`. `melo init [path]` creates it with a
`.gitignore`.

| What | Format | Where |
| --- | --- | --- |
| Song | ChordPro, status and tempo in the header | `pisne/<name>/pisen.cho` |
| Recordings (phase 2) | WAV | `pisne/<name>/nahravky/` |
| Ideas | Markdown, one file per month | `napady/` |
| Chord progressions | TOML | `postupy.toml` |
| Prompt packs for the games | text, one prompt per line | `hry/` |
| Practice log | JSON Lines | `cviceni/sezeni.jsonl` |
| Shared settings | TOML | `melodilna.toml` |
| Settings of this computer | TOML: sound devices, input channel, block size, the voice pedal | `mistni.toml` |
| SoundFont | SF2 | `zvuky/` |

A song file stays valid ChordPro that other programs open. Melodílna's own data goes into
directives starting with `x_`. A chord is written in square brackets before its syllable:
`[Am]Grey morning [F]light`. File names, keys and stored words are Czech in both interface
languages, so a folder works the same for everybody.

## What exists now

**Phase 1** — writing and practising without recording:

- Sound check (`melo sound`), with levels per input channel.
- Music logic: notes, chords and keys in English notation; a chord dictionary with shapes and
  difficulty; tablature; chords that fit a key, easiest first; shifting by a semitone with a capo
  suggestion; about ten progressions by mood; tempo words.
- Loop and metronome: progression, tempo, time, chord length, guitar or piano, metronome on or
  off, tapping, playing the whole form of a song by sections.
- Files and library: songs with statuses (sketch, in progress, done, shelved), the next step of
  each song, the count of finished sketches and a chosen rhythm; no points or badges. A practice
  log. An offer to commit when the folder is a git repository.
- Capture: ideas (line, title, theme) into the current month's file, one key from anywhere, a
  weekly review.
- Interface: side A and side B, help with the glossary, vim keys and arrows, working in ordinary
  terminals without the extended keyboard protocol. Only what works is shown.
- Songs: the built-in editor with chord highlighting, the chord key, preview with chords above the
  lyrics, sections and their order, a progression per section by mood, shifting with a capo hint,
  playing the whole form.
- Lyrics workshop: three games (senses, a letter you won't send, ten titles) with English prompts,
  a ten-minute default timer on the tape counter, a no-delete mode, marking strong lines, custom
  packs from `hry/`.
- Chords on side B: the dictionary, chords for a song, capo.

**First song guide** — eight steps from a blank page to a sketch: mood, position, theme, chorus,
chorus melody, verse, form, done. The state lives in the song (`x_pruvodce`), so the guide can be
paused and resumed; when it is done the song becomes "in progress" and counts as a finished
sketch. [guide.md](guide.md) is the same path to read.

**The voice pedal** — effects on the singing voice, live to the speakers, built ahead of the
phase order at the author's request, to replace a physical pedal. Eight effects, each documented
as used by The Beatles, Nine Inch Nails or Marilyn Manson ([effects.md](effects.md) has the
sources): radio, distortion, ring modulation, pulsing, rotating speaker, double, tape echo,
reverb. The dry voice stays on the sound card's monitor and the pedal adds only the effects;
`f` stomps from anywhere, a guard switches it off when the speakers howl.

**Echo** — playful voice exercises, built ahead of the phase order. Only generated notes, never
songs, lyrics or other people's melodies.

- Pitch detection with YIN (60 to 1100 Hz, with confidence), judged on the stable part of the
  note (no attack or release, median), octave-independent.
- `melo range` measures the comfortable range and saves it; the guide uses it in the position
  step.
- Four games: echo (a row of one to five notes sung back), lift (get to a note and hold it), find
  the note (it plays once, you find it by humming), seesaw (two notes taking turns, faster and
  faster).
- Feedback in words (low, on pitch, high); strictness loose, medium, strict. A round has ten
  tasks, the difficulty adapts, and the only number is the streak. Rounds go to the practice log.
- The tool always plays first and listens afterwards; no headphones needed.

## Later phases

Each phase opens only after songs are finished in the one before, so that building the tool never
replaces writing.

- **Phase 2** (after three finished sketches): recording over the loop, takes and demos, latency
  calibration per machine, melody-finding games (a skeleton from the chords, dice), a tuner, a
  chord-change trainer, riffs from pasted text tablature with a metronome, a diary and repertoire.
- **Phase 3** (after one song with a demo): the melody written from a recording as a curve above
  the lyrics, analyses and templates, cut-up, counting syllables and stresses with the CMUdict
  dictionary.
- **Phase 4** (after three finished songs): an editor that only comments on lyrics, importing
  notes from a phone.
- Ideas without a phase: rhythm patterns for the accompaniment, the computer keyboard as an
  instrument.

What this means already: the sound engine must handle input and output at once, the sequencer
must know the exact time of every event, and songs must be able to carry recordings and a written
melody.

## Out of scope

- Learning songs from recordings and grading the singing of songs.
- Generating lyrics, rhymes or finished melodies.
- Teaching music theory.
- Multitrack recording and mixing. Effects exist only as the voice pedal.
- Sheet music and a tablature editor; tablature is only displayed.
- Phone, web and graphical interfaces.
- Sharing, profiles, community, any network traffic while running.
- Drums and band arrangements beyond the metronome and one accompanying instrument.
