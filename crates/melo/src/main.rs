//! `melo`: the Melodílna command line and terminal interface.

#[macro_use]
extern crate melodilna_core;

mod cli;
#[cfg(feature = "device")]
mod device;
mod git;
mod mic;
mod pedal;
mod player;
mod tui;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Melodílna: dílna na písně a cvičení.
#[derive(Parser)]
#[command(name = "melo", version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum IdeasCommand {
    /// Přiřaď nápad k písni (zapíše ho do jejích poznámek).
    Prirad {
        /// Číslo nápadu ze seznamu.
        cislo: usize,
        /// Číslo nebo název písně.
        pisen: String,
    },
    /// Zahoď nápad.
    Zahod {
        /// Číslo nápadu ze seznamu.
        cislo: usize,
    },
}

#[derive(Subcommand)]
enum Command {
    /// Zvukový test: zařízení, tón a mikrofon.
    Zvuk {
        /// Místo přehrání ulož tón do souboru WAV (bez zařízení).
        #[arg(long, value_name = "SOUBOR")]
        wav: Option<PathBuf>,
    },
    /// Akordy jako tabulatura: celý slovník, vybrané akordy nebo akordy tóniny.
    Akordy {
        /// Akordy k zobrazení, třeba: Am F C G
        akordy: Vec<String>,
        /// Ukaž akordy, které k sobě sedí v této tónině (třeba Am).
        #[arg(long)]
        tonina: Option<String>,
        /// Přepočítej hmaty pro kapodastr na tomto pražci.
        #[arg(long)]
        kapo: Option<u8>,
        /// Ukaž akordy, které sedí k písni (číslo nebo název).
        #[arg(long, conflicts_with = "tonina")]
        pisen: Option<String>,
    },
    /// Postupy akordů podle nálady.
    Postupy,
    /// Přehraje smyčku akordů s metronomem. Bez voleb hraje výchozí postup ve středním tempu.
    Smycka {
        /// Vlastní postup, třeba "Am F C G".
        #[arg(long)]
        postup: Option<String>,
        /// Postup podle nálady, třeba melancholicka (seznam: melo postupy).
        #[arg(long)]
        nalada: Option<String>,
        /// Tempo slovem (pomalu, stredne, rychle) nebo číslem BPM.
        #[arg(long)]
        tempo: Option<String>,
        /// Počet dob v taktu.
        #[arg(long)]
        takt: Option<u32>,
        /// Kolik taktů trvá jeden akord.
        #[arg(long)]
        takty: Option<u32>,
        /// Nástroj: kytara nebo piano.
        #[arg(long)]
        nastroj: Option<String>,
        /// Hraj bez metronomu.
        #[arg(long)]
        bez_metronomu: bool,
        /// Kolikrát smyčku přehrát (bez volby hraje do stisku Enter).
        #[arg(long)]
        kolikrat: Option<u32>,
        /// Místo přehrání ulož smyčku do souboru WAV.
        #[arg(long, value_name = "SOUBOR")]
        wav: Option<PathBuf>,
        /// Přehraj celou formu písně (číslo nebo název) po sekcích.
        #[arg(long, conflicts_with_all = ["postup", "nalada"])]
        pisen: Option<String>,
    },
    /// Naťukej tempo mezerníkem.
    Tempo,
    /// Založí složku Melodílny (výchozí ~/melodilna nebo MELODILNA_HOME).
    Init {
        /// Kam složku založit.
        cesta: Option<PathBuf>,
    },
    /// Založí novou píseň s předvoleným postupem, tempem a taktem.
    Nova {
        /// Název písně.
        nazev: String,
        /// Nálada postupu (seznam: melo postupy).
        #[arg(long)]
        nalada: Option<String>,
        /// Tempo slovem nebo číslem.
        #[arg(long)]
        tempo: Option<String>,
    },
    /// Obal: písně podle stavu, další krok a rytmus.
    Pisne,
    /// Změní stav písně: skica, rozestaveno, hotovo, odlozeno.
    Stav {
        /// Číslo nebo název písně.
        pisen: String,
        stav: String,
    },
    /// Ukáže text písně s akordy nad slovy.
    Nahled {
        /// Číslo nebo název písně.
        pisen: String,
    },
    /// Posune celou píseň výš nebo níž (+1, -1, vys, niz).
    Posun {
        /// Číslo nebo název písně.
        pisen: String,
        /// O kolik kroků.
        #[arg(allow_hyphen_values = true)]
        kroky: String,
    },
    /// Poznámka na obal: rychle ulož nápad.
    Zachyt {
        /// Text nápadu.
        #[arg(required = true)]
        text: Vec<String>,
        /// Typ: radek, nazev nebo tema.
        #[arg(long, short)]
        typ: Option<String>,
    },
    /// Nápady k projití: seznam, přiřazení k písni, zahození.
    Napady {
        #[command(subcommand)]
        akce: Option<IdeasCommand>,
        /// Ukaž i přiřazené a zahozené.
        #[arg(long)]
        vse: bool,
    },
    /// Psací hra: smysly, dopis, nazvy nebo vlastní balíček z hry/.
    Hra {
        /// Která hra; bez názvu vypíše seznam.
        hra: Option<String>,
        /// Délka hry v minutách.
        #[arg(long)]
        minuty: Option<u32>,
    },
    /// Průvodce první písní: osm kroků od prázdné stránky ke skice.
    Pruvodce {
        /// Název písně; bez něj nabídne rozdělaný průvodce nebo se zeptá.
        nazev: Option<String>,
    },
    /// Změří pohodlný rozsah hlasu a uloží ho do melodilna.toml.
    Rozsah,
    /// Ozvěna: hravá cvičení trefování tónů hlasem (otevře stranu B).
    Ozvena {
        /// Hra: ozvena, vytah, najdi, stridacka. S ní začne kolo hned.
        #[arg(long)]
        hra: Option<String>,
        /// Přísnost: volna, stredni, prisna.
        #[arg(long)]
        prisnost: Option<String>,
    },
    /// Pedál: efekty na zpěv živě do beden, nebo na nahrávku do WAV.
    Pedal {
        /// Efekty místo uložených, třeba dozvuk=sal,echo (vysilacka, zkresleni, kruh, tremolo, leslie, zdvojeni, echo, dozvuk).
        #[arg(long)]
        efekty: Option<String>,
        /// Nahrávka (WAV), na kterou efekty dát.
        #[arg(long)]
        soubor: Option<PathBuf>,
        /// Kam výsledek uložit (WAV).
        #[arg(long)]
        wav: Option<PathBuf>,
        /// Tempo pro echo v rytmu: slovem (pomalu, středně, rychle) nebo číslem BPM.
        #[arg(long)]
        tempo: Option<String>,
        /// Hrát i suchý hlas (sluchátka, nebo přímý odposlech zvukovky stažený k přehrávání).
        #[arg(long)]
        suchy: bool,
    },
    /// Jazyk rozhraní: ukáže ho, nebo nastaví cs či en.
    Jazyk {
        /// cs nebo en; bez něj ukáže současný jazyk.
        jazyk: Option<String>,
    },
    /// Sekce písně: seznam, přesun, postup podle nálady, přidání, odebrání.
    Sekce {
        /// Číslo nebo název písně.
        pisen: String,
        /// Přesuň sekci s tímto číslem...
        #[arg(long, requires = "na")]
        presun: Option<usize>,
        /// ...na toto místo.
        #[arg(long)]
        na: Option<usize>,
        /// Dej sekci s tímto číslem postup podle --nalada.
        #[arg(long, requires = "nalada")]
        postup: Option<usize>,
        /// Nálada postupu pro --postup.
        #[arg(long)]
        nalada: Option<String>,
        /// Přidej sekci na konec: intro, sloka, refren, bridge, outro.
        #[arg(long)]
        pridat: Option<String>,
        /// Odeber sekci s tímto číslem.
        #[arg(long)]
        odebrat: Option<usize>,
        /// Nastav délku sekce s tímto číslem...
        #[arg(long, requires = "krat")]
        opakovat: Option<usize>,
        /// ...na tolik projetí jejího postupu (výchozí je jedno projetí na řádek textu).
        #[arg(long, requires = "opakovat")]
        krat: Option<u32>,
    },
}

/// `melo ozvena`: checks the options and opens the interface on Ozvěna.
fn run_echo(game: Option<&str>, strictness: Option<&str>) -> anyhow::Result<()> {
    use melodilna_core::echo::{Game, Strictness};
    let game = match game {
        Some(text) => Some(Game::parse(text).ok_or_else(|| {
            anyhow::anyhow!(
                "{}",
                trf!(
                    "Hru „{text}“ neznám. Zvol ozvena, vytah, najdi nebo stridacka.",
                    "I don't know the game “{text}”. Choose echo, lift, find or seesaw."
                )
            )
        })?),
        None => None,
    };
    let strictness = match strictness {
        Some(text) => Some(Strictness::parse(text).ok_or_else(|| {
            anyhow::anyhow!(
                "{}",
                trf!(
                    "Přísnost „{text}“ neznám. Zvol volna, stredni nebo prisna.",
                    "I don't know the strictness “{text}”. Choose loose, medium or strict."
                )
            )
        })?),
        None => None,
    };
    tui::run_from(tui::Start::Echo { game, strictness })
}

fn main() {
    melodilna_core::lang::set(cli::startup_language());
    let cli = cli::help::parse();
    let result = match cli.command {
        Some(Command::Zvuk { wav }) => cli::zvuk::run(wav.as_deref()),
        Some(Command::Akordy {
            akordy,
            tonina,
            kapo,
            pisen,
        }) => cli::akordy::run(&cli::akordy::Options {
            names: akordy,
            key: tonina,
            capo: kapo,
            song: pisen,
        }),
        Some(Command::Postupy) => cli::postupy::run(),
        Some(Command::Smycka {
            postup,
            nalada,
            tempo,
            takt,
            takty,
            nastroj,
            bez_metronomu,
            kolikrat,
            wav,
            pisen,
        }) => cli::smycka::run(&cli::smycka::Options {
            chords: postup,
            mood: nalada,
            tempo,
            beats_per_bar: takt,
            bars_per_chord: takty,
            instrument: nastroj,
            no_metronome: bez_metronomu,
            wav,
            times: kolikrat,
            song: pisen,
        }),
        Some(Command::Tempo) => cli::tempo::run(),
        Some(Command::Init { cesta }) => cli::pisne::init(cesta),
        Some(Command::Nova {
            nazev,
            nalada,
            tempo,
        }) => cli::pisne::nova(&nazev, nalada.as_deref(), tempo.as_deref()),
        Some(Command::Pisne) => cli::pisne::pisne(),
        Some(Command::Rozsah) => cli::rozsah::run(),
        Some(Command::Jazyk { jazyk }) => cli::jazyk::run(jazyk.as_deref()),
        Some(Command::Pedal {
            efekty,
            soubor,
            wav,
            tempo,
            suchy,
        }) => cli::pedal::run(&cli::pedal::Options {
            efekty,
            soubor,
            wav,
            tempo,
            suchy,
        }),
        Some(Command::Ozvena { hra, prisnost }) => run_echo(hra.as_deref(), prisnost.as_deref()),
        Some(Command::Pruvodce { nazev }) => tui::run_from(tui::Start::Guide(nazev)),
        Some(Command::Hra { hra, minuty }) => cli::hra::run(hra.as_deref(), minuty),
        Some(Command::Zachyt { text, typ }) => cli::napady::zachyt(&text, typ.as_deref()),
        Some(Command::Napady { akce, vse }) => cli::napady::napady(match akce {
            None => cli::napady::Action::List { all: vse },
            Some(IdeasCommand::Prirad { cislo, pisen }) => cli::napady::Action::Assign {
                number: cislo,
                song: pisen,
            },
            Some(IdeasCommand::Zahod { cislo }) => cli::napady::Action::Discard { number: cislo },
        }),
        Some(Command::Stav { pisen, stav }) => cli::pisne::stav(&pisen, &stav),
        Some(Command::Nahled { pisen }) => cli::pisne::nahled(&pisen),
        Some(Command::Posun { pisen, kroky }) => cli::pisne::posun(&pisen, &kroky),
        Some(Command::Sekce {
            pisen,
            presun,
            na,
            postup,
            nalada,
            pridat,
            odebrat,
            opakovat,
            krat,
        }) => cli::pisne::sekce(
            &pisen,
            &cli::pisne::SectionOptions {
                move_from: presun,
                move_to: na,
                mood_for: postup,
                mood: nalada,
                add: pridat,
                remove: odebrat,
                length_for: opakovat,
                passes: krat,
            },
        ),
        None => tui::run(),
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
