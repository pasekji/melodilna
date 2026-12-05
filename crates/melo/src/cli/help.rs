//! English names and help for the command line.
//!
//! The subcommands are defined once, in Czech, in `main.rs`. Every
//! subcommand and option also answers to an English name (`melo chords`,
//! `--key`). In English, the help and the error messages show the English
//! names and texts from the table below.

use clap::{Command, CommandFactory, FromArgMatches};
use melodilna_core::lang;
use std::ffi::OsString;

/// English name and help of one option or argument.
struct ArgText {
    /// The Czech name: the long option (`bez-metronomu`), or the field
    /// name in `main.rs` for positional arguments.
    id: &'static str,
    /// English long option name; `None` for positional arguments or
    /// options whose name is the same in both languages.
    alias: Option<&'static str>,
    help: &'static str,
    /// English placeholder in the usage line.
    value_name: Option<&'static str>,
}

/// English name and help of one subcommand.
struct CommandText {
    name: &'static str,
    /// English name; `None` when it is the same in both languages.
    alias: Option<&'static str>,
    about: &'static str,
    args: &'static [ArgText],
    subcommands: &'static [CommandText],
}

const fn arg(
    id: &'static str,
    alias: Option<&'static str>,
    value_name: Option<&'static str>,
    help: &'static str,
) -> ArgText {
    ArgText {
        id,
        alias,
        help,
        value_name,
    }
}

const fn positional(id: &'static str, value_name: &'static str, help: &'static str) -> ArgText {
    ArgText {
        id,
        alias: None,
        help,
        value_name: Some(value_name),
    }
}

const fn file_arg(id: &'static str, help: &'static str) -> ArgText {
    ArgText {
        id,
        alias: None,
        help,
        value_name: Some("FILE"),
    }
}

const SONG: &str = "Number or title of the song.";

const ABOUT: &str = "Melodílna: a workshop for songs and practice.";

const COMMANDS: &[CommandText] = &[
    CommandText {
        name: "zvuk",
        alias: Some("sound"),
        about: "Sound check: device, tone and microphone.",
        args: &[file_arg(
            "wav",
            "Save the tone to a WAV file instead of playing it (no device needed).",
        )],
        subcommands: &[],
    },
    CommandText {
        name: "akordy",
        alias: Some("chords"),
        about: "Chords as tablature: the whole dictionary, chosen chords or the chords of a key.",
        args: &[
            positional("akordy", "CHORDS", "Chords to show, for example: Am F C G"),
            arg(
                "tonina",
                Some("key"),
                Some("KEY"),
                "Show the chords that fit together in this key (for example Am).",
            ),
            arg(
                "kapo",
                Some("capo"),
                Some("FRET"),
                "Work out the shapes for a capo on this fret.",
            ),
            arg(
                "pisen",
                Some("song"),
                Some("SONG"),
                "Show the chords that fit a song (number or title).",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "postupy",
        alias: Some("progressions"),
        about: "Chord progressions by mood.",
        args: &[],
        subcommands: &[],
    },
    CommandText {
        name: "smycka",
        alias: Some("loop"),
        about: "Plays a chord loop with a metronome. Without options it plays the default progression at a medium tempo.",
        args: &[
            arg(
                "postup",
                Some("progression"),
                Some("PROGRESSION"),
                "Your own progression, for example \"Am F C G\".",
            ),
            arg(
                "nalada",
                Some("mood"),
                Some("MOOD"),
                "A progression by mood, for example melancholic (list: melo progressions).",
            ),
            arg(
                "tempo",
                None,
                Some("TEMPO"),
                "Tempo as a word (slow, medium, fast) or a number of BPM.",
            ),
            arg("takt", Some("beats"), Some("BEATS"), "Beats in a bar."),
            arg(
                "takty",
                Some("bars"),
                Some("BARS"),
                "How many bars one chord lasts.",
            ),
            arg(
                "nastroj",
                Some("instrument"),
                Some("INSTRUMENT"),
                "Instrument: guitar or piano.",
            ),
            arg(
                "bez-metronomu",
                Some("no-metronome"),
                None,
                "Play without the metronome.",
            ),
            arg(
                "kolikrat",
                Some("times"),
                Some("TIMES"),
                "How many times to play the loop (without it, until you press Enter).",
            ),
            file_arg("wav", "Save the loop to a WAV file instead of playing it."),
            arg(
                "pisen",
                Some("song"),
                Some("SONG"),
                "Play the whole form of a song (number or title), section by section.",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "tempo",
        alias: None,
        about: "Tap the tempo with the space bar.",
        args: &[],
        subcommands: &[],
    },
    CommandText {
        name: "init",
        alias: None,
        about: "Creates the Melodílna folder (default ~/melodilna or MELODILNA_HOME).",
        args: &[positional("cesta", "PATH", "Where to create the folder.")],
        subcommands: &[],
    },
    CommandText {
        name: "nova",
        alias: Some("new"),
        about: "Creates a new song with a preset progression, tempo and time.",
        args: &[
            positional("nazev", "TITLE", "Title of the song."),
            arg(
                "nalada",
                Some("mood"),
                Some("MOOD"),
                "Mood of the progression (list: melo progressions).",
            ),
            arg("tempo", None, Some("TEMPO"), "Tempo as a word or a number."),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "pisne",
        alias: Some("songs"),
        about: "The cover: songs by status, the next step and the rhythm.",
        args: &[],
        subcommands: &[],
    },
    CommandText {
        name: "stav",
        alias: Some("status"),
        about: "Changes the status of a song: sketch, in-progress, done, shelved.",
        args: &[
            positional("pisen", "SONG", SONG),
            positional("stav", "STATUS", "The new status."),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "nahled",
        alias: Some("preview"),
        about: "Shows the lyrics of a song with the chords above the words.",
        args: &[positional("pisen", "SONG", SONG)],
        subcommands: &[],
    },
    CommandText {
        name: "posun",
        alias: Some("shift"),
        about: "Shifts the whole song up or down (+1, -1, up, down).",
        args: &[
            positional("pisen", "SONG", SONG),
            positional("kroky", "STEPS", "By how many steps."),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "zachyt",
        alias: Some("capture"),
        about: "A note for the cover: quickly save an idea.",
        args: &[
            positional("text", "TEXT", "Text of the idea."),
            arg(
                "typ",
                Some("kind"),
                Some("KIND"),
                "Kind: line, title or theme.",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "napady",
        alias: Some("ideas"),
        about: "Ideas to review: list them, assign one to a song, discard one.",
        args: &[arg(
            "vse",
            Some("all"),
            None,
            "Show the assigned and discarded ones too.",
        )],
        subcommands: &[
            CommandText {
                name: "prirad",
                alias: Some("assign"),
                about: "Assign an idea to a song (writes it into the song's notes).",
                args: &[
                    positional("cislo", "NUMBER", "Number of the idea from the list."),
                    positional("pisen", "SONG", SONG),
                ],
                subcommands: &[],
            },
            CommandText {
                name: "zahod",
                alias: Some("discard"),
                about: "Discard an idea.",
                args: &[positional(
                    "cislo",
                    "NUMBER",
                    "Number of the idea from the list.",
                )],
                subcommands: &[],
            },
        ],
    },
    CommandText {
        name: "hra",
        alias: Some("game"),
        about: "Writing game: senses, letter, titles or your own pack from hry/.",
        args: &[
            positional("hra", "GAME", "Which game; without a name it lists them."),
            arg(
                "minuty",
                Some("minutes"),
                Some("MINUTES"),
                "Length of the game in minutes.",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "pruvodce",
        alias: Some("guide"),
        about: "First song guide: eight steps from a blank page to a sketch.",
        args: &[positional(
            "nazev",
            "TITLE",
            "Title of the song; without it, it offers an unfinished guide or asks.",
        )],
        subcommands: &[],
    },
    CommandText {
        name: "rozsah",
        alias: Some("range"),
        about: "Measures your comfortable voice range and saves it to melodilna.toml.",
        args: &[],
        subcommands: &[],
    },
    CommandText {
        name: "ozvena",
        alias: Some("echo"),
        about: "Echo: playful exercises in hitting notes with your voice (opens side B).",
        args: &[
            arg(
                "hra",
                Some("game"),
                Some("GAME"),
                "Game: echo, lift, find, seesaw. With it the round starts right away.",
            ),
            arg(
                "prisnost",
                Some("strictness"),
                Some("STRICTNESS"),
                "Strictness: loose, medium, strict.",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "sekce",
        alias: Some("sections"),
        about: "Sections of a song: list, move, progression by mood, add, remove.",
        args: &[
            positional("pisen", "SONG", SONG),
            arg(
                "presun",
                Some("move"),
                Some("NUMBER"),
                "Move the section with this number...",
            ),
            arg("na", Some("to"), Some("PLACE"), "...to this place."),
            arg(
                "postup",
                Some("progression"),
                Some("NUMBER"),
                "Give the section with this number a progression by --mood.",
            ),
            arg(
                "nalada",
                Some("mood"),
                Some("MOOD"),
                "Mood of the progression for --progression.",
            ),
            arg(
                "pridat",
                Some("add"),
                Some("SECTION"),
                "Add a section at the end: intro, verse, chorus, bridge, outro.",
            ),
            arg(
                "odebrat",
                Some("remove"),
                Some("NUMBER"),
                "Remove the section with this number.",
            ),
            arg(
                "opakovat",
                Some("repeat"),
                Some("NUMBER"),
                "Set the length of the section with this number...",
            ),
            arg(
                "krat",
                Some("passes"),
                Some("PASSES"),
                "...to this many passes of its progression (the default is one pass per line of lyrics).",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "pedal",
        alias: None,
        about: "The voice pedal: effects on your singing, live to the speakers or on a recording to WAV.",
        args: &[
            arg(
                "efekty",
                Some("effects"),
                Some("EFFECTS"),
                "Effects instead of the saved ones, like reverb=hall,echo (radio, distortion, ring, tremolo, leslie, double, echo, reverb).",
            ),
            arg(
                "soubor",
                Some("file"),
                Some("FILE"),
                "A recording (WAV) to put the effects on.",
            ),
            file_arg("wav", "Where to save the result (WAV)."),
            arg(
                "tempo",
                None,
                Some("TEMPO"),
                "Tempo for the echo on the beat: a word (slow, medium, fast) or a number of BPM.",
            ),
            arg(
                "suchy",
                Some("dry"),
                None,
                "Play the dry voice too (headphones, or the sound card's monitor turned to playback).",
            ),
        ],
        subcommands: &[],
    },
    CommandText {
        name: "jazyk",
        alias: Some("language"),
        about: "Interface language: shows it, or sets cs or en.",
        args: &[positional(
            "jazyk",
            "LANGUAGE",
            "cs or en; without it, shows the current language.",
        )],
        subcommands: &[],
    },
];

/// Which names the command line uses.
#[derive(Clone, Copy, PartialEq)]
enum Names {
    /// Czech names; the English ones work too.
    Czech,
    /// English names and help; the Czech names work too.
    English,
}

/// Reads the command line. In English the arguments are checked first
/// against the English command, so `--help` and mistakes speak English;
/// then they are read with the Czech one, which `main.rs` defines.
pub fn parse() -> crate::Cli {
    parse_from(std::env::args_os())
}

fn parse_from(args: impl IntoIterator<Item = OsString>) -> crate::Cli {
    let args: Vec<OsString> = args.into_iter().collect();
    if lang::is_en()
        && let Err(e) = english_command().try_get_matches_from(&args)
    {
        e.exit();
    }
    let matches = czech_command().get_matches_from(args);
    crate::Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
}

/// The command line with Czech names; English names work as aliases.
pub fn czech_command() -> Command {
    apply(crate::Cli::command(), COMMANDS, Names::Czech)
}

/// The command line with English names and help; Czech names work as
/// aliases.
pub fn english_command() -> Command {
    apply(crate::Cli::command().about(ABOUT), COMMANDS, Names::English)
}

fn apply(mut command: Command, texts: &'static [CommandText], names: Names) -> Command {
    for text in texts {
        command = command.mut_subcommand(text.name, |sub| {
            let mut sub = match (text.alias, names) {
                (Some(english), Names::English) => sub.name(english).alias(text.name),
                (Some(english), Names::Czech) => sub.alias(english),
                (None, _) => sub,
            };
            if names == Names::English {
                sub = sub.about(text.about);
            }
            for arg in text.args {
                // Clap ids are the field names: `bez-metronomu` is `bez_metronomu`.
                sub = sub.mut_arg(arg.id.replace('-', "_"), |a| {
                    let mut a = match (arg.alias, names) {
                        (Some(english), Names::English) => a.long(english).alias(arg.id),
                        (Some(english), Names::Czech) => a.alias(english),
                        (None, _) => a,
                    };
                    if names == Names::English {
                        a = a.help(arg.help);
                        if let Some(name) = arg.value_name {
                            a = a.value_name(name);
                        }
                    }
                    a
                });
            }
            apply(sub, text.subcommands, names)
        });
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use melodilna_core::lang::{Lang, set_for_thread};

    fn parse(args: &[&str]) -> crate::Cli {
        parse_from(args.iter().map(OsString::from))
    }

    #[test]
    fn table_matches_the_commands() {
        // mut_subcommand and mut_arg panic on unknown names.
        czech_command().debug_assert();
        english_command().debug_assert();
    }

    #[test]
    fn czech_names_work_in_english() {
        set_for_thread(Some(Lang::En));
        let cli = parse(&["melo", "smycka", "--bez-metronomu"]);
        assert!(matches!(
            cli.command,
            Some(crate::Command::Smycka {
                bez_metronomu: true,
                ..
            })
        ));
        let cli = parse(&["melo", "loop", "--no-metronome"]);
        assert!(matches!(
            cli.command,
            Some(crate::Command::Smycka {
                bez_metronomu: true,
                ..
            })
        ));
        set_for_thread(None);
    }

    #[test]
    fn english_names_work_in_both_languages() {
        for lang in [Lang::Cs, Lang::En] {
            set_for_thread(Some(lang));
            let cli = parse(&["melo", "chords", "--key", "Am", "--capo", "2"]);
            match cli.command {
                Some(crate::Command::Akordy { tonina, kapo, .. }) => {
                    assert_eq!(tonina.as_deref(), Some("Am"));
                    assert_eq!(kapo, Some(2));
                }
                _ => panic!("chords did not parse"),
            }
            let cli = parse(&["melo", "ideas", "discard", "3"]);
            assert!(matches!(
                cli.command,
                Some(crate::Command::Napady {
                    akce: Some(crate::IdeasCommand::Zahod { cislo: 3 }),
                    ..
                })
            ));
        }
        set_for_thread(None);
    }

    #[test]
    fn help_follows_the_language() {
        let english = english_command().render_long_help().to_string();
        assert!(english.contains("a workshop for songs"), "{english}");
        assert!(
            english.contains("progressions  Chord progressions by mood"),
            "{english}"
        );
        let czech = czech_command().render_long_help().to_string();
        assert!(
            czech.contains("postupy   Postupy akordů podle nálady"),
            "{czech}"
        );
        assert!(!czech.contains("progressions"), "{czech}");
    }
}
