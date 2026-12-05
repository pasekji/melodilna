<p align="center">
  <img src="assets/banner.jpg" alt="A worn cassette with Melodílna written on its label, its tape unspooling into a scribbled pitch line" width="100%">
</p>

<p align="center">
  <a href="https://github.com/pasekji/melodilna/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/pasekji/melodilna/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-E8DFC8?labelColor=0D0C0A"></a>
  <img alt="Rust 1.88 or newer" src="https://img.shields.io/badge/rust-1.88%2B-E8DFC8?labelColor=0D0C0A">
  <img alt="Linux and macOS" src="https://img.shields.io/badge/runs%20on-Linux%20%C2%B7%20macOS-E8DFC8?labelColor=0D0C0A">
</p>

<p align="center"><b>English</b> · <a href="README.cs.md">Čeština</a></p>

# Melodílna

A home four-track tape deck in your terminal. Side A is for writing your own songs, side B for
practising guitar and voice. You start it with `melo`; it runs on Linux and macOS (14.2 and newer)
and speaks English or Czech.

Melodílna never writes for you. It gives you prompts, plays the accompaniment, measures and keeps
notes. You don't need music theory or chord names: you pick a progression by its mood and by ear,
move the key up and down until it is comfortable to sing, and set the tempo with a word or by
tapping it. Chords only ever appear as guitar tablature.

<table>
  <tr>
    <td><img src="assets/screenshots/cover-en.svg" alt="The cover: three songs with their status, the chord loop of the selected one and the tape deck bar"></td>
    <td><img src="assets/screenshots/song-en.svg" alt="A song: lyrics with chords above the words, the form of the song and the progression of the section"></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/loop-en.svg" alt="Side B, loop: mood, tempo, bar, instrument and the four chords as tablature"></td>
    <td><img src="assets/screenshots/echo-en.svg" alt="Side B, Echo: a live pitch line between low and high, with the word on pitch"></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/pedal-en.svg" alt="Side B, the pedal: eight voice effects with their variant and amount, tape echo and reverb switched on"></td>
    <td><img src="assets/screenshots/guide-en.svg" alt="The first song guide: three moods to listen to"></td>
  </tr>
</table>

## What's inside

**Side A: write**

- **The cover.** Songs on a numbered cassette cover with a status stamp (sketch, in progress,
  done, shelved), the next step for each song and a gentle writing rhythm ("one a week").
- **First song guide.** Eight steps from a blank page to a sketch you can sing: mood, position,
  theme, chorus, melody, verse, form, done. It can be paused and resumed. Also as a
  [written guide](docs/guide.md).
- **Songs as ChordPro.** Lyrics with chords above the words; `ctrl+g` drops the next chord of the
  section's progression at the cursor and plays it. Sections, form, length, a progression per
  section, shifting the whole song up or down with a capo hint.
- **Lyrics workshop.** Timed writing games (senses, a letter you won't send, ten titles, your own
  prompt packs), with an optional no-delete mode. Strong lines go to the cover or straight into a
  song.
- **Notes for the cover.** `melo capture "a line"` saves an idea right away, without starting
  the sound or the interface; the weekly review assigns ideas to songs or throws them away.

**Side B: practise**

- **Loop.** A chord loop with a metronome: progressions by mood, tempo by word or tapping, guitar
  or piano, built-in synthesis or any SoundFont.
- **Chords.** Every chord as six-line tablature, easiest first, the chords that fit a key or a
  song, capo shapes worked out for you. Every chord can be played.
- **Echo.** Playful pitch-matching on notes the tool makes up, only within your measured range:
  sing a row back, hold a note, find a note by humming, follow a seesaw that gets faster. The
  feedback is a word (low, on pitch, high); the only number is your streak. It always plays first
  and listens afterwards, so you don't need headphones.
- **The pedal.** Effects on your voice, live to the speakers, switched on and off with one key
  like a footswitch: reverb, tape echo, double tracking, a rotating speaker, pulsing, ring
  modulation, distortion and a CB radio. Each is one that The Beatles, Nine Inch Nails or
  Marilyn Manson are documented to have used; [docs/effects.md](docs/effects.md) lists the
  sources. The dry voice stays on the sound card's monitor, the pedal adds the effects, and a
  guard switches it off when the speakers start to howl.

Every term the interface uses has a one-sentence explanation and a sound example under `?`.

## Install

You need Rust 1.88 or newer (`rustup update stable`). The Rust packaged by Debian and its
derivatives (MX, AV Linux) is too old for this; install it with [rustup](https://rustup.rs).

Linux (Debian, Ubuntu):

```sh
sudo apt-get install libasound2-dev pkg-config
cargo install --git https://github.com/pasekji/melodilna melo
```

macOS:

```sh
cargo install --git https://github.com/pasekji/melodilna melo
```

From a clone, `cargo install --path crates/melo` does the same. Ready-made binaries for Linux and
macOS are attached to each [release](https://github.com/pasekji/melodilna/releases).

Without a sound device (a server, a container) build with `--no-default-features`; everything you
can hear can then be saved to WAV with `--wav`. On Linux you can use native PipeWire instead of
ALSA with `--features pipewire` (needs `libpipewire-0.3-dev` and `clang` as well).

## First steps

```sh
melo sound                  # finds the device, plays a tone, listens to the microphone for three seconds
melo init                   # creates the data folder ~/melodilna (or melo init ~/elsewhere)
melo loop                   # plays the default loop at a medium tempo, Enter stops it
melo new "grey morning"     # a new song with a preset progression, tempo and time
melo                        # opens the interface
```

Not sure how to actually write a song? `melo guide` (or `p` on the cover) walks you through your
first one.

In the interface: `enter` opens a song, `space` plays it, `e` starts writing and `ctrl+g` inserts
the next chord. `?` shows every key and explains every term.

A user manual in Czech (A5 PDF: setup with a sound card, every screen, the pedal, a quick
reference card) is attached to each release; its source is
[docs/prirucka/prirucka.typ](docs/prirucka/prirucka.typ).

## Language

The interface speaks English or Czech. It picks, in this order: the `MELO_LANG` variable,
`[rozhrani] jazyk` in `melodilna.toml`, the system locale (a Czech locale gives Czech), otherwise
English. Switch it with `l` in the help (`?`) or with `melo language cs` / `melo language en`; the
choice is saved in `melodilna.toml`.

Every subcommand and option has an English and a Czech name (`melo chords --key Am` is the same
as `melo akordy --tonina Am`). File names, settings keys and the words stored in song files stay
Czech in both languages, so one data folder works the same for everybody.

## The data folder

Everything is plain files in one folder that git can version. Melodílna looks for
`melodilna.toml` in the current directory and its parents, then in `MELODILNA_HOME`, and finally
uses `~/melodilna`.

| What | Where |
| --- | --- |
| Song (ChordPro) | `pisne/<name>/pisen.cho` |
| Notes for a song | `pisne/<name>/poznamky.md` |
| Ideas, one file per month | `napady/2026-10.md` |
| Writing from the games | `napady/dilna/` |
| Chord progressions by mood | `postupy.toml` |
| Prompt packs for the games | `hry/*.txt` |
| Practice log | `cviceni/sezeni.jsonl` |
| Shared settings | `melodilna.toml` |
| Settings of this computer (sound devices, the pedal) | `mistni.toml` |
| SoundFont | `zvuky/*.sf2` |

Song files are valid ChordPro that other programs can open. Melodílna's own data lives in
directives starting with `x_` (`{x_stav: skica}`, `{x_postup: Am F C G}`). Hand-edited files are
read and written back unchanged wherever the program doesn't touch them.

`melo init` writes a `.gitignore` (recordings, `zvuky/`, `mistni.toml`). When the folder is a git
repository, the interface offers a commit when you leave. Nothing is forced.

## Sound

The built-in sound (a plucked string and a piano) needs no files. For another sound, put a
SoundFont (`.sf2`, for example a General MIDI one) into the `zvuky/` folder; the first file in
alphabetical order is used. `zvuk = "vestaveny"` in `melodilna.toml` switches back to the built-in
sound.

`melo sound` lists the devices and says which one it uses. On Linux it tries `pipewire`, `pulse`
and `default` in that order. Pick another device in `mistni.toml`:

```toml
[zvuk]
vystup = "pulse"   # output
vstup = "pulse"    # input
```

With PipeWire, the `pipewire` device plays to the system's default sink; `melo sound` tells you
which one that is. If it isn't your sound card, choose it in `pavucontrol` or with
`wpctl set-default <id>` (ids from `wpctl status`).

**Interfaces with two inputs.** A card like the PreSonus AudioBox GO sends both inputs as two
channels (1 = Mic/Line, 2 = Inst). Melodílna takes the microphone from one channel, the first by
default. `melo sound` shows the level of each channel and marks the microphone; if it is elsewhere,
set `vstup_kanal = 2` under `[zvuk]` in `mistni.toml`. Plug a dynamic microphone in with an XLR
cable: a jack in the combo socket goes to the line input and sounds weak. Without headphones, turn
the Mix knob towards playback so your voice from the speakers doesn't come back into the mic.

**The pedal's delay** depends on the block size of the sound streams. `blok = 128` under
`[zvuk]` in `mistni.toml` brought it from about 50 ms down to about 20 ms in testing; if it
crackles, make it bigger. [docs/effects.md](docs/effects.md) has the details.

**macOS** gives the microphone permission to the terminal. If `melo sound` reports a silent
signal, allow it in System Settings → Privacy & Security → Microphone and restart the terminal.

## Commands

Every feature also runs from the shell. `melo <command> --help` lists all options.

| Command | Czech name | What it does |
| --- | --- | --- |
| `melo` | | the interface (side A write, side B practise, `tab` switches) |
| `melo sound [--wav file]` | `zvuk` | sound check |
| `melo init [path]` | `init` | creates the data folder |
| `melo new "title" [--mood X] [--tempo Y]` | `nova` | new song |
| `melo guide [title]` | `pruvodce` | first song guide (eight steps, can be paused) |
| `melo songs` | `pisne` | the cover: songs by status, next step, rhythm |
| `melo status <song> <status>` | `stav` | sketch, in-progress, done, shelved |
| `melo preview <song>` | `nahled` | lyrics with chords above the words |
| `melo shift <song> +1` | `posun` | moves a song up or down, suggests a capo |
| `melo sections <song> [...]` | `sekce` | form: move, progression by mood, length, add and remove sections |
| `melo loop [--mood X] [--tempo Y] [--song Z] [--wav file]` | `smycka` | a loop or the whole form of a song |
| `melo tempo` | `tempo` | tap the tempo with the space bar |
| `melo progressions` | `postupy` | progressions by mood |
| `melo chords [chords] [--key X] [--song Y] [--capo N]` | `akordy` | chords as tablature |
| `melo range` | `rozsah` | measures your comfortable voice range and saves it |
| `melo echo [--game echo\|lift\|find\|seesaw] [--strictness loose\|medium\|strict]` | `ozvena` | Echo: pitch-matching with your voice |
| `melo capture "text" [--kind title]` | `zachyt` | a note for the cover (an idea) |
| `melo ideas [assign N song \| discard N]` | `napady` | the weekly review of ideas |
| `melo game [senses \| letter \| titles]` | `hra` | a writing game in the shell |
| `melo pedal [--effects reverb=hall,echo] [--file voice.wav --wav out.wav]` | `pedal` | the voice pedal, live or on a recording |
| `melo language [cs \| en]` | `jazyk` | shows or sets the interface language |

A song can be given by its number on the cover, its title or its folder name.

## Keys

Everywhere except while writing: `tab` other side, `?` help and terms, `ctrl+o` or `z` a note for
the cover, `space` play and stop, `0` rewind, `q` quit. Move with `j k` or the arrows. `ctrl+o`
works while writing too.

- **Cover:** `enter` open a song, `n` new song, `p` first song guide, `s` status, `r` review notes,
  `d` lyrics workshop.
- **Guide:** `→` next, `←` back, `x` skip a step, `esc` quit (the progress is saved in the song).
- **Song:** `e` write (`ctrl+g` inserts a chord, `esc` done), `p` progression for the section,
  `+ -` up and down, `< >` section length, `J K` move a section, `a` add a section, `t` tap tempo,
  `r` tempo by word, `b` beats in a bar, `s` status.
- **Lyrics workshop:** `enter` start a game, `m` no deleting, `+ -` minutes; afterwards `space`
  marks a line, `c` sends the marked lines to the cover, `p` to the end of a song.
- **Side B:** `1` loop, `2` chords, `3` Echo. Loop: `← →` mood, `t` tap, `r` tempo, `b` bar,
  `d` chord length, `i` instrument, `m` metronome. Chords: `p` dictionary or chords for a song,
  `+ -` capo, `space` play. Echo: `enter` next, `space` play again, `x` skip, `esc` end the round.
  Pedal (`4`): `enter` an effect on or off, `← →` variant, `+ -` amount, `space` the loop.
- **Everywhere:** `f` steps on the pedal and off it.
- **Help:** `l` switches the language.

`NO_COLOR` turns the colours off; selection is then shown by reversed text.

## How it grows

Melodílna grows in phases, and each one is usable on its own. The next phase opens only after
you've finished songs in the current one, so building the tool never replaces writing:

- **Now:** writing, the first song guide, loop and chords, Echo, the voice pedal.
- **After three finished sketches:** recording over the loop, takes and demos, latency
  calibration, melody-finding games, a tuner, chord-change trainer, riffs from text tabs, a diary.
- **After a song with a demo:** the melody drawn from a recording above the lyrics, syllable and
  stress counting.
- **After three finished songs:** an editor that comments on lyrics without writing them, notes
  imported from a phone.

The design and its rules are in [docs/design.md](docs/design.md); every decision the design left
open is recorded, with its reason, in [docs/rozhodnuti.md](docs/rozhodnuti.md) (Czech).

## Development

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The workspace has two crates: `melodilna-core` (pure logic: music, ChordPro, progressions,
synthesis and a sequencer that render into buffers, the data folder, games, languages) and `melo`
(the commands, the ratatui interface, and the sound device through cpal behind the `device`
feature). Everything audible renders to a buffer, so the tests never need a sound card.

Screens are tested with snapshots (`crates/melo/src/tui/snapshots/`); after a change of the look,
accept them with `INSTA_UPDATE=always cargo test` and check `git diff`. The screenshots above are
generated by `cargo test -p melo -- --ignored screenshots`.

The manual is typeset with [Typst](https://typst.app) 0.14 and the bundled IBM Plex fonts:

```sh
typst compile --root . --font-path docs/prirucka/fonts docs/prirucka/prirucka.typ
```

Contributions are welcome; [CONTRIBUTING.md](CONTRIBUTING.md) has the house rules.

## License

[MIT](LICENSE). The IBM Plex fonts in `docs/prirucka/fonts/` are under the
[SIL Open Font License 1.1](docs/prirucka/fonts/OFL.txt).
