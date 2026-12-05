# Pedál: efekty na zpěv

Pedál nahrazuje krabičku s efekty na hlas, kterou bys měl na zemi. Hlas z mikrofonu jde přes
efekty do beden. Šlápneš klávesou `f` kdekoli v rozhraní (kromě psaní textu), efekty
vybíráš na straně B pod klávesou `4` a ze shellu ho pustíš příkazem `melo pedal`.

Každý efekt je takový, jaký prokazatelně použili The Beatles, Nine Inch Nails nebo
Marilyn Manson. Zdroje jsou na konci. Pedál napodobuje princip, ne konkrétní přístroj:
zní „v tom duchu“, ne jako kopie desky.

(Anglicky: [effects.md](effects.md).)

## Zapojení

Suchý hlas, tedy bez efektů, jde do beden rovnou ze zvukovky. Na AudioBoxu GO to dělá knob
Mix (směs vstupu a přehrávání), bez zpoždění. Melodílna k němu přidává jen to, co vyrobí
efekty. Cesta přes počítač má totiž vždycky zpoždění a hlas o pár desítek milisekund
později by zněl jako ozvěna. Dozvuku a echu takové zpoždění nevadí, protože začínají
později i ve studiu.

Efekty, které mění samotný hlas (vysílačka, zkreslení, kruhová modulace, pulzování, točící se
repro), pouštějí do beden změněný hlas. Když ho chceš slyšet bez suchého hlasu pod ním, otoč
knob Mix k přehrávání a zapni „suchý hlas taky z Melodílny“ (`melo pedal --suchy`). Se
sluchátky je to nejlepší nastavení.

Zpoždění určuje hlavně velikost bloku, po kterých zvuk chodí do zvukovky a z ní. Nastavuje
se v `mistni.toml`:

```toml
[zvuk]
blok = 128
```

V emulovaném PipeWire se zvukovkou se dvěma vstupy (měřeno v jedné nahrávce vstupu
i výstupu) to vyšlo takhle:

| `blok` | zpoždění pedálu |
| --- | --- |
| nenastaveno (rozhoduje zařízení) | 53 až 84 ms |
| 256 | asi 30 ms |
| 128 | 21 ms |

Menší blok znamená víc práce pro počítač. Všech osm efektů naráz s blokem 128 vzalo
v emulaci 6 % jednoho jádra. Když to praská, blok zvětši. Na tvém počítači se čísla
budou lišit, emulace není skutečná zvukovka.

## Ochrana proti pískání

Bez sluchátek se zvuk z beden vrací do mikrofonu. Když se smyčka zesílí, začne to pískat.
Pedál proto hlídá mikrofon: když je déle než půl druhé sekundy hlasitější než −6 dB,
sám se vypne a řekne proč. Je to záchranná síť, ne záruka. Pomůže míň dozvuku a echa,
tišší bedny nebo mikrofon otočený od beden. Výstup pedálu navíc hlídá limiter, takže
nikdy nepřesáhne asi −3 dB.

## Efekty

Pořadí v tabulce je pořadí v řetězci: nejdřív efekty, které mění hlas, potom ty, které
přidávají jeho kopie.

| Efekt | Druhy | Kdo ho použil | Zdroj |
| --- | --- | --- | --- |
| vysílačka (CB rádio) | čistá, chrčivá | Marilyn Manson, Holy Wood (2000): přepojená CB vysílačka jako mikrofon | [9] |
| zkreslení | špína, naplno | Nine Inch Nails: předzesilovač Neve přebuzený do řady kompresorů Urei LA3; Trent Reznor dnes zpěv zkresluje jen trochu, pro zrnitost | [6], [7] |
| kruhová modulace | nízko, středně, vysoko | Nine Inch Nails: Zoom 9030 na zpěv, Eventide H3500 na konci „Closer“ (1994) | [6] |
| pulzování (tremolo) | pomalu, středně, rychle | Marilyn Manson, Antichrist Superstar (1996): Electro-Harmonix Pulse Modulator na zpěvu | [8] |
| točící se repro (Leslie) | pomalu, rychle | Beatles, 6. dubna 1966: Lennonův zpěv přes reproduktor Leslie z Hammondových varhan | [3] |
| zdvojení (ADT) | těsné, široké | Beatles, jaro 1966: ADT, které pro ně v Abbey Road vymyslel Ken Townsend | [1], [2] |
| echo (pásková ozvěna) | krátké, v rytmu, dlouhé | Beatles, 1964: pásková ozvěna STEED na zpěvu George Harrisona | [4] |
| dozvuk | pokoj, komora, sál | Beatles: ozvěnová komora Studia 2 v Abbey Road, nejslavněji na Lennonově zpěvu v „A Day in the Life“ | [5] |

### Vysílačka

Z hlasu zůstane jen střed (400 až 2 800 Hz, chrčivá jen 650 až 2 100 Hz) a ten se přebudí.
Producent Dave Sardy podle časopisu Mix nahrával Mansonovy vokály na Holy Wood i do
„přepojené CB vysílačky“ [9].

### Zkreslení

Druh **naplno** napodobuje to, co Sean Beavan v Sound On Sound popisuje jako Trentův zvuk
zkreslení: předzesilovač Neve 1073 do kompresoru Urei LA3, přes gate do dalšího LA3, někdy
čtyři LA3 „naplno“. Nahrávalo se rovnou zkreslené, bez čisté stopy [6]. Druh **špína**
odpovídá tomu, jak Trent Reznor popisuje svou dnešní práci se zpěvem: zkreslení jen
trochu, pro zrnitost [7].

### Kruhová modulace

Hlas se násobí jiným tónem (40, 160 nebo 600 Hz) a zní kovově. Beavan uvádí, že
krabičku Zoom 9030 používali často na efekty zpěvu s kruhovou modulací a zkreslením a že
hlas na konci „Closer“ s bzučením podobným kruhové modulaci dělali na Eventide H3500 [6].

### Pulzování

Hlas se v rytmu ztišuje a zesiluje měkkou obdélníkovou vlnou (3, 6 nebo 11 krát za
sekundu), až se rozseká na pulzy. Beavan v rozhovoru pro časopis EQ (červenec 1998)
říká, že zpěv v „Dried Up, Tied and Dead to the World“ z Antichrist Superstar jde přes
starý Electro-Harmonix Pulse Modulator [8].

### Točící se repro

Napodobuje reproduktor Leslie: trychtýř se točí, takže se hlas vlní ve výšce (Dopplerův
jev) i v síle. Rychlost se mění pozvolna jako u skutečného rotoru (pomalu 0,8 otáčky za
sekundu, rychle 6,7). Lennonův zpěv v druhé polovině „Tomorrow Never Knows“ šel
6. dubna 1966 přes reproduktor Leslie Hammondových varhan; technici kvůli tomu museli
zasahovat do zapojení [3].

### Zdvojení

Umělé zdvojení (ADT) vymyslel na jaře 1966 Ken Townsend v Abbey Road na Lennonovo přání,
aby Beatles nemuseli každý zpěv nahrávat dvakrát [1], [2]. Druhá kopie hlasu šla
z druhého páskového stroje obvykle o 8 až 12 ms později a oscilátor měnil jeho rychlost,
takže se zpoždění i výška lehce vlnily [1]. Pedál dělá totéž: kopie 8 ms (těsné) nebo
12 ms (široké) a pomalé vlnění. Na Revolveru (1966) je ADT na většině zdvojených
zpěvů [2]. Pozor: přes bedny přijde kopie navíc o zpoždění počítače později, takže
zdvojení zní volněji než ve studiu.

### Echo

Pásková ozvěna: opakování tmavnou a lehce se vlní jako páska. Krátké je 120 ms (slapback),
v rytmu trvá jednu dobu tempa smyčky nebo otevřené písně, dlouhé 420 ms. V Abbey Road
se tomu říkalo STEED: páska zpožďovala signál a posílala ho do ozvěnové komory se zpětnou
vazbou, takže se opakování vrstvila [4]. Na zpěvu George Harrisona v „Everybody's Trying
to Be My Baby“ (1964) je ho podle Marka Lewisohna obrovské množství [4]. Proto pedál
posílá echo i do dozvuku.

### Dozvuk

Ozvěnová komora Studia 2 v Abbey Road je bývalý protiletecký kryt: zvuk se pustí do
místnosti, odrazí se od tvrdých stěn a sloupů a mikrofony ho zachytí zpátky. Nejslavněji
je slyšet na Lennonově zpěvu v „A Day in the Life“ [5]. Pedál ji napodobuje algoritmem
Freeverb (Jezar at Dreampoint) se třemi velikostmi: pokoj, komora a sál.

## Co v pedálu není a proč

- **Vokodér.** Podle Stereogumu (citováno na Wikipedii) jde Mansonův hlas v druhé polovině
  „Cryptorchid“ přes vokodér [10]. Vokodér potřebuje druhý zvuk, kterým hlas „hraje“,
  a to je na pedál moc. Do budoucna by tím zvukem mohla být smyčka.
- **Chorus a posouvání výšky.** Beavan o Trentu Reznorovi říká, že na hlase chorus ani
  posouvání výšky nechce [6]. Do pedálu se tedy nedostaly jako efekty Nine Inch Nails.
- **Ladění hlasu (autotune).** Zakrylo by přesně to, co trénuje Ozvěna.

## Efekty na nahrávku

```sh
melo pedal --soubor zpev.wav --wav s-efektem.wav --efekty zkresleni=naplno,dozvuk=komora
```

Výsledek obsahuje i suchý hlas a tři sekundy na doznění. Bez zvukového zařízení funguje
taky.

## Nastavení

Efekty, druhy a množství se ukládají do `mistni.toml` (sekce `[pedal]`), protože co zní
dobře, záleží na místnosti a bednách. Pedál se po spuštění vždycky drží vypnutý, dokud
na něj nešlápneš.

```toml
[pedal]
hlasitost = 7
suchy = false
echo = { zapnuto = true, druh = "v-rytmu", mnozstvi = 4 }
dozvuk = { zapnuto = true, druh = "sal", mnozstvi = 4 }
```

## Zdroje

1. Abbey Road Studios: [Inside Abbey Road: Artificial Double Tracking](https://www.abbeyroad.com/news/inside-abbey-road-artificial-double-tracking-2530)
2. Wikipedie: [Automatic double tracking](https://en.wikipedia.org/wiki/Automatic_double_tracking) (cituje George Martin, *All You Need Is Ears*, 1979, a Mark Lewisohn, *The Complete Beatles Recording Sessions*, 1988)
3. The Beatles Bible: [Recording: Tomorrow Never Knows, 6. dubna 1966](https://beatlesbible.com/1966/04/06/recording-tomorrow-never-knows) (cituje Lewisohna)
4. Wikipedie: [Send tape echo echo delay](https://en.wikipedia.org/wiki/Send_tape_echo_echo_delay) (cituje Lewisohna a Kehew a Ryan, *Recording The Beatles*)
5. Abbey Road Studios: [Studio Two Echo Chamber #GearThatMadeUs](https://www.abbeyroad.com/news/studio-two-echo-chamber-gearthatmadeus-3114)
6. Sound On Sound: [Classic Tracks: Nine Inch Nails „Closer“](https://www.soundonsound.com/techniques/classic-tracks-nine-inch-nails-closer) (Sean Beavan)
7. Soundtoys: [Process: Nine Inch Nails](https://www.soundtoys.com/resource/process-nine-inch-nails/) (Trent Reznor)
8. MansonWiki: [Sean Beavan Interview, EQ, červenec 1998](https://manson.wiki/Interview:1998/07_Sean_Beavan_Interview_-_Analog_Abuse_%26_Digital_Depravity) (přepis rozhovoru)
9. Mix: [Blood on the Pavement](https://www.mixonline.com/recording/blood-pavement-375242) (Robert Hanson, 1. března 2001)
10. Wikipedie: [Antichrist Superstar](https://en.wikipedia.org/wiki/Antichrist_Superstar) (cituje Stereogum)
