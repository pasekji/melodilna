<p align="center">
  <img src="assets/banner.jpg" alt="Ohraná kazeta s nápisem Melodílna na štítku, páska se z ní odvíjí do čmáranice jako křivka hlasu" width="100%">
</p>

<p align="center">
  <a href="https://github.com/pasekji/melodilna/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/pasekji/melodilna/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="licence MIT" src="https://img.shields.io/badge/licence-MIT-E8DFC8?labelColor=0D0C0A"></a>
  <img alt="Rust 1.88 a novější" src="https://img.shields.io/badge/rust-1.88%2B-E8DFC8?labelColor=0D0C0A">
  <img alt="Linux a macOS" src="https://img.shields.io/badge/b%C4%9B%C5%BE%C3%AD%20na-Linux%20%C2%B7%20macOS-E8DFC8?labelColor=0D0C0A">
</p>

<p align="center"><a href="README.md">English</a> · <b>Čeština</b></p>

# Melodílna

Domácí čtyřstopý magnetofon v terminálu. Strana A slouží k psaní vlastních písní, strana B ke
cvičení kytary a hlasu. Spouští se příkazem `melo`, běží na Linuxu a macOS (14.2 a novější)
a mluví česky nebo anglicky.

Nástroj nic nepíše za tebe: dává podněty, hraje doprovod, měří a zapisuje. Nepotřebuješ hudební
teorii ani názvy akordů. Postup vybíráš podle nálady a poslechu, tóninu posunem výš a níž,
tempo slovem nebo naťukáním. Akordy se ukazují jen jako tabulatura.

<table>
  <tr>
    <td><img src="assets/screenshots/cover-cs.svg" alt="Obal: tři písně se stavem, smyčka akordů vybrané písně a lišta magnetofonu"></td>
    <td><img src="assets/screenshots/song-cs.svg" alt="Píseň: text s akordy nad slovy, forma písně a postup sekce"></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/guide-cs.svg" alt="Průvodce první písní: tři nálady k poslechu"></td>
    <td><img src="assets/screenshots/chords-cs.svg" alt="Strana B, akordy: akordy k písni od nejlehčích a hmat jako tabulatura"></td>
  </tr>
  <tr>
    <td><img src="assets/screenshots/pedal-cs.svg" alt="Strana B, pedál: osm efektů na hlas s druhem a množstvím, zapnuté echo a dozvuk"></td>
    <td><img src="assets/screenshots/echo-cs.svg" alt="Strana B, Ozvěna: živá čára výšky mezi nízko a vysoko se slovem sedí"></td>
  </tr>
</table>

## Co umí

**Strana A: psát**

- **Obal.** Písně na číslovaném obalu kazety s razítkem stavu (skica, rozestavěno, hotovo,
  odloženo), další krok u každé písně a rytmus psaní („jedna týdně“).
- **Průvodce první písní.** Osm kroků od prázdné stránky ke skice, kterou jde zazpívat: nálada,
  poloha, téma, refrén, melodie, sloka, forma, hotovo. Jde přerušit a obnovit. Také jako
  [návod ke čtení](docs/navod.md).
- **Písně v ChordPro.** Text s akordy nad slovy; `ctrl+g` vloží na místo kurzoru další akord
  z postupu sekce a hned ho zahraje. Sekce, forma, délka, postup pro každou sekci, posun celé
  písně výš a níž s radou ke kapodastru.
- **Dílna textu.** Psací hry na čas (smysly, dopis, který neodešleš, deset názvů, vlastní balíčky
  zadání), volitelně bez mazání. Silné řádky jdou na obal nebo rovnou do písně.
- **Poznámky na obal.** `melo zachyt "řádek"` uloží nápad hned, bez zvuku a rozhraní; týdenní
  průchod je přiřadí k písním nebo zahodí.

**Strana B: cvičit**

- **Smyčka.** Smyčka akordů s metronomem: postupy podle nálady, tempo slovem nebo ťukáním,
  kytara nebo piano, vestavěná syntéza nebo libovolný SoundFont.
- **Akordy.** Každý akord jako šestilinková tabulatura, od nejlehčích, akordy k tónině nebo
  k písni, hmaty s kapodastrem přepočítané za tebe. Každý akord jde přehrát.
- **Ozvěna.** Hravé trefování tónů, jen na tónech, které vymyslí nástroj, a jen v tvém změřeném
  rozsahu: zazpívej řadu zpátky, drž tón, najdi tón broukáním, střídačka čím dál rychleji.
  Odezva je slovem (nízko, sedí, vysoko), jediné číslo je série zásahů. Nástroj vždy nejdřív
  zahraje a pak poslouchá, takže sluchátka nejsou potřeba.
- **Pedál.** Efekty na hlas živě do beden, zapínané jednou klávesou jako šlapkou: dozvuk, pásková
  ozvěna, zdvojení, točící se repro, pulzování, kruhová modulace, zkreslení a vysílačka. Každý
  prokazatelně použili The Beatles, Nine Inch Nails nebo Marilyn Manson; zdroje jsou
  v [docs/efekty.md](docs/efekty.md). Suchý hlas zůstává na odposlechu zvukovky, pedál přidává
  efekty a když bedny začnou pískat, sám se vypne.

Každý pojem, který rozhraní používá, má pod `?` vysvětlení jednou větou a zvukovou ukázku.

## Instalace

Potřebuješ Rust 1.88 nebo novější (`rustup update stable`). Rust z balíčků Debianu a distribucí
z něj odvozených (MX, AV Linux) je na to starý; nainstaluj ho přes [rustup](https://rustup.rs).

Linux (Debian, Ubuntu):

```sh
sudo apt-get install libasound2-dev pkg-config
cargo install --git https://github.com/pasekji/melodilna melo
```

macOS:

```sh
cargo install --git https://github.com/pasekji/melodilna melo
```

Z naklonovaného repozitáře udělá totéž `cargo install --path crates/melo`. Hotové binárky pro
Linux a macOS jsou u každého [vydání](https://github.com/pasekji/melodilna/releases).

Bez zvukového zařízení (server, kontejner) sestav s `--no-default-features`; všechno slyšitelné
pak jde uložit do WAV přes `--wav`. Na Linuxu jde místo ALSA použít nativní PipeWire:
`--features pipewire` (potřebuje navíc `libpipewire-0.3-dev` a `clang`).

## První kroky

```sh
melo zvuk                 # najde zařízení, zahraje tón, tři sekundy poslouchá mikrofon
melo init                 # založí složku ~/melodilna (nebo melo init ~/jinde)
melo smycka               # zahraje výchozí smyčku ve středním tempu, Enter zastaví
melo nova "grey morning"  # založí píseň s předvoleným postupem, tempem a taktem
melo                      # otevře rozhraní
```

Nevíš, jak písničku opravdu složit? `melo pruvodce` (nebo `p` na obalu) tě provede první písní.

Příručka (PDF ve formátu A5: zapojení se zvukovkou, všechny obrazovky, pedál, rychlá karta
kláves) je u každého vydání; zdroj je [docs/prirucka/prirucka.typ](docs/prirucka/prirucka.typ).

V rozhraní: `enter` otevře píseň, `space` ji přehraje, `e` otevře psaní a `ctrl+g` vloží do textu
další akord. `?` ukáže všechny klávesy a vysvětlí každý pojem.

## Jazyk

Rozhraní mluví česky nebo anglicky. Vybírá v tomto pořadí: proměnná `MELO_LANG`, volba
`[rozhrani] jazyk` v `melodilna.toml`, jazyk systému (české locale dává češtinu), jinak
angličtina. Přepneš ho klávesou `l` v nápovědě (`?`) nebo příkazem `melo jazyk cs` /
`melo jazyk en`; volba se uloží do `melodilna.toml`.

Každý podpříkaz a volba má český i anglický název (`melo akordy --tonina Am` je totéž co
`melo chords --key Am`). Názvy souborů, klíče nastavení a slova uložená v písních zůstávají
v obou jazycích česká, takže jedna složka s daty funguje stejně pro každého.

## Složka s daty

Všechno jsou soubory v jedné složce, kterou může verzovat git. Melodílna ji hledá takto: soubor
`melodilna.toml` v aktuálním adresáři nebo v rodičích, potom proměnná `MELODILNA_HOME`, nakonec
`~/melodilna`.

| Co | Kde |
| --- | --- |
| Píseň (ChordPro) | `pisne/<nazev>/pisen.cho` |
| Poznámky k písni | `pisne/<nazev>/poznamky.md` |
| Nápady, jeden soubor na měsíc | `napady/2026-10.md` |
| Zápisy z psacích her | `napady/dilna/` |
| Postupy akordů podle nálady | `postupy.toml` |
| Balíčky zadání pro hry | `hry/*.txt` |
| Záznam sezení | `cviceni/sezeni.jsonl` |
| Společné nastavení | `melodilna.toml` |
| Nastavení tohoto počítače (zvukové zařízení, pedál) | `mistni.toml` |
| SoundFont | `zvuky/*.sf2` |

Soubory písní jsou platné ChordPro, otevře je i jiný program. Vlastní údaje jsou v direktivách
s předponou `x_` (`{x_stav: skica}`, `{x_postup: Am F C G}`). Ručně upravené soubory se čtou
a zapisují beze změny tam, kde do nich program nesahá.

`melo init` napíše `.gitignore` (nahrávky, `zvuky/`, `mistni.toml`). Když je složka v gitu,
rozhraní po skončení nabídne commit. Nic nevynucuje.

## Zvuk

Vestavěný zvuk (drnknutá struna a piano) funguje bez souborů. Když chceš jiný zvuk, dej SoundFont
(soubor `.sf2`, například obecný General MIDI) do složky `zvuky/`; použije se první podle abecedy.
Volba `zvuk = "vestaveny"` v `melodilna.toml` vrátí vestavěný zvuk.

`melo zvuk` vypíše zařízení a řekne, které použil. Na Linuxu se zkouší postupně `pipewire`,
`pulse` a `default`. Jiné zařízení nastavíš v `mistni.toml`:

```toml
[zvuk]
vystup = "pulse"
vstup = "pulse"
```

S PipeWire hraje zařízení `pipewire` do výchozího zařízení systému; `melo zvuk` řekne, které to
je. Když to není tvoje zvukovka, vyber ji v `pavucontrol` nebo příkazem `wpctl set-default <číslo>`
(čísla ukáže `wpctl status`).

**Zvukovka se dvěma vstupy.** Zvukovka jako PreSonus AudioBox GO posílá oba vstupy jako dva
kanály (1 = Mic/Line, 2 = Inst). Melodílna bere mikrofon jen z jednoho kanálu, výchozí je první.
`melo zvuk` ukáže úroveň každého kanálu a označí ten s mikrofonem; když je mikrofon jinde, nastav
`vstup_kanal = 2` v sekci `[zvuk]` souboru `mistni.toml`. Dynamický mikrofon zapoj kabelem XLR:
jack v kombinované zdířce vede do linkového vstupu a zní potichu. Bez sluchátek dej knob Mix ke
straně přehrávání, ať se hlas z beden nevrací do mikrofonu.

**Zpoždění pedálu** záleží na velikosti bloku zvuku. `blok = 128` v sekci `[zvuk]` souboru
`mistni.toml` ho při zkoušce stáhlo zhruba z 50 ms na 20 ms; když to praská, blok zvětši.
Podrobnosti jsou v [docs/efekty.md](docs/efekty.md).

**macOS** dává povolení k mikrofonu terminálu. Když `melo zvuk` hlásí nulový signál, povol ho
v Nastavení systému → Soukromí a zabezpečení → Mikrofon a terminál spusť znovu.

## Příkazy

Každá funkce jde spustit i ze shellu. `melo <příkaz> --help` ukáže všechny volby.

| Příkaz | Anglicky | Co dělá |
| --- | --- | --- |
| `melo` | | rozhraní (strana A psát, strana B cvičit, přepínání `tab`) |
| `melo zvuk [--wav soubor]` | `sound` | zvukový test |
| `melo init [cesta]` | `init` | založí složku s daty |
| `melo nova "název" [--nalada X] [--tempo Y]` | `new` | nová píseň |
| `melo pruvodce [název]` | `guide` | průvodce první písní (osm kroků, jde přerušit a obnovit) |
| `melo pisne` | `songs` | obal: písně podle stavu, další krok, rytmus |
| `melo stav <píseň> <stav>` | `status` | skica, rozestaveno, hotovo, odlozeno |
| `melo nahled <píseň>` | `preview` | text s akordy nad slovy |
| `melo posun <píseň> +1` | `shift` | posune píseň výš nebo níž, navrhne kapodastr |
| `melo sekce <píseň> [...]` | `sections` | forma: přesun, postup podle nálady, délka, přidání a odebrání sekce |
| `melo smycka [--nalada X] [--tempo Y] [--pisen Z] [--wav soubor]` | `loop` | smyčka nebo celá forma písně |
| `melo tempo` | `tempo` | naťukání tempa mezerníkem |
| `melo postupy` | `progressions` | postupy podle nálady |
| `melo akordy [akordy] [--tonina X] [--pisen Y] [--kapo N]` | `chords` | akordy jako tabulatura |
| `melo rozsah` | `range` | změří pohodlný rozsah hlasu a uloží ho |
| `melo ozvena [--hra ozvena\|vytah\|najdi\|stridacka] [--prisnost volna\|stredni\|prisna]` | `echo` | Ozvěna: trefování tónů hlasem |
| `melo zachyt "text" [--typ nazev]` | `capture` | poznámka na obal (nápad) |
| `melo napady [prirad N píseň \| zahod N]` | `ideas` | týdenní průchod nápadů |
| `melo hra [smysly \| dopis \| nazvy]` | `game` | psací hra v shellu |
| `melo pedal [--efekty dozvuk=sal,echo] [--soubor zpev.wav --wav vysledek.wav]` | `pedal` | pedál na hlas, živě nebo na nahrávku |
| `melo jazyk [cs \| en]` | `language` | ukáže nebo nastaví jazyk rozhraní |

Píseň jde zadat číslem z obalu, názvem nebo názvem složky.

## Klávesy v rozhraní

Všude mimo psaní textu: `tab` druhá strana, `?` nápověda a pojmy, `ctrl+o` nebo `z` poznámka na
obal, `space` hrát a stop, `0` přetočit na začátek, `q` konec. Pohyb `j k` i šipkami.
`ctrl+o` funguje i při psaní.

- **Obal:** `enter` otevřít píseň, `n` nová píseň, `p` průvodce první písní, `s` stav, `r` průchod
  poznámek, `d` dílna textu.
- **Průvodce:** `→` dál, `←` zpět, `x` přeskočit krok, `esc` ukončit (stav se uloží do písně).
- **Píseň:** `e` psát (`ctrl+g` vloží akord, `esc` hotovo), `p` postup sekce podle nálady,
  `+ -` výš a níž, `< >` délka sekce, `J K` přesun sekce, `a` přidat sekci, `t` ťukat tempo,
  `r` tempo slovem, `b` takt, `s` stav.
- **Dílna textu:** `enter` začít hru, `m` bez mazání, `+ -` minuty; po hře `space` označí řádek,
  `c` pošle označené na obal, `p` na konec písně.
- **Strana B:** `1` smyčka, `2` akordy, `3` Ozvěna. Smyčka: `← →` nálada, `t` ťukat, `r` tempo,
  `b` takt, `d` délka akordu, `i` nástroj, `m` metronom. Akordy: `p` slovník nebo akordy k písni,
  `+ -` kapodastr, `space` zahrát. Ozvěna: `enter` dál, `space` znovu přehrát, `x` přeskočit,
  `esc` konec kola. Pedál (`4`): `enter` zapne a vypne efekt, `← →` druh, `+ -` množství,
  `space` smyčka.
- **Všude:** `f` šlápne na pedál a zase z něj.
- **Nápověda:** `l` přepne jazyk.

`NO_COLOR` vypne barvy; výběr se pak ukazuje inverzí.

## Jak roste

Melodílna roste po fázích a každá je použitelná sama o sobě. Další fáze se otevře, až v té
současné dokončíš písně, aby stavba nástroje nikdy nenahradila psaní:

- **Teď:** psaní, průvodce první písní, smyčka a akordy, Ozvěna, pedál na hlas.
- **Po třech dokončených skicách:** nahrávání přes smyčku, pokusy a demo, seřízení zpoždění,
  hry na hledání melodie, ladička, trenažér výměn akordů, riffy z textové tabulatury, deník.
- **Po písni s demem:** melodie z nahrávky jako křivka nad textem, počítání slabik a přízvuků.
- **Po třech hotových písních:** editor, který text jen komentuje a nikdy ho nepíše, import
  poznámek z telefonu.

Záměr a pravidla jsou v [docs/design.md](docs/design.md) (anglicky); každé rozhodnutí, které
záměr nechal otevřené, je i s důvodem zapsané v [docs/rozhodnuti.md](docs/rozhodnuti.md).

## Vývoj

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Workspace má dva crate: `melodilna-core` (čistá logika: hudba, ChordPro, postupy, syntéza
a sekvencer do bufferů, složka s daty, hry, jazyky) a `melo` (příkazy, rozhraní v ratatui,
zvukové zařízení přes cpal za feature `device`). Všechno slyšitelné jde vyrenderovat do bufferu,
takže testy zvukovou kartu nepotřebují.

Obrazovky se testují snapshoty (`crates/melo/src/tui/snapshots/`); po změně vzhledu je přijmeš
`INSTA_UPDATE=always cargo test` a zkontroluješ v `git diff`. Obrázky obrazovek výše vyrobí
`cargo test -p melo -- --ignored screenshots`.

Příručku vysází [Typst](https://typst.app) 0.14 s přibalenými fonty IBM Plex:

```sh
typst compile --root . --font-path docs/prirucka/fonts docs/prirucka/prirucka.typ
```

Příspěvky jsou vítané; pravidla domu jsou v [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE). Fonty IBM Plex v `docs/prirucka/fonts/` jsou pod licencí
[SIL Open Font License 1.1](docs/prirucka/fonts/OFL.txt).
