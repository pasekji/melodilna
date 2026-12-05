//! `melo zachyt` and `melo napady`: capturing ideas and the weekly review.

use anyhow::{Result, anyhow, bail};
use melodilna_core::folder::{self, SETTINGS_FILE};
use melodilna_core::ideas::{self, Idea, IdeaKind, IdeaState};
use melodilna_core::library::{IDEAS_DIR, Library};
use std::path::PathBuf;

/// The data folder, found without loading anything else (capture must be fast).
fn root() -> Result<PathBuf> {
    let (root, _) = folder::find_root_from_env().ok_or_else(|| {
        anyhow!(
            "{}",
            tr!(
                "Nevím, kde je složka Melodílny. Založ ji: melo init",
                "I don't know where the Melodílna folder is. Create it: melo init"
            )
        )
    })?;
    if !root.join(SETTINGS_FILE).is_file() {
        bail!(
            "{}",
            trf!(
                "Složka Melodílny ještě neexistuje. Založ ji: melo init {}",
                "The Melodílna folder doesn't exist yet. Create it: melo init {}",
                root.display()
            )
        );
    }
    Ok(root)
}

pub fn zachyt(text: &[String], kind: Option<&str>) -> Result<()> {
    let kind = match kind {
        Some(k) => IdeaKind::parse(k)
            .ok_or_else(|| anyhow!("{}", trf!("Typ „{k}“ neznám. Zvol radek, nazev nebo tema.", "I don't know the kind “{k}”. Choose radek (line), nazev (title) or tema (theme).")))?,
        None => IdeaKind::Line,
    };
    let text = text.join(" ");
    let root = root()?;
    let path = ideas::capture(&root.join(IDEAS_DIR), kind, &text, chrono::Local::now())?;
    println!(
        "{}",
        trf!(
            "Poznámka na obal ({}) je v {}.",
            "Note for the cover ({}) is in {}.",
            kind.word(),
            path.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        )
    );
    Ok(())
}

/// One idea as a list line.
pub fn describe(number: usize, idea: &Idea) -> String {
    let state = match &idea.state {
        IdeaState::Open => String::new(),
        IdeaState::Assigned(slug) => format!("  → {slug}"),
        IdeaState::Discarded => tr!("  (zahozeno)", "  (discarded)").to_string(),
    };
    format!(
        "{number:>3}. {:<16} {:<6} {}{state}",
        idea.stamp,
        idea.kind.word(),
        idea.text
    )
}

/// What to do with the ideas.
pub enum Action {
    List { all: bool },
    Assign { number: usize, song: String },
    Discard { number: usize },
}

pub fn napady(action: Action) -> Result<()> {
    let root = root()?;
    let dir = root.join(IDEAS_DIR);
    let open = ideas::open_ideas(&dir);
    let pick = |number: usize| -> Result<&Idea> {
        number
            .checked_sub(1)
            .and_then(|i| open.get(i))
            .ok_or_else(|| {
                anyhow!(
                    "{}",
                    trf!(
                        "Nápad {number} mezi otevřenými není. Seznam: melo napady",
                        "Idea {number} is not among the open ones. The list: melo ideas"
                    )
                )
            })
    };
    match action {
        Action::List { all } => {
            if all {
                for (i, idea) in ideas::list(&dir).iter().enumerate() {
                    println!("{}", describe(i + 1, idea));
                }
                return Ok(());
            }
            if open.is_empty() {
                println!(
                    "{}",
                    tr!(
                        "Na obalu nejsou žádné poznámky k projití.",
                        "There are no notes on the cover to review."
                    )
                );
                return Ok(());
            }
            println!(
                "{}",
                tr!(
                    "Poznámky na obalu k projití: každou přiřaď k písni, nebo zahoď.",
                    "Notes on the cover to review: assign each to a song, or discard it."
                )
            );
            for (i, idea) in open.iter().enumerate() {
                println!("{}", describe(i + 1, idea));
            }
            println!();
            println!(
                "{}",
                tr!(
                    "melo napady prirad <číslo> <píseň>    melo napady zahod <číslo>",
                    "melo ideas assign <number> <song>    melo ideas discard <number>"
                )
            );
        }
        Action::Assign { number, song } => {
            let idea = pick(number)?;
            let library = Library::open(&root)?;
            let entry = library.find_song(&song).ok_or_else(|| {
                anyhow!(
                    "{}",
                    trf!(
                        "Píseň „{song}“ nemám. Seznam: melo pisne",
                        "I don't have the song “{song}”. The list: melo songs"
                    )
                )
            })?;
            ideas::assign(idea, &entry.slug, &entry.notes_path())?;
            println!(
                "{}",
                trf!(
                    "„{}“ je v poznámkách písně {}.",
                    "“{}” is in the notes of the song {}.",
                    idea.text,
                    entry.title()
                )
            );
        }
        Action::Discard { number } => {
            let idea = pick(number)?;
            ideas::discard(idea)?;
            println!(
                "{}",
                trf!("„{}“ je zahozený.", "“{}” is discarded.", idea.text)
            );
        }
    }
    Ok(())
}
