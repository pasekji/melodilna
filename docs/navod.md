# Návod: první píseň krok za krokem

Tenhle návod tě provede první písní od prázdné stránky ke skice, kterou jde zazpívat od začátku do
konce. Nepotřebuješ znát noty, akordy ani hudební pojmy. Všechno vybíráš poslechem a Melodílna za
tebe hlídá, aby akordy k sobě seděly.

Stejnou cestou tě vede průvodce v Melodílně. Spustíš ho příkazem

```sh
melo pruvodce "low tide kitchen"
```

nebo v rozhraní klávesou `p` na obalu (strana A). Průvodce má osm kroků. Dole vidíš „krok 3 z 8“
a klávesy: `→` dál, `←` zpět, `x` přeskočit, `esc` ukončit. Ukončit můžeš kdykoli, nic se
neztratí: příště ti průvodce nabídne pokračování přesně tam, kde jsi skončil.

V celém návodu je jedna vymyšlená ukázková píseň, „Low Tide Kitchen“. Texty píšeš anglicky, takže
i ukázka je anglicky.

## Než začneš

- Spusť `melo zvuk` a ověř, že slyšíš tón. Bez zvuku průvodce projdeš, ale neuslyšíš smyčku.
- Připrav si telefon s diktafonem. Melodílna zatím nenahrává, melodii si uložíš do telefonu.
- Když chceš, změř si napřed rozsah hlasu: `melo rozsah`. Průvodce pak v kroku 2 navrhne polohu,
  ve které se ti bude zpívat pohodlně.

## Krok 1: nálada

Melodílna ti nabídne tři nálady, třeba „melancholická“, „otevřená“ a „temná“. Každá je jiný
postup akordů, ale jména akordů nepotřebuješ: mezerníkem si nálady pouštíš dokola a posloucháš.

Vyber tu, která sedí k tomu, o čem chceš zpívat. Pro „Low Tide Kitchen“, píseň o tichém ránu
v kuchyni, sedí „otevřená“: zní jasně a klidně.

`j` a `k` (nebo šipky) přepínají mezi náladami, `→` vybere tu označenou a jde dál.

## Krok 2: poloha

Vybraná nálada hraje dokola. Teď hledáš, jak vysoko se ti bude zpívat. Brukej si potichu nad
smyčkou, jakoukoli melodii, a posouvej smyčku klávesami `+` (výš) a `-` (níž). Každé stisknutí je
malý krok.

Zastav se tam, kde se ti brouká bez námahy: nesípeš dole a nemusíš tlačit nahoře. Když máš
změřený rozsah hlasu, průvodce ti napíše, kam posun nastavit, ale rozhoduje tvoje ucho.

## Krok 3: téma

Deset minut psaní bez přemýšlení. Výchozí hra je „dopis, který neodešleš“: dostaneš anglické
zadání, třeba *Write a letter you will never send. To: your hometown.* a píšeš, co tě napadne.
Nemaž, neopravuj, neposuzuj. Hru můžeš před začátkem vyměnit (`j` a `k`), `enter` ji spustí.

Počítadlo pásky dole odpočítává čas. Když skončíš (`esc`), zápis se uloží a ty označíš mezerníkem
čtyři nejsilnější řádky. Nejsilnější neznamená nejhezčí: jsou to řádky, u kterých něco cítíš.

Z dopisu pro „Low Tide Kitchen“ vzešlo třeba tohle:

```text
the kettle sings before I do
salt on the window from the sea
you left the radio on low
I keep two cups out of habit
the tide goes out without a sound
```

Označené řádky:

```text
the kettle sings before I do
salt on the window from the sea
you left the radio on low
I keep two cups out of habit
```

## Krok 4: refrén

Refrén jsou řádky, které se v písni vracejí. Z označených vyber dva, které chceš zpívat pořád
dokola. Mezerníkem řádek vybereš nebo odebereš, `o` prohodí jejich pořadí.

```text
I keep two cups out of habit
the kettle sings before I do
```

## Krok 5: melodie refrénu

Smyčka hraje a refrén svítí velkým písmem. Zpívej ho nad smyčkou znovu a znovu. První pokusy
budou jiné než desátý, to je v pořádku: melodie se usazuje zpíváním, ne přemýšlením. Až se ti
začne opakovat stejně, nahraj si ji diktafonem v telefonu, ať ji zítra nemusíš hledat znovu.

## Krok 6: sloka

Sloka vypráví, refrén se vrací. Dopiš čtyři řádky sloky. Klávesou `e` otevřeš psaní, `esc` ho
zavře. Vpravo jsou zbylé označené řádky z kroku 3; klávesou `v` si vybraný vezmeš do sloky.

```text
salt on the window from the sea
you left the radio on low
the morning folds its paper wings
and no one calls to say hello
```

Pak sloku zpívej nad smyčkou stejně jako refrén a melodii si nahraj do telefonu.

## Krok 7: forma

Průvodce poskládá píseň: sloka, refrén, sloka, refrén. Druhá sloka je zatím prázdná s poznámkou,
že ji dopíšeš později. Na začátek každého řádku vloží akord podle zvoleného postupu, nic nepíšeš.
Pak zazní celá píseň s doprovodem. Zpívej s ní.

Takhle vypadá začátek v souboru (jméno akordu v hranatých závorkách je jen popisek, nemusíš ho
umět číst):

```text
{start_of_verse: sloka 1}
[C]salt on the window from the sea
[C]you left the radio on low
[C]the morning folds its paper wings
[C]and no one calls to say hello
{end_of_verse}
```

Každý řádek hraje jednou celý postup, proto každý začíná stejným akordem.

## Krok 8: hotovo

Skica je hotová. Na obalu je jako „rozestavěno“ a počítá se do dokončených skic. Průvodce ti
řekne, kolik skic zbývá do brány: další funkce nástroje (nahrávání, ladička a další) se otevírají
po třech dokončených skicách.

Klávesou `e` otevřeš píseň v editoru, `enter` tě vrátí na obal.

## Co dál

Píseň je obyčejný soubor `pisne/low-tide-kitchen/pisen.cho` a můžeš ji dál upravovat:

- **Úprava textu.** Na obalu píseň otevřeš klávesou `enter`, psaní klávesou `e`. Editor ukazuje
  jen text a řádky sekcí (`── sloka 2 ──`). Akord na místo kurzoru vložíš `ctrl+g`, hned ho
  uslyšíš. `esc` psaní uloží.
- **Druhá sloka.** V náhledu písně vyber `j` a `k` sekci „sloka 2“, otevři psaní a nahraď
  poznámku čtyřmi řádky.
- **Posun výš a níž.** V náhledu klávesy `+` a `-` posunou celou píseň o krok. Když vyjdou těžké
  hmaty, nástroj navrhne kapodastr.
- **Jiný postup pro sekci.** V náhledu vyber sekci a stiskni `p`. Vybereš náladu poslechem
  (mezerník přehraje) nebo si poskládáš vlastní postup z akordů, které k sobě sedí.
- **Délka sekce.** Klávesy `<` a `>` přidají nebo uberou jedno projetí postupu v sekci.
- **Přehrání.** Mezerník v náhledu přehraje celou píseň po sekcích. Ze shellu: `melo smycka --pisen 4`.

Kdykoli si nevíš rady s nějakým slovem, stiskni `?`: každý pojem tam má jednu větu a zvukovou
ukázku.
