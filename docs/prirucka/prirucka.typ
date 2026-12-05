// Melodílna: příručka.
// Sazba z kořene repozitáře:
//   typst compile --root . --font-path docs/prirucka/fonts docs/prirucka/prirucka.typ
// Fonty IBM Plex jsou pod licencí SIL OFL 1.1 (docs/prirucka/fonts/OFL.txt).

// ----- barvy a písma ---------------------------------------------------------

#let cerna = rgb("#0D0C0A")
#let krem = rgb("#E8DFC8")
#let krem-svetly = rgb("#F4EFE3")
#let sedava = rgb("#6E685C")
#let cervena = rgb("#D0342C")

#let sans = ("IBM Plex Sans", "DejaVu Sans")
// Typst bere úzký řez jako IBM Plex Sans s menší šířkou (stretch) a polotučné řezy jako
// samostatné rodiny „SmBld“; fonty se nepřejmenovávají, licence OFL to nedovoluje.
#let polotucne = ("IBM Plex Sans SmBld", "IBM Plex Sans", "DejaVu Sans")
#let mono-polotucne = ("IBM Plex Mono SmBld", "IBM Plex Mono", "DejaVu Sans Mono")
#let mono = ("IBM Plex Mono", "DejaVu Sans Mono")

// ----- stránka ----------------------------------------------------------------

#let tri(n) = {
  let s = str(n)
  "0" * calc.max(0, 3 - s.len()) + s
}

#set document(title: "Melodílna: příručka", author: "Jiří Pašek")
#set page(
  paper: "a5",
  margin: (x: 15mm, top: 15mm, bottom: 17mm),
  footer: context {
    let n = counter(page).get().first()
    if n > 1 {
      set text(size: 7pt, fill: sedava, font: mono)
      grid(
        columns: (1fr, auto),
        [MELODÍLNA · příručka],
        [strana #tri(n)],
      )
    }
  },
)
#set text(font: sans, size: 9.2pt, lang: "cs", fill: cerna)
#set par(leading: 0.62em, spacing: 0.95em)
#set list(marker: [–], indent: 0.2em, body-indent: 0.6em)
#set enum(indent: 0.2em, body-indent: 0.6em)
#show raw: set text(font: mono, size: 0.92em)
#show raw.where(block: true): it => block(
  breakable: false,
  fill: krem-svetly,
  inset: (x: 8pt, y: 6pt),
  width: 100%,
  stroke: (left: 1.5pt + cerna),
  it,
)
#show link: it => underline(offset: 1.5pt, stroke: 0.4pt + sedava, it)

// Kapitoly jako počítadlo pásky: 001, 002 …
#set heading(numbering: "1.1")
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  block(above: 0pt, below: 14pt, width: 100%, {
    if it.numbering != none {
      set text(font: mono, size: 7.5pt, fill: sedava, tracking: 1pt)
      [POČÍTADLO #tri(counter(heading).get().first())]
      v(-4pt)
    }
    set text(font: sans, stretch: 75%, size: 22pt, weight: "bold", fill: cerna, tracking: 0.3pt)
    upper(it.body)
    v(-6pt)
    grid(
      columns: (auto, 1fr, auto),
      column-gutter: 3pt,
      align: horizon,
      text(font: mono, size: 9pt)[◎], line(length: 100%, stroke: 1.6pt + cerna), text(font: mono, size: 9pt)[◎],
    )
  })
}
#show heading.where(level: 2): it => block(above: 1.4em, below: 0.7em, {
  set text(font: sans, stretch: 75%, size: 12.5pt, weight: "bold")
  it.body
})
#show heading.where(level: 3): it => block(above: 1.1em, below: 0.5em, {
  set text(font: polotucne, size: 9.6pt)
  it.body
})

// ----- drobné součástky ---------------------------------------------------------

// Klávesa jako v rozhraní: obráceně, krémová na černé.
#let k(key) = box(
  fill: cerna,
  inset: (x: 2.6pt, y: 0pt),
  outset: (y: 2pt),
  text(font: mono-polotucne, size: 0.86em, fill: krem, key),
)

// Poznámka na okraj kazety.
#let tip(body) = block(
  fill: krem-svetly,
  inset: (x: 9pt, y: 7pt),
  width: 100%,
  stroke: (left: 2pt + cerna),
  body,
)

// Varování: červená jen tam, kde jde o něco (jako REC a chyby v rozhraní).
#let pozor(body) = block(
  inset: (x: 9pt, y: 7pt),
  width: 100%,
  stroke: (left: 2pt + cervena),
  [#text(font: polotucne, fill: cervena)[Pozor] · #body],
)

// Tabulka se záhlavím na černé.
#let tabulka(columns: auto, ..cells) = table(
  columns: columns,
  stroke: (x, y) => (bottom: if y == 0 { none } else { 0.4pt + krem }),
  fill: (x, y) => if y == 0 { cerna },
  inset: (x: 5pt, y: 4.2pt),
  align: left + top,
  table.header(..cells.pos().slice(0, columns.len()).map(c => text(font: polotucne, fill: krem, size: 8.6pt, c))),
  ..cells.pos().slice(columns.len()),
)

// Obrázek obrazovky s popiskem.
#let obrazovka(soubor, popisek) = figure(
  image("../../assets/screenshots/" + soubor, width: 100%),
  caption: text(size: 7.8pt, fill: sedava, popisek),
  supplement: none,
  numbering: none,
  gap: 5pt,
)

// Schéma zapojení: krabičky a šipky na pevných místech.
#let krabicka(x, y, w, body) = place(dx: x, dy: y, box(
  width: w,
  height: 6.5mm,
  stroke: 0.9pt + cerna,
  align(center + horizon, text(size: 8pt, body)),
))
#let popisek(x, y, w, body) = place(dx: x, dy: y, box(width: w, align(center, text(size: 6.8pt, fill: sedava, body))))
#let sipka-vodorovne(x, y, delka) = {
  place(dx: x, dy: y, line(length: delka - 3pt, stroke: 0.9pt + cerna))
  place(dx: x + delka - 4.5pt, dy: y - 2.5pt, polygon(fill: cerna, (0pt, 0pt), (4.5pt, 2.5pt), (0pt, 5pt)))
}
#let sipka-svisle(x, y, delka, dolu) = {
  if dolu {
    place(dx: x, dy: y, line(angle: 90deg, length: delka - 3pt, stroke: 0.9pt + cerna))
    place(dx: x - 2.5pt, dy: y + delka - 4.5pt, polygon(fill: cerna, (0pt, 0pt), (5pt, 0pt), (2.5pt, 4.5pt)))
  } else {
    place(dx: x, dy: y + 3pt, line(angle: 90deg, length: delka - 3pt, stroke: 0.9pt + cerna))
    place(dx: x - 2.5pt, dy: y, polygon(fill: cerna, (2.5pt, 0pt), (5pt, 4.5pt), (0pt, 4.5pt)))
  }
}
#let schema-zapojeni = block(width: 100%, height: 27mm, above: 10pt, below: 8pt, {
  krabicka(0mm, 4mm, 19mm)[mikrofon]
  sipka-vodorovne(19mm, 7.25mm, 25mm)
  popisek(19mm, 2mm, 25mm)[vstup 1, kabel XLR]
  krabicka(44mm, 4mm, 30mm)[*AudioBox GO*]
  sipka-vodorovne(74mm, 7.25mm, 25mm)
  popisek(74mm, 2mm, 25mm)[Mix: hlas a efekty]
  krabicka(99mm, 4mm, 19mm)[bedny]
  sipka-svisle(52mm, 10.5mm, 9.5mm, true)
  popisek(36mm, 13.5mm, 15mm)[hlas]
  sipka-svisle(66mm, 10.5mm, 9.5mm, false)
  popisek(67mm, 13.5mm, 15mm)[efekty]
  popisek(52mm, 13.5mm, 14mm)[USB]
  krabicka(44mm, 20mm, 30mm)[Melodílna: pedál]
})

// ----- obálka -----------------------------------------------------------------

#page(fill: cerna, margin: 0pt, footer: none)[
  #image("../../assets/banner.jpg", width: 100%)
  #pad(x: 15mm, top: 6mm)[
    #set text(fill: krem)
    #text(font: mono, size: 8pt, tracking: 1.5pt, fill: krem.darken(25%))[PŘÍRUČKA · TYPE I · NORMAL]
    #v(2pt)
    #text(font: sans, stretch: 75%, size: 34pt, weight: "bold", tracking: 1pt)[MELODÍLNA]
    #v(-4pt)
    #text(size: 11pt)[Domácí čtyřstopý magnetofon v terminálu. Jak s ním psát písně, cvičit kytaru a hlas a zpívat přes pedál.]
    #v(16pt)
    #set text(font: mono, size: 8.5pt)
    #grid(
      columns: (auto, 1fr),
      column-gutter: 10pt,
      row-gutter: 7pt,
      [STRANA A], [psát · obal, průvodce první písní, písně, dílna textu, poznámky],
      [STRANA B], [cvičit · smyčka, akordy, Ozvěna],
      [PEDÁL], [efekty na zpěv, šlapka #box(fill: krem, inset: (x: 2pt), outset: (y: 1.5pt), text(fill: cerna)[f])],
    )
    #v(1fr)
  ]
  #place(bottom + left, dx: 15mm, dy: -14mm, text(font: mono, size: 7.5pt, fill: krem.darken(30%))[
    ○ REC #h(14pt) verze 0.1 · prosinec 2026
  ])
]

#outline(title: [Obsah], depth: 2, indent: 1em)

// ==============================================================================

= Co to je

Melodílna je program na psaní písní a na cvičení, který běží v terminálu. Ovládá se klávesnicí
a vypadá jako domácí čtyřstopý magnetofon: *strana A* je na psaní, *strana B* na cvičení a dole
je lišta s počítadlem pásky a tlačítky PLAY a STOP.

Čtyři věci, které o ní potřebuješ vědět:

- *Píšeš ty.* Melodílna nevymýšlí texty ani melodie a tvůj zpěv písní neznámkuje. Dává podněty,
  hraje doprovod, měří a zapisuje.
- *Žádná hudební teorie.* Postup akordů vybíráš podle nálady a poslechem, tóninu posunem výš
  a níž, tempo slovem nebo ťukáním. Akordy jsou jen jako kytarová tabulatura. Každý odborný
  výraz má pod #k("?") vysvětlení jednou větou a zvukovou ukázku.
- *Všechno jsou soubory.* Písně jsou obyčejné textové soubory ve složce, kterou můžeš
  zálohovat gitem. Žádná databáze, žádný účet, žádná síť.
- *Každá funkce jde i ze shellu.* Co uděláš v rozhraní, většinou uděláš i příkazem
  `melo …`. Seznam je v #ref(<shell>, supplement: [kapitole]).

#tip[Nevíš, kde začít? Spusť `melo`, zmáčkni #k("p") a nech se provést první písní. Na konci
máš skicu, kterou jde zazpívat od začátku do konce.]

// ==============================================================================

= Než začneš

== Instalace

Melodílna potřebuje Rust 1.88 nebo novější. Rust z balíčků Debianu a odvozených distribucí
(MX, AV Linux) je na to starý, nainstaluj ho přes #link("https://rustup.rs")[rustup].

```sh
sudo apt-get install libasound2-dev pkg-config
cargo install --git https://github.com/pasekji/melodilna melo
```

Na macOS stačí druhý řádek. Hotové programy pro Linux a macOS jsou i u každého vydání na
GitHubu.

== První spuštění

```sh
melo init     # založí složku ~/melodilna
melo jazyk cs # rozhraní česky (jinak se řídí jazykem systému)
melo zvuk     # najde zvukovku, zahraje tón, tři sekundy poslouchá mikrofon
melo          # otevře rozhraní
```

`melo zvuk` je nejdůležitější první krok: řekne, do čeho hraje, ukáže úroveň každého vstupu
zvukovky a poradí, když je mikrofon slabý nebo na jiném kanálu.

== Nová verze

Novou verzi nainstaluje stejný příkaz `cargo install` s volbou `--force`. Písně a nastavení
zůstávají ve složce `~/melodilna`, nová verze s nimi pracuje dál. Odinstaluješ ji příkazem
`cargo uninstall melo`; složka s písněmi přitom zůstane.

#pagebreak()
== Zapojení se zvukovkou <zapojeni>

Melodílna je laděná na zvukovku se dvěma vstupy, jako je PreSonus AudioBox GO, a na zpívání
bez sluchátek do beden.

#schema-zapojeni
#align(center, text(size: 7.8pt, fill: sedava)[Suchý hlas jde do beden rovnou, efekty přidává počítač.])


- *Mikrofon* zapoj kabelem XLR do vstupu 1 (Mic/Line). Jack v kombinované zdířce vede do
  linkového vstupu a dynamický mikrofon v něm zní potichu.
- *Knob Mix* na AudioBoxu míchá to, co slyšíš: vstup (tvůj suchý hlas, bez zpoždění)
  a přehrávání (doprovod a efekty z počítače). Bez sluchátek ho dej spíš k přehrávání,
  ať se hlas z beden nevrací do mikrofonu.
- *Kanál.* Zvukovka posílá oba vstupy jako dva kanály a Melodílna bere mikrofon z kanálu 1.
  Když `melo zvuk` řekne, že signál je na kanálu 2, přepni to v nastavení.
- *Blok zvuku.* Kvůli pedálu doporučuju nastavit blok 128: zvuk pak chodí po menších
  kouscích a efekty zpívají míň zpožděně (#ref(<pedal>, supplement: [kapitola])).

Obojí je v souboru `mistni.toml` ve složce Melodílny. Založí ho `melo init` a ty řádky v něm
už jsou, jen vypnuté znakem `#` na začátku. Smaž `#` a uprav číslo:

```toml
[zvuk]
vstup_kanal = 2   # jen když je mikrofon na kanálu 2
blok = 128        # menší zpoždění pedálu
```

// ==============================================================================

= Jak se ovládá

#obrazovka("cover-cs.svg")[Obal: písně se stavem, smyčka vybrané písně, lišta magnetofonu a pod
rámečkem klávesy, které teď platí.]

Obrazovka má vždycky stejné části: nahoře rámeček s tím, na které straně jsi, uprostřed práce,
dole lišta magnetofonu a pod rámečkem nejdůležitější klávesy pro to, co právě vidíš. Všechny
klávesy i slovníček pojmů ukáže #k("?").

== Klávesy, které platí všude

Kromě psaní textu, kdy každá klávesa píše:

#tabulka(
  columns: (auto, 1fr),
  [klávesa], [co udělá],
  [#k("tab")], [přepne stranu A a B],
  [#k("?")], [nápověda: všechny klávesy a slovníček pojmů se zvukovou ukázkou (#k("enter") ji přehraje, #k("l") přepne jazyk)],
  [#k("f")], [šlápne na pedál a zase z něj],
  [#k("z") #k("ctrl+o")], [poznámka na obal: rychle ulož nápad (#k("ctrl+o") funguje i při psaní)],
  [#k("space")], [hrát a zastavit],
  [#k("0")], [přetočit na začátek],
  [#k("j") #k("k") a šipky], [pohyb nahoru a dolů],
  [#k("q")], [konec],
)

== Lišta magnetofonu

#tabulka(
  columns: (auto, 1fr),
  [na liště], [co znamená],
  [`○ REC` · `páska stojí`], [nahrávání; v téhle verzi se nenahrává, proto je tečka dutá a páska stojí, i když hraje doprovod],
  [`počítadlo 047`], [odehrané sekundy, v Ozvěně číslo úlohy v kole],
  [#box(fill: cerna, inset: (x: 2.5pt), outset: (y: 1.5pt), text(font: mono, size: 0.86em, fill: krem)[▶ PLAY])], [něco hraje; vedle je napsané co (smyčka, píseň)],
  [`■ STOP`], [nic nehraje],
  [`◄◄`], [přetočení na začátek, klávesa #k("0")],
  [#box(fill: cerna, inset: (x: 2.5pt), outset: (y: 1.5pt), text(font: mono, size: 0.86em, fill: krem)[FX])], [pedál je zapnutý],
)

== Jazyk

Rozhraní mluví česky nebo anglicky. Přepneš ho klávesou #k("l") v nápovědě nebo příkazem
`melo jazyk cs`; volba se uloží do `melodilna.toml`. Soubory a slova uložená v písních zůstávají
česká v obou jazycích.

// ==============================================================================

= Strana A: psát

== Obal

Obal je jako papírek v krabičce od kazety: písně s číslem, stavem a dalším krokem. Dole vidíš
počet dokončených skic a jak se ti daří rytmus psaní (výchozí je jedna skica týdně, změníš ho
v `melodilna.toml`). Body ani odznaky tu nejsou.

#tabulka(
  columns: (auto, 1fr),
  [stav], [co znamená],
  [skica], [nápad, kostra, ještě se hledá],
  [rozestavěno], [píseň má tvar a dodělává se],
  [hotovo], [hotová píseň],
  [odloženo], [leží v šuplíku, nepočítá se do rytmu],
)

Na obalu: #k("enter") otevře píseň, #k("space") ji přehraje, #k("n") založí novou, #k("p")
spustí průvodce první písní, #k("s") změní stav, #k("r") projde poznámky a #k("d") otevře dílnu
textu.

== Průvodce první písní

Osm kroků od prázdné stránky ke skice, kterou jde zazpívat. Spustíš ho klávesou #k("p") na obalu
nebo příkazem `melo pruvodce "název"`. Jde kdykoli přerušit (#k("esc")) a příště pokračuje tam,
kde jsi skončil. Mezi kroky chodíš #k("→") a #k("←"), krok přeskočí #k("x").

#tabulka(
  columns: (auto, 1fr, 30mm),
  [krok], [co děláš], [klávesy],
  [1 nálada], [poslechneš si tři nálady a vybereš tu, která sedí k tématu], [#k("j") #k("k") výběr, #k("space") přehrát, #k("→") vybrat],
  [2 poloha], [broukáš nad smyčkou a posouváš ji, dokud se ti zpívá pohodlně], [#k("+") #k("-") výš a níž, #k("space") smyčka],
  [3 téma], [deset minut píšeš bez přemýšlení, pak označíš čtyři nejsilnější řádky], [#k("enter") začít, #k("esc") konec, #k("space") označit],
  [4 refrén], [z označených řádků vybereš dva na refrén], [#k("space") vybrat, #k("o") prohodit],
  [5 melodie], [zpíváš refrén nad smyčkou, dokud melodie nesedne; nahraj si ji do telefonu], [#k("space") smyčka],
  [6 sloka], [napíšeš čtyři řádky sloky], [#k("e") psát, #k("v") vzít označený řádek],
  [7 forma], [průvodce složí sloku, refrén, sloku a refrén a zahraje celou píseň], [#k("space") hrát],
  [8 hotovo], [skica je na obalu jako rozestavěná], [#k("e") editor, #k("enter") obal],
)

Celý postup s ukázkovou písní je i v souboru `docs/navod.md`.

== Píseň

#obrazovka("song-cs.svg")[Otevřená píseň: text s akordy nad slovy, forma a postup vybrané sekce.]

Píseň je text s akordy nad slovy. Vlevo vidíš formu (intro, sloka, refrén…), vpravo text vybrané
sekce.

- *Psaní.* #k("e") otevře editor, #k("esc") uloží. Editor ukazuje jen text a řádky sekcí
  (`── sloka 2 ──`).
- *Akordy.* Akordy se nepíšou. #k("ctrl+g") vloží na místo kurzoru další akord z postupu sekce
  a hned ho zahraje.
- *Postup sekce.* #k("p") vybere sekci jiný postup podle nálady (poslechem) nebo ti pomůže
  složit vlastní z akordů, které k sobě sedí.
- *Výš a níž.* #k("+") a #k("-") posunou celou píseň o krok. Když hmaty zesložití, Melodílna
  navrhne kapodastr.
- *Forma.* #k("<") #k(">") délka sekce, #k("J") #k("K") přesun sekce, #k("a") přidat sekci.
- *Tempo a takt.* #k("t") ťukat tempo, #k("r") tempo slovem (pomalu, středně, rychle), #k("b")
  počet dob v taktu.
- *Stav.* #k("s").

== Dílna textu

Psací hry na čas, když nevíš, o čem psát. Počítadlo pásky dole ukazuje, kolik sekund už píšeš.

- *smysly*: náhodný předmět a pět smyslů,
- *dopis, který neodešleš*: komu a co jsi nikdy neřekl,
- *deset názvů*: deset názvů písní za sebou, bez škrtání,
- *vlastní balíčky*: textové soubory ve složce `hry/`, jedno zadání na řádek.

#k("enter") začne hru, #k("m") zapne psaní bez mazání, #k("+") #k("-") mění délku. Po hře
označíš silné řádky (#k("space")) a pošleš je na obal (#k("c")) nebo na konec písně (#k("p")).
Zadání her jsou anglicky, stejně jako texty písní.

== Poznámky na obal

Když tě něco napadne, zmáčkni #k("z") (nebo #k("ctrl+o") i uprostřed psaní) a napiš to. Ze shellu
`melo zachyt "řádek"`, uloží se hned. Jednou týdně poznámky projdi (#k("r") na obalu): #k("enter")
přiřadí nápad k písni, #k("x") ho zahodí.

// ==============================================================================

= Strana B: cvičit

Na straně B přepínáš obrazovky čísly: #k("1") smyčka, #k("2") akordy, #k("3") Ozvěna,
#k("4") pedál.

== Smyčka

#obrazovka("loop-cs.svg")[Smyčka: nálada, tempo, takt, nástroj a čtyři akordy jako tabulatura.]

Smyčka akordů s metronomem, nad kterou zpíváš nebo hraješ. #k("space") hraje a zastaví,
#k("←") #k("→") mění náladu, #k("t") ťukání tempa, #k("r") tempo slovem, #k("b") takt,
#k("d") jak dlouho trvá jeden akord, #k("i") kytara nebo piano, #k("m") metronom.

Vlastní zvuk: dej SoundFont (soubor `.sf2`) do složky `zvuky/` a doprovod zní podle něj.

== Akordy

#grid(
  columns: (auto, 1fr),
  column-gutter: 12pt,
  block(
    fill: krem-svetly,
    inset: (x: 8pt, y: 6pt),
    stroke: (left: 1.5pt + cerna),
    stack(spacing: 2.5pt, ..("   C", "e|──0──", "B|──1──", "G|──0──", "D|──2──", "A|──3──", "E|──x──").map(raw)),
  ),
  [Každý akord jako tabulatura: šest linek jsou struny, nahoře tenká e, číslo je pražec,
  na kterém struna drží, `0` znamená prázdnou strunu a `x` strunu, na kterou se nehraje.
  Akordy jsou seřazené od nejlehčích.

  #k("p") přepne mezi slovníkem a akordy k otevřené písni, #k("+") #k("-") nastaví kapodastr
  (hmaty se přepočítají za tebe) a #k("space") akord zahraje.],
)

== Ozvěna

#obrazovka("echo-cs.svg")[Ozvěna: živá čára výšky mezi nízko a vysoko a slovo místo čísla.]

Hravé trefování tónů hlasem. Tóny vymýšlí Melodílna a jsou jen z tvého rozsahu; písně se tu
nezpívají. Nástroj vždycky nejdřív zahraje a pak poslouchá, takže sluchátka nejsou potřeba.

Nejdřív si změř rozsah: #k("r") na obrazovce Ozvěny nebo `melo rozsah`. Zazpíváš nejnižší
a nejvyšší tón, který ti jde pohodlně. Pak vyber hru (#k("j") #k("k")) a přísnost (#k("s"))
a #k("enter") začne kolo o deseti úlohách.

#tabulka(
  columns: (auto, 1fr),
  [hra], [co děláš],
  [ozvěna], [zazní řada tónů a ty ji zazpíváš zpátky],
  [výtah], [zazní tón, dostaneš se k němu a dvě sekundy ho držíš],
  [najdi tón], [tón zazní jednou a ztichne, najdeš ho broukáním],
  [střídačka], [dva tóny se střídají čím dál rychleji a ty je zpíváš po nich],
)

Odpověď je slovem: *nízko*, *sedí*, *vysoko*. Přísnost říká, jak blízko musíš být: volná
±50 centů, střední ±35, přísná ±20 (cent je setina kroku mezi dvěma sousedními tóny). Jediné
číslo je série zásahů za sebou. Během kola: #k("enter") dál, #k("space") přehrát znovu,
#k("x") přeskočit, #k("esc") konec kola.

#tip[Se zapnutým pedálem se efekty z beden vracejí do mikrofonu a můžou plést poslech.
Na Ozvěnu pedál vypni (#k("f")); obrazovka tě na to upozorní.]

// ==============================================================================

= Pedál <pedal>

#obrazovka("pedal-cs.svg")[Pedál: osm efektů, každý s druhem a množstvím. Zapnuté jsou echo a dozvuk.]

Pedál nahrazuje krabičku s efekty na hlas, kterou bys měl na zemi. Hlas z mikrofonu jde přes
efekty do beden. Efekty vybíráš na straně B pod #k("4"), na pedál šlápneš #k("f") odkudkoli
(kromě psaní textu). Po spuštění Melodílny je pedál vždycky vypnutý.

== Jak je to zapojené

Schéma je v #ref(<zapojeni>, supplement: [kapitole]). Suchý hlas jde do beden rovnou ze
zvukovky přes knob Mix, bez zpoždění. Melodílna k němu přidává jen to, co vyrobí efekty. Cesta přes počítač má totiž vždycky zpoždění a suchý hlas o pár
desítek milisekund později by zněl jako ozvěna. Dozvuku a echu takové zpoždění nevadí.

Efekty, které mění samotný hlas (vysílačka, zkreslení, kruhová modulace, pulzování, točící se
repro), pouštějí do beden změněný hlas. Když ho chceš slyšet bez suchého hlasu pod ním, otoč
knob Mix k přehrávání a na obrazovce pedálu zapni *suchý hlas taky z Melodílny*.

== Ovládání

#tabulka(
  columns: (auto, 1fr),
  [klávesa], [co udělá],
  [#k("f")], [šlápne na pedál a zase z něj (všude)],
  [#k("j") #k("k")], [vybere efekt nebo řádek],
  [#k("enter")], [zapne nebo vypne vybraný efekt; na řádku suchého hlasu přepne suchý hlas],
  [#k("←") #k("→")], [druh efektu, třeba pokoj, komora a sál u dozvuku],
  [#k("+") #k("-")], [množství efektu nebo celková hlasitost pedálu],
  [#k("space")], [pustí smyčku, ať máš na co zpívat],
)

Zapnout efekt a šlápnout na pedál jsou dvě věci, jako u skutečné krabičky: #k("enter") efekt
připraví, #k("f") ho rozezní. Když efekt zapneš a pedál stojí, Melodílna ti to připomene.
Zapnutý pedál ukazuje lišta magnetofonu nápisem #box(fill: cerna, inset: (x: 2.5pt), outset: (y: 1.5pt), text(font: mono, size: 0.86em, fill: krem)[FX]).

== Efekty

Každý efekt je takový, jaký prokazatelně použili The Beatles, Nine Inch Nails nebo Marilyn
Manson. Pedál napodobuje princip, ne konkrétní přístroj. Zdroje jsou v `docs/efekty.md`.

#tabulka(
  columns: (auto, auto, 1fr),
  [efekt], [druhy], [kdo ho použil],
  [vysílačka], [čistá, chrčivá], [Marilyn Manson, 2000: přepojená CB vysílačka místo mikrofonu],
  [zkreslení], [špína, naplno], [Nine Inch Nails: předzesilovač přebuzený do řady kompresorů],
  [kruhová modulace], [nízko, středně, vysoko], [Nine Inch Nails, 1994: Eventide H3500 a Zoom 9030],
  [pulzování], [pomalu, středně, rychle], [Marilyn Manson, 1996: Electro-Harmonix Pulse Modulator],
  [točící se repro], [pomalu, rychle], [Beatles, 1966: Lennonův hlas přes reproduktor Leslie],
  [zdvojení], [těsné, široké], [Beatles, 1966: ADT z Abbey Road (Ken Townsend)],
  [echo], [krátké, v rytmu, dlouhé], [Beatles, 1964: pásková ozvěna STEED],
  [dozvuk], [pokoj, komora, sál], [Beatles: ozvěnová komora Studia 2 v Abbey Road],
)

Echo *v rytmu* bere tempo otevřené písně, jinak tempo smyčky. Echo se posílá i do dozvuku,
jako v Abbey Road.

== Pískání

#pozor[Bez sluchátek se zvuk z beden vrací do mikrofonu, a když se ta smyčka zesílí, začne
to pískat. Pedál hlídá mikrofon: když je déle než půl druhé sekundy hlasitější než −6 dB,
sám se vypne a napíše proč. Je to záchranná síť, ne záruka. Začni s tiššími bednami,
mikrofon otoč od beden a s dozvukem a echem šetři.]

== Zpoždění a blok zvuku

Jak moc efekty zaostávají za hlasem, určuje hlavně velikost bloku, po kterých zvuk chodí do
zvukovky a z ní. Nastavuje se v `mistni.toml` (stačí smazat `#` před připraveným řádkem):

```toml
[zvuk]
blok = 128
```

#tabulka(
  columns: (1fr, auto),
  [`blok`], [zpoždění pedálu (emulace)],
  [nenastaveno], [53 až 84 ms],
  [256], [asi 30 ms],
  [128], [21 ms],
)

Menší blok je víc práce pro počítač; všech osm efektů naráz s blokem 128 vzalo v emulaci 6 %
jednoho jádra. Když to praská, blok zvětši. Na tvém počítači budou čísla jiná.

== Efekty na nahrávku

Pedál umí dát efekty i na hotovou nahrávku, bez zvukovky:

```sh
melo pedal --soubor zpev.wav --wav vysledek.wav --efekty zkresleni=naplno,dozvuk=komora
```

Výsledek obsahuje i suchý hlas a tři sekundy na doznění. Živě ze shellu se pedál pustí
příkazem `melo pedal` (#k("f") nebo #k("space") šlápne, #k("q") skončí).

// ==============================================================================

= Ze shellu <shell>

Každá funkce jde spustit i příkazem. `melo <příkaz> --help` ukáže všechny volby. Píseň jde
zadat číslem z obalu, názvem nebo názvem složky. Každý příkaz má i anglický název
(`melo chords` je totéž co `melo akordy`).

#tabulka(
  columns: (auto, 1fr),
  [příkaz], [co dělá],
  [`melo`], [rozhraní],
  [`melo zvuk`], [zvukový test: zařízení, tón, mikrofon po kanálech],
  [`melo init [cesta]`], [založí složku s daty],
  [`melo nova "název"`], [nová píseň s předvoleným postupem, tempem a taktem],
  [`melo pruvodce [název]`], [průvodce první písní],
  [`melo pisne`], [obal: písně podle stavu, další krok, rytmus],
  [`melo stav <píseň> <stav>`], [skica, rozestaveno, hotovo, odlozeno],
  [`melo nahled <píseň>`], [text s akordy nad slovy],
  [`melo posun <píseň> +1`], [posune píseň výš nebo níž, navrhne kapodastr],
  [`melo sekce <píseň> …`], [forma: přesun, postup podle nálady, délka, přidání, odebrání],
  [`melo smycka`], [smyčka nebo celá forma písně (`--pisen`), i do WAV (`--wav`)],
  [`melo tempo`], [naťukání tempa mezerníkem],
  [`melo postupy`], [postupy podle nálady],
  [`melo akordy [akordy]`], [akordy jako tabulatura (`--tonina`, `--pisen`, `--kapo`)],
  [`melo rozsah`], [změří pohodlný rozsah hlasu],
  [`melo ozvena`], [Ozvěna (`--hra`, `--prisnost`)],
  [`melo pedal`], [pedál živě, nebo na nahrávku (`--soubor`, `--wav`, `--efekty`)],
  [`melo zachyt "text"`], [poznámka na obal (`--typ nazev` nebo `tema`)],
  [`melo napady`], [týdenní průchod nápadů (`prirad`, `zahod`)],
  [`melo hra [hra]`], [psací hra v shellu],
  [`melo jazyk [cs|en]`], [ukáže nebo nastaví jazyk rozhraní],
)

// ==============================================================================

= Kde jsou data

Všechno je ve složce, kterou Melodílna hledá takhle: `melodilna.toml` v aktuálním adresáři nebo
nad ním, potom proměnná `MELODILNA_HOME`, nakonec `~/melodilna`.

#tabulka(
  columns: (1fr, auto),
  [co], [kde],
  [píseň (ChordPro)], [`pisne/<nazev>/pisen.cho`],
  [poznámky k písni], [`pisne/<nazev>/poznamky.md`],
  [nápady, soubor na měsíc], [`napady/2026-12.md`],
  [zápisy z psacích her], [`napady/dilna/`],
  [postupy podle nálady], [`postupy.toml`],
  [balíčky zadání], [`hry/*.txt`],
  [záznam cvičení], [`cviceni/sezeni.jsonl`],
  [společné nastavení, jazyk], [`melodilna.toml`],
  [tento počítač: zvukovka, blok, pedál], [`mistni.toml`],
  [SoundFont], [`zvuky/*.sf2`],
)

Písně jsou platné soubory ChordPro, otevře je i jiný program. Když je složka v gitu, Melodílna
po skončení nabídne commit, ale nic nevynucuje:

```sh
cd ~/melodilna && git init
```

// ==============================================================================

= Když něco nejde

#tabulka(
  columns: (auto, 1fr),
  [co se děje], [co udělat],
  [nic nehraje], [`melo zvuk` řekne, kam hraje. Jiné zařízení nastavíš v `mistni.toml` (`vystup`). S PipeWire vyber výchozí výstup v `pavucontrol` nebo `wpctl set-default`.],
  [mikrofon je slabý], [Přidej zesílení na zvukovce a zapoj mikrofon kabelem XLR, ne jackem.],
  [signál je na kanálu 2], [V `mistni.toml` pod `[zvuk]` nastav `vstup_kanal = 2`.],
  [rozhraní je anglicky], [`melo jazyk cs`, nebo #k("l") v nápovědě.],
  [pedál nejde zapnout], [Zpráva dole řekne proč. Většinou nehraje zvuk nebo nejde otevřít mikrofon; začni `melo zvuk`.],
  [pedál se sám vypnul], [Pískalo to. Ztlum bedny, otoč mikrofon od nich, uber dozvuk a echo a šlápni znovu.],
  [efekt je moc pozdě], [`blok = 128` v `mistni.toml`. U zkreslení a vysílačky otoč knob Mix k přehrávání.],
  [praská to], [Blok zvětši (256), nebo ho z `mistni.toml` smaž.],
  [Ozvěna hodnotí divně], [Vypni pedál (#k("f")) a zkontroluj, že mikrofon je na správném kanálu.],
  [macOS: mikrofon posílá nuly], [Nastavení systému → Soukromí a zabezpečení → Mikrofon: povol terminál a spusť ho znovu.],
)

// ==============================================================================

#pagebreak(weak: true)
#heading(numbering: none)[Rychlá karta]

#set text(size: 8.8pt)
#let karta(nadpis, ..radky) = block(breakable: false, below: 9pt, {
  text(font: sans, stretch: 75%, weight: "bold", size: 10pt, nadpis)
  v(-3pt)
  grid(
    columns: (13mm, 1fr),
    column-gutter: 4pt,
    row-gutter: 6pt,
    ..radky,
  )
})

#columns(2, gutter: 10pt)[
  #karta([Všude],
    [#k("tab")], [strana A a B],
    [#k("?")], [nápověda a pojmy],
    [#k("f")], [pedál],
    [#k("z")], [poznámka na obal],
    [#k("space")], [hrát, stop],
    [#k("0")], [na začátek],
    [#k("q")], [konec],
  )
  #karta([Obal],
    [#k("enter")], [otevřít píseň],
    [#k("n")], [nová píseň],
    [#k("p")], [průvodce],
    [#k("s")], [stav],
    [#k("r")], [projít poznámky],
    [#k("d")], [dílna textu],
  )
  #karta([Průvodce],
    [#k("→") #k("←")], [dál, zpět],
    [#k("x")], [přeskočit krok],
    [#k("esc")], [přerušit],
  )
  #karta([Píseň],
    [#k("e")], [psát, #k("esc") hotovo],
    [#k("ctrl+g")], [vložit akord],
    [#k("p")], [postup sekce],
    [#k("+") #k("-")], [výš a níž],
    [#k("<") #k(">")], [délka sekce],
    [#k("J") #k("K")], [přesun sekce],
    [#k("a")], [přidat sekci],
    [#k("t") #k("r")], [tempo ťukat, slovem],
    [#k("b")], [takt],
  )
  #colbreak()
  #karta([Strana B],
    [#k("1")], [smyčka],
    [#k("2")], [akordy],
    [#k("3")], [Ozvěna],
    [#k("4")], [pedál],
  )
  #karta([Smyčka],
    [#k("←") #k("→")], [nálada],
    [#k("t") #k("r")], [tempo],
    [#k("b") #k("d")], [takt, délka akordu],
    [#k("i") #k("m")], [nástroj, metronom],
  )
  #karta([Ozvěna],
    [#k("r")], [změřit rozsah],
    [#k("j") #k("k") #k("s")], [hra, přísnost],
    [#k("enter")], [kolo, dál],
    [#k("x") #k("esc")], [přeskočit, konec],
  )
  #karta([Dílna textu],
    [#k("enter")], [začít hru],
    [#k("m")], [bez mazání],
    [#k("space")], [označit řádek],
    [#k("c") #k("p")], [na obal, do písně],
  )
  #karta([Pedál],
    [#k("f")], [šlápnout],
    [#k("enter")], [efekt zap a vyp],
    [#k("←") #k("→")], [druh],
    [#k("+") #k("-")], [množství],
  )
]
