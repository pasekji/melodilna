//! `melo jazyk`: shows or sets the interface language.

use anyhow::{Result, bail};
use melodilna_core::folder::SETTINGS_FILE;
use melodilna_core::lang::{self, Lang};
use melodilna_core::settings::save_language;

pub fn run(wanted: Option<&str>) -> Result<()> {
    let Some(text) = wanted else {
        let current = lang::current();
        println!(
            "{}",
            trf!(
                "Rozhraní mluví česky. Na angličtinu ho přepneš: melo jazyk {}",
                "The interface speaks English. To switch to Czech: melo language {}",
                current.other().code()
            )
        );
        return Ok(());
    };
    let Some(new) = Lang::parse(text) else {
        bail!(
            "{}",
            trf!(
                "Jazyk „{text}“ neznám. Zvol cs nebo en.",
                "I don't know the language “{text}”. Choose cs or en."
            )
        );
    };
    let Some(root) = super::Context::load().root else {
        bail!(
            "{}",
            trf!(
                "Složku Melodílny nemám, jazyk není kam uložit. Založ ji příkazem melo init, nebo nastav proměnnou MELO_LANG={}.",
                "There is no Melodílna folder to save the language in. Create one with melo init, or set MELO_LANG={}.",
                new.code()
            )
        );
    };
    save_language(&root.join(SETTINGS_FILE), new)?;
    lang::set(new);
    println!(
        "{}",
        trf!(
            "Rozhraní teď mluví česky. Uloženo do melodilna.toml.",
            "The interface now speaks English. Saved to melodilna.toml."
        )
    );
    if let Some(env) = std::env::var("MELO_LANG")
        .ok()
        .as_deref()
        .and_then(Lang::parse)
        .filter(|&env| env != new)
    {
        println!(
            "{}",
            trf!(
                "Proměnná MELO_LANG={} má ale přednost, dokud ji nezrušíš.",
                "The variable MELO_LANG={} still wins until you unset it.",
                env.code()
            )
        );
    }
    Ok(())
}
