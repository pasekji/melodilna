# Rozhodnutí

Rozhodnutí, která původní zadání (shrnuté v [design.md](design.md)) neřešilo. Každé jednou větou
s důvodem.

## Kostra a nástroje

- Crossterm se používá přes re-export `ratatui::crossterm`, aby ratatui, ratatui-textarea a aplikace sdílely jednu verzi.

## Zvukový test (M1)

- Testovací tón je A 440 Hz na jednu sekundu; WAV se zapisuje mono, 16 bitů, 48 kHz, protože to otevře každý přehrávač.
- Úroveň mikrofonu: pod −50 dB „ticho“, pod −26 dB „slabé“, jinak „v pořádku“; přesná nula znamená zablokovaný vstup a vypíše radu k povolení.
- Zařízení z `mistni.toml` se zkouší první, a když nejde otevřít, pokračuje se na `pipewire`, `pulse`, `default` a výchozí zařízení systému, aby zvuk hrál i při překlepu v nastavení.
- Zařízení v `mistni.toml` jde zadat krátce (`pipewire`), celým id (`alsa:pipewire`) nebo jménem, jak ho vypíše `melo zvuk`.
- Výstup se renderuje mono a do všech kanálů zařízení se kopíruje stejný signál; doprovod je jeden nástroj, stereo nic nepřidá.

## Hudební logika (M2)

- Obtížnost hmatu je číslo 1 až 5 se slovy lehký (1–2), střední (3) a těžký (4–5); barré mají 5, protože jsou pro začátečníka nejtěžší.
- Akordy bez otevřeného hmatu ve slovníku dostanou posuvný barré hmat (tvar E nebo A, nižší pražec vyhrává), aby šel každý akord ukázat a přehrát.
- Akordy, které k sobě sedí, jsou akordy tóniny bez zmenšeného akordu (nemá lehký hmat); v moll se přidává durový akord na páté stupni, protože ho většina písní v moll používá.
- Tónina písně se odhaduje z prvního akordu postupu; všechny vestavěné postupy začínají na domácím akordu.
- Po posunu se akordy píšou s béčky v tóninách, které se tak tradičně píšou (F, Bb, Eb… dur, Dm, Gm… moll), jinak s křížky; bez tóniny se použije obvyklý název (C#, Eb, F#, Ab, Bb).
- Kapodastr se navrhuje jen tehdy, když je některý hmat těžký a existuje poloha 1 až 7, kde jsou všechny hmaty lehké nebo střední; vybere se poloha s nejnižším součtem obtížnosti.
- Slova tempa: pomalu do 80 BPM (výchozí 70), středně 81–110 (výchozí 92), rychle od 111 (výchozí 126); hraje se v rozsahu 40–220 BPM.
- Naťukané tempo je průměr posledních nejvýš osmi ťuknutí; pauza delší než 2,5 s začíná měření znovu.
- Zápis „H“ se při čtení přijme jako B, ale vždy se vypisuje B, aby šlo vložit i český zápis.
- Výchozí postup nové písně je první postup v `postupy.toml` (po založení „melancholická“ Am F C G), takže si ho autor změní přeřazením souboru.

## Smyčka a metronom (M3)

- Vestavěný zvuk je vlastní malý syntezátor (drnknutá struna Karplus–Strong, piano ze šesti doznívajících harmonických, klik metronomu) místo fundsp: je to pár set řádků bez další závislosti, struna zní jako kytara lépe než obecná syntéza a každý hlas má předem alokovanou paměť, takže je bezpečný pro zvukové vlákno.
- Ladění struny dorovnává všepropustný filtr, takže výška tónu sedí do 5 centů při 44,1 až 96 kHz (ověřeno testem).
- Doprovod hraje akord na první dobu každého taktu (kytara drnkne od basové struny s odstupem 12 ms, piano 3 ms); rytmické vzory jsou podle zadání mimo fázi 1.
- Akord se pustí chvíli (20 ms) před dalším taktem, aby se údery nerozmazaly.
- Klik metronomu je krátký tón 1600 Hz na první dobu a 1100 Hz na ostatní doby; začíná plnou hlasitostí, takže jeho poloha jde ověřit na vzorek přesně.
- Časy událostí se počítají z čísla doby celočíselně (doba × 60 × frekvence / BPM, zaokrouhleno), takže se dlouhá píseň nerozjede.
- Engine má dvě místa pro vzory: hlavní (smyčka, forma, ukázka) a krátký náhled (akord při vkládání), aby šel akord slyšet i během hrající smyčky.
- Stop nechá znějící tóny rychle doznít místo useknutí, aby nelupalo.
- SoundFont hraje přes rustysynth s programem General MIDI 25 (ocelová kytara) nebo 0 (klavír); rustysynth zpracovává události po blocích 64 vzorků, takže doprovod ze SoundFontu je přesný jen na blok, klik metronomu zůstává přesný na vzorek.
- Z více souborů `.sf2` ve `zvuky/` se použije první podle abecedy.
- Rubato se ve fázi 1 nepoužívá: syntéza renderuje rovnou na frekvenci zařízení, takže není co převádět. Je to vědomý dluh do fáze 2: nahrávání přes smyčku bude potřebovat převod mezi frekvencí vstupu a výstupu (mohou se lišit) a s ním přijde rubato.
- `melo smycka` hraje na zařízení, dokud nestiskneš Enter; s `--wav` uloží dva průchody a 1,5 s doznění ve 48 kHz.
- Ladicí sestavení (`cargo build`) má `opt-level = 1`, protože zvuk bez optimalizací nestíhá a testy by běžely dlouho.

## Soubory a knihovna (M4)

- ChordPro se drží jako seznam řádků přesně tak, jak byly napsané; program přepisuje jen řádky, které mění, takže ručně upravený soubor projde tam a zpět beze změny.
- Vlastní údaje písně: `x_stav`, `x_postup`, `x_nalada`, `x_takty`, `x_opakovani`, `x_zalozeno`, `x_skica_dokoncena`; tempo, takt a tónina jsou ve standardních `{tempo}`, `{time}` a `{key}`, aby je viděly i jiné programy.
- Stav se do souboru píše česky s diakritikou („rozestavěno“), čte se i bez ní.
- Sekce intro a outro se zapisují jako `{start_of_intro}` a `{start_of_outro}`; ChordPro 6 vlastní názvy sekcí dovoluje.
- Soubor bez sekcí má jednu skrytou sekci se všemi řádky textu, takže jde přehrát i cizí ChordPro.
- Postup sekce se zapisuje do sekce hned za její začátek; bez něj sekce hraje postup písně z hlavičky.
- Postup vybraný pro sekci se posune do tóniny písně (dur postup v moll písni na paralelní dur), aby po posunu písně seděl k ostatním sekcím.
- Délka sekce se neodvozuje z počtu akordů v textu (vložené akordy jsou podnět k psaní, ne rozpis hraní): výchozí je jedno projetí postupu sekce na každý řádek textu (řádek se slovy nebo akordem, prázdné řádky se nepočítají) a sekce bez textu má jedno projetí.
- Délku sekce jde změnit v pohledu formy klávesami `<` a `>` (nebo `,` a `.`, které jsou na stejném místě anglické klávesnice) a ze shellu `melo sekce <píseň> --opakovat <sekce> --krat <N>`; zapíše se jako `{x_opakovani: N}` na začátek sekce a forma ukáže „ručně“. Návrat na výchozí hodnotu nastavení smaže, aby délka zase sledovala text.
- Nová píseň má sekce sloka 1 a refrén, postup a tónina z prvního postupu, tempo 92 a takt 4/4.
- Složka písně se jmenuje podle názvu bez diakritiky a mezer (`grey-morning`); obsazené jméno dostane číslo (`grey-morning-2`).
- Čísla písní na obalu jdou podle data založení; písně jde v příkazech zadat číslem, složkou nebo názvem.
- Dokončená skica je píseň, která poprvé přešla ze skici do stavu rozestavěno nebo hotovo; datum se zapíše do `x_skica_dokoncena` a počítá se do rytmu (týden je pondělí až neděle).
- Rytmus se nastavuje v `melodilna.toml` jako počet za týden nebo měsíc, výchozí je jedna skica týdně.
- Další krok písně je jedna věta odvozená ze stavu a obsahu (prázdný text, chybějící akordy, chybějící refrén, prázdné sekce).
- Soubory se zapisují přes dočasný soubor a přejmenování, aby pád programu nenechal rozepsanou píseň.
- Před uložením písně se porovná čas změny a obsah souboru na disku s verzí, která se načetla; rozhoduje obsah, protože čas může mít přesnost jen na sekundy a nový čas se stejným obsahem (`touch`, git checkout) nic neztrácí.
- Když se píseň mezitím změnila jinde, nic se nepřepíše: naše verze se uloží vedle jako `pisen.konflikt.cho` (další jako `pisen.konflikt-2.cho`), rozhraní to česky oznámí a otevře verzi z disku, aby další úpravy navazovaly na ni; sloučení dělá autor ručně.
- Smazaný soubor písně se při uložení zapíše znovu, protože tím se nic neztratí.
- Neplatné UTF-8 v ručně upraveném souboru se načte s náhradními znaky místo chyby.
- Záznam sezení zapisuje jen rozhraní (`melo` bez příkazu) při ukončení, a jen když se něco dělo; krátké příkazy ze shellu sezení netvoří.
- Commit se nabízí po ukončení rozhraní, jen když je složka v gitu a má změny; zpráva je „Melodílna: sezení <datum>“.
- Poznámky k písni (přiřazené nápady) jsou v `pisne/<nazev>/poznamky.md`.

## Záchyt (M5)

- Nápad je jeden řádek seznamu úkolů v Markdownu (`- [ ] datum čas · typ · text`), takže soubor jde číst a upravovat v jakémkoli editoru a GitHub ho ukáže jako zaškrtávací seznam.
- Přiřazený nápad se zaškrtne s odkazem na složku písně (`→ grey-morning`) a zapíše se do `pisne/<nazev>/poznamky.md`; text písně se nemění, aby sbírání zůstalo oddělené od psaní.
- Zahozený nápad se v souboru nemaže, jen přeškrtne s poznámkou „(zahozeno)“, aby nic nezmizelo nevratně.
- Ručně napsané řádky `- text` v souborech nápadů se berou jako otevřené nápady typu řádek.
- Týdenní průchod se na obalu připomene, když nejstarší otevřený nápad leží aspoň sedm dní; projít ho jde kdykoli.
- `melo zachyt` jen najde složku a připíše řádek (změřeno kolem 3 ms), nenačítá nastavení, zvuk ani rozhraní.

## Rozhraní (M6)

- Barvy: když terminál hlásí plné barvy (`COLORTERM=truecolor` nebo `24bit`), použijí se cílové odstíny; jinak základní paleta: černá, bílá (krémová), tmavě šedá (tlumená) a červená.
- „Velké“ slovo je tučné krémové, „malý“ popisek tlumený pod ním; terminál velikost písma neumí.
- Znaky ◎ ═ ○ ▶ ■ ◄ a rámečky mají v Unicode „nejednoznačnou“ šířku; počítá se s jedním sloupcem jako v západních terminálech a test hlídá, že každý řádek obrazovky má přesně šířku terminálu.
- Lišta magnetofonu ukazuje ve fázi 1 vždy dutou tečku a „páska stojí“ (nenahrává se); přehrávání se pozná podle inverzního „▶ PLAY“ a počítadlo pak ukazuje odehrané sekundy.
- Klávesy, které fungují všude mimo psaní textu: `tab` strana, `?` nápověda, `ctrl+o` nebo `z` poznámka na obal, `space` hrát a stop, `0` přetočit na začátek, `q` konec; `ctrl+o` funguje i při psaní textu.
- `ctrl+o` je zvolené proto, že ho nepoužívá ratatui-textarea a projde i Terminal.app bez rozšířeného protokolu klávesnice.
- Nápověda kláves pod rámečkem se zkrátí, když se nevejde; `?` vždy zůstane a nápověda ukáže všechny klávesy.
- Obal řadí písně podle stavu: rozestavěno, skica, hotovo, odloženo; čísla písní zůstávají podle data založení.
- Strana B má ve fázi 1 smyčku (a od M9 akordy); nastavení smyčky se neukládá, začíná z `melodilna.toml` a prvního postupu.
- Ukázka pojmu v nápovědě hraje jako hlavní vzor (zastaví smyčku), aby se dvě věci nepřekrývaly.
- Když zvuk nejde otevřít, rozhraní běží dál bez zvuku a v řádku nápovědy řekne proč.

## Skladba (M7)

- Editor ukazuje jen text s akordy v hranatých závorkách a hlavičku každé sekce jako řádek `── sloka 1 ──`; direktivy, komentáře a další metadata skryje a při uložení je vrátí na stejné místo (skrytý řádek si pamatuje, kolik viditelných řádků bylo před ním, konec sekce zůstává vždy za jejím textem), takže soubor bez úprav projde tam a zpět beze změny.
- Text mimo sekce se v editoru ukáže pod hlavičkou `── bez sekce ──`.
- Řádky hlaviček se v editoru nemění: když se změní, přibudou nebo zmizí, text se neuloží a editor zůstane otevřený s vysvětlením; sekce se přidávají a přesouvají v náhledu. Kdyby se v takovém stavu program ukončil, text se uloží vedle do `pisen.konflikt.cho`.
- Akord se do textu vkládá klávesou `ctrl+g` (g jako guitar): ratatui-textarea ji nepoužívá a funguje i v Terminal.app; vloží se další akord postupu sekce podle počtu akordů před kurzorem a hned zazní.
- Akordy v editoru jsou zvýrazněné tučně a podtržené; inverze zůstává vybranému řádku a hrajícímu akordu, jak chce zadání.
- Prázdná sekce má v editoru jeden prázdný řádek na psaní; když se nic nenapíše, soubor se nezmění.
- Změny písně v náhledu (posun, postup, tempo, takt, stav, sekce) se ukládají hned; text z editoru se uloží při `esc` a při ukončení programu.
- Vlastní postup se skládá z akordů tóniny písně (nejvýš osm), uloží se do sekce s náladou „vlastní“ a do `postupy.toml` se nepřidává; vlastní postupy do knihovny jdou přidat ručně v souboru.
- Postup z knihovny se při výběru pro sekci posune do tóniny písně, vlastní postup ne (už v ní je).
- Návrh kapodastru se ukáže v panelu formy po každém posunu, dokud se píseň znovu neposune.
- Odebrání sekce je jen v příkazu `melo sekce --odebrat`; v rozhraní jde text sekce smazat v editoru, aby se omylem neztratila celá sekce jednou klávesou.
- Nová píseň se po založení rovnou otevře; `space` ji přehraje celou s předvoleným postupem, tempem a taktem.

## Dílna textu (M8)

- Hry jsou tři vestavěné (smysly, dopis, deset názvů) s anglickými zadáními v kódu; soubory `hry/smysly.txt`, `hry/dopis.txt` a `hry/nazvy.txt` jejich zadání rozšiřují a každý jiný `.txt` v `hry/` je vlastní hra, jejíž řádky jsou rovnou zadání.
- Počítadlo pásky během hry počítá odehrané sekundy od 000; délka hry jde nastavit na 1 až 16 minut, aby se počítadlo nepřetočilo přes 999.
- Když čas vyprší, psaní se nepřeruší: objeví se poznámka a hru ukončí až `esc`, aby se nepřetrhla rozepsaná věta.
- Režim bez mazání blokuje Backspace, Delete, `ctrl+h/d/w/k/u/x` a klávesy s Alt; pohyb kurzorem zůstává.
- Celý zápis ze hry se uloží do `napady/dilna/<datum>-<hra>.md`, aby se nic napsaného neztratilo; prázdná hra se neukládá.
- Označené řádky jdou do záchytu jako nápady typu řádek, nebo na konec vybrané písně pod komentář `{comment: z dílny}` mimo sekce, takže nezmění formu, dokud je autor nepřesune.
- V příkazu `melo hra` se píše po řádcích na standardní vstup (konec Ctrl+D) a silné řádky se vyberou čísly; režim bez mazání v shellu není, protože řádkový vstup mazání neumí zakázat.

## Akordy na straně B (M9)

- Strana B má dvě obrazovky přepínané klávesami `1` (smyčka) a `2` (akordy), protože písmena slouží nastavení smyčky.
- Akordy k písni jsou akordy tóniny písně vybrané na obalu, od nejlehčích hmatů; přepíná se klávesou `p` mezi slovníkem a písní.
- Kapodastr jde nastavit 0 až 7; tabulatura pak ukazuje tvar, který se hraje, s pražci počítanými od kapodastru, a vedle, jak akord zní.
- Akord zazní přes náhledové místo enginu, takže jde přehrát i během hrající smyčky.

## Zvukové zařízení

- Ve zdrojích rustysynth 1.3.7 jsem ověřil, že `note_on`, `note_off` a `render` pracují s předem alokovanými hlasy a bloky; alokuje jen při načtení SoundFontu, které běží mimo zvukové vlákno.
- Nativní PipeWire je volitelná feature `pipewire` (`cargo build --features pipewire`); cpal pak PipeWire použije sám, když běží, jinak zůstane u ALSA.
- Mikrofon je jeden kanál vstupu, ne průměr všech: zvukovka se dvěma vstupy (AudioBox GO) je posílá jako dva kanály a průměr by hlas ztišil o polovinu a přimíchal šum druhého vstupu. Na emulovaném PipeWire s hlasem jen v kanálu 1 kolem −39 dB průměr spadl pod práh ticha detekce a měření rozsahu nic neslyšelo, samotný kanál prošel. Výchozí je kanál 1, jiný se nastaví v `mistni.toml` jako `vstup_kanal` (počítá se od 1).
- Když nastavený kanál zařízení nemá a nabízí víc kanálů při stejné frekvenci a formátu, otevře se s nimi; jinak se použije kanál 1 a `melo zvuk` to řekne.
- `melo zvuk` ukáže úroveň každého kanálu (prvních osm), označí mikrofon a poradí: signál na jiném kanálu, slabý signál (zesílení, kabel XLR místo jacku), přebuzení od špičky −0,2 dB.
- Na Linuxu `melo zvuk` řekne, které zařízení je výchozí v PipeWire (přes `wpctl inspect`), protože zařízení `pipewire` jen přeposílá do výchozího. Bez `wpctl` tenhle řádek chybí.
- Když cvičení nic neuslyší a mikrofon je slabý, řekne to jednou za kolo (a `melo rozsah` místo obecné hlášky), aby slabý vstup nevypadal jako špatně trefený tón.
- Ozvěna s bednami bez sluchátek: přehrávka končí sekundou ticha a poslech začne o 0,25 s později, takže dozvuk z beden se do poslechu nedostane. Ověřeno na emulovaném PipeWire, kde mikrofon slyšel bedny naplno: kolo bez zpěvu dalo deset krát „neslyšel jsem“.

## Průvodce první písní (P1)

- Stav průvodce je v písni jako jedna direktiva `{x_pruvodce: krok=3; nalada=...; postup=Am F C G; posun=2; hra=dopis; zapis=...; oznacene=...; refren=...; sloka=...}`: formát `klíč=hodnota` je čitelný i v jiném editoru; seznamy dělí `|` a znaky `; | = { } %` a konec řádku se zapisují jako `%3B` a podobně, aby direktiva zůstala jedním čistým řádkem ChordPro bez vnořených složených závorek.
- Průvodce pracuje s obyčejnou písní založenou jako nová skica; zvolený postup, nálada a tónina (včetně posunu polohy) se zapisují rovnou do hlavičky písně, takže rozdělaná píseň jde kdykoli přehrát i otevřít v editoru.
- Postup se pamatuje ve své původní tónině spolu s posunem, takže návrat ke kroku poloha neztrácí přesnost opakovaným posouváním.
- Ve formě (krok 7) začíná každý řádek prvním akordem postupu, protože jeden řádek je jedno projetí postupu (pravidlo délky sekce); vložený akord tak odpovídá tomu, co zní.
- Druhá sloka je prázdná s poznámkou `{comment: tuhle sloku dopíšeš později}`; druhý refrén je kopie prvního, protože model písně zatím nezná odkaz `{chorus}`.
- Sestavení formy nahradí sekce písně, takže se dá zopakovat (návrat a znovu dopředu) se stejným výsledkem; dokud má píseň `x_pruvodce`, patří průvodci.
- Přeskočený krok dostane výchozí hodnotu: první postup knihovny, posun 0, nejvýš čtyři označené řádky, prázdný refrén a prázdná sloka.
- Brána do fáze 2 jsou tři dokončené skici (zadání, oddíl 9); průvodce ukáže, kolik jich zbývá.

## Průvodce: kroky (P2)

- Každý krok je jedna obrazovka: nahoře název kroku, pod ním jedna věta, co udělat, a pod tím jedna hlavní akce; klávesy kroku jsou v řádku pod nimi.
- Krok 1 nabízí první tři postupy knihovny s různou náladou, aby výběr byl předvídatelný a šel ovlivnit pořadím v `postupy.toml`.
- Kroky 2 a 5 pustí smyčku samy při vstupu, krok 7 přehraje celou píseň; jinde se smyčka pouští mezerníkem.
- Krok 3 používá dílnu textu (stejné hry, editor a uložení zápisu do `napady/dilna/`); hra se dá v kroku vyměnit a časovač je vždy deset minut. Pátý řádek označit nejde, čtyři stačí.
- Rozepsaná hra se při přerušení uloží do průvodce a po návratu se pokračuje označováním řádků z toho, co je napsané; časovač by po přestávce stejně neměl smysl.
- Refrén v kroku 5 je „velkým písmem“ jako tučné verzálky uprostřed obrazovky, protože terminál větší písmo neumí.
- Pořadí dvou řádků refrénu se mění klávesou `o` (prohodit), dva řádky jiné pořadí nemají.
- Ve sloce (krok 6) se zbylé označené řádky berou klávesou `v`; psaní se otevírá `e` a zavírá `esc` jako v editoru písně.
- Na obalu otevírá průvodce klávesa `p`, jak chce zadání; průchod poznámek se proto přesunul na `r`.

## Průvodce: ovládání (P3)

- `melo pruvodce [název]` otevře rozhraní rovnou v průvodci: název písně s rozdělaným průvodcem v něm pokračuje, jiný název založí novou píseň (obsazené jméno složky dostane číslo), bez názvu se nabídne rozdělaný průvodce nebo se zeptá na název.
- Klávesy průvodce: `→`, `l` nebo `enter` dál, `←` nebo `h` zpět, `x` přeskočit, `esc` ukončit; při psaní textu patří všechny klávesy textu a `esc` psaní ukončí.
- „Krok X z 8“ je první položka řádku kláves pod rámečkem; lišta magnetofonu zůstává páskou (počítadlo, PLAY, STOP).
- Ukončení průvodce (`esc`), konec programu (`q`, `ctrl+c`) i každý přechod mezi kroky uloží stav do písně; po dokončení se průvodce už vrátit nedá, píseň je obyčejná a upravuje se v editoru.

## Ozvěna: detekce výšky tónu (O1)

- Rozhodnutí autora: Ozvěna (cvičení hlasu) se staví hned po fázi 1, mimo pořadí fází ze zadání, kde patřila do fáze 3; `docs/design.md` to tak popisuje.
- Detekce výšky je YIN, ne McLeod (MPM): jistota vychází přímo z normalizované rozdílové funkce, postup jde krok po kroku přečíst a v testech drží přesnost do 5 centů i s vibratem, šumem a vyššími harmonickými.
- Detektor pracuje na blocích dlouhých dvě nejdelší periody (asi 33 ms) s posunem o polovinu bloku; blok pod hlasitostí −42 dB (RMS 0,008) je ticho a nehodnotí se, stejně jako blok s jistotou pod 0,6.
- Tón ve zpěvu je souvislý úsek s výškou; končí pauzou delší než 120 ms nebo posunem o víc než 0,7 kroku, který vydrží aspoň tři rámce; úseky kratší než 150 ms se nepočítají.
- Výška tónu je medián prostřední části úseku: prvních 25 % (nasazení) a posledních 20 % (konec) se odřízne.
- Odchylka od cíle se počítá nezávisle na oktávě (vždy mezi −600 a +600 centy), takže hlubší ani vyšší hlas není trestaný.

## Rozsah hlasu (O2)

- Rozsah je v `melodilna.toml` jako `[hlas]` s čísly tónů MIDI `nejnizsi` a `nejvyssi`; uložení přepíše jen tuto část souboru a zbytek (i komentáře) nechá.
- Měření bere nejdelší držený tón ze čtyř sekund poslechu; konce se zaokrouhlí dovnitř (dolní nahoru, horní dolů), aby zůstaly pohodlné, a rozsah užší než čtyři kroky se nepřijme.
- Bez měření se používá opatrný rozsah G3 až E4 (55 až 64), kde se pohodlně zpívá většině hlasů; hlubší hlasy zpívají o oktávu níž a hodnocení to přijme.
- Rozsah se ukazuje slovy (úzký, střední, široký) a názvy tónů s oktávou malým písmem („rozsah · A2 až E4“), tóny anglicky jako v tabech.
- Průvodce v kroku poloha posune píseň tak, aby střed typické melodie (domácí tón a čtyři kroky nad ním) padl doprostřed rozsahu; oktáva se nepočítá, protože každý zpívá ve své; posun je nejvýš šest kroků a při shodě vyhrává menší. Navrhne ho jen při prvním vstupu do kroku (dokud je posun nulový), pak rozhoduje ucho.
- `melo rozsah` běží v shellu: Enter spustí poslech, nástroj vypisuje živě slyšený tón a nakonec rozsah uloží.

## Ozvěna: hry (O3)

- Úlohy generuje nástroj uvnitř rozsahu: ozvěna je řada 1 až 5 tónů, kde se každý další liší nejvýš o povolený skok; výtah a najdi tón skáčou od tónu předchozí úlohy; střídačka střídá dva tóny vzdálené nejvýš o povolený skok. Se stejným semínkem vyjdou stejné úlohy.
- Tóny řady znějí 0,8 s; střídačka hraje čtyři dvojice s tóny 0,8, 0,65, 0,5 a 0,4 s.
- Rozpor v zadání: střídačka má zpívat „zároveň“, ale vstup a výstup nemají běžet současně. Drží se pravidlo bez sluchátek: nástroj zahraje dvojici, ztichne a uživatel ji zazpívá hned po ní; vyhodnocuje se po každé dvojici a každá další je rychlejší.
- Výtah je zásah, když tón vydrží v pásmu dvě sekundy (dá se na to 12 s); najdi tón je zásah, když nalezený tón vydrží sekundu (dá se na to 20 s). Krátká mezera do 150 ms (nádech, lupnutí) držení nepřeruší.
- Tóny řady se v nahrávce přiřazují popořadě: první zazpívaný tón k prvnímu cíli; nezazpívaný tón je „neslyšel jsem“.
- Přísnost volná ±50, střední ±35, přísná ±20 centů; výchozí je volná.

## Ozvěna: kolo (O4)

- Kolo má 10 úloh; počítadlo pásky ukazuje číslo úlohy v kole.
- Obtížnost: začíná se jedním tónem a skoky nejvýš o dva kroky; po zásahu ozvěna přidá tón do řady (do pěti), pak a v ostatních hrách se zvětší povolený skok (do dvanácti kroků); po dvou chybách v řadě se ubere stejným způsobem, nikdy pod jeden tón a skok o jeden krok.
- Počítá se jen první pokus o úlohu; opakování po chybě je cvičení a sérii ani obtížnost nemění.
- Přeskočená úloha se počítá do deseti, ale sérii ani obtížnost nemění.
- Poznámka na konci kola říká, jaké skoky seděly nejvíc (blízko u sebe do dvou kroků, střední do pěti, velké od šesti) a když to ujíždělo jedním směrem, kterým; nikdy nehodnotí člověka.
- Kolo se zapíše do `cviceni/sezeni.jsonl` jako samostatný řádek s polem `ozvena` (hra, přísnost, sekundy, počet úloh, nejdelší série); obyčejná sezení to pole nemají.

## Ozvěna: ovládání (O5)

- Ozvěna je na straně B pod klávesou `3` (původně `5`, mezera po 2 ale mátla): výběr hry (`j` `k`), přísnosti (`s`), změření rozsahu (`r`) a `enter` začne kolo; během kola `enter` dál, `space` znovu přehrát, `x` přeskočit, `esc` konec kola.
- `melo ozvena` otevře rozhraní rovnou na Ozvěně; s `--hra` kolo hned začne (bez změřeného rozsahu nejdřív nabídne měření). `melo rozsah` měří v shellu, v rozhraní měří klávesa `r` stejně.
- Mikrofon se otevře se začátkem kola a zůstane otevřený; co uslyší, zatímco nástroj hraje (a 0,25 s po tom), se zahodí, takže nástroj nikdy neposlouchá sám sebe a sluchátka nejsou potřeba.
- Cílové tóny hraje vestavěné piano bez ohledu na zvolený nástroj doprovodu; doprovod si svůj nástroj nastaví při každém spuštění.
- Živý ukazatel výšky je vodorovná čára od −100 do +100 centů s vyznačeným pásmem přísnosti a tečkou na zpívaném tónu, pod ní velké slovo nízko, sedí nebo vysoko a malým písmem centy a jak dlouho je tón držený.
- Když mikrofon dává jen nuly, Ozvěna ukáže stejnou hlášku o povolení mikrofonu jako `melo zvuk`.
- Nové pojmy v nápovědě: tón, rozsah, interval a cent (cent se ukazuje malým písmem u odezvy).

## Dva jazyky rozhraní

- Rozhraní mluví česky nebo anglicky; jazyk vybírá `MELO_LANG`, pak `[rozhrani] jazyk` v `melodilna.toml`, pak jazyk systému (české locale dává češtinu, jiné angličtinu). Bez ničeho z toho angličtina, protože nástroj může používat kdokoli.
- Přepíná se klávesou `l` v nápovědě nebo `melo jazyk cs|en`; volba se uloží do `melodilna.toml`, aby platila i na dalším počítači se stejnou složkou.
- Texty jsou v kódu vedle sebe (`tr!("česky", "English")`), ne v překladových souborech: nástroj je malý, dva jazyky stačí a autor tak vidí obě znění na jednom místě.
- Data zůstávají česká v obou jazycích: názvy souborů a složek, klíče nastavení, direktivy ChordPro (`x_stav`, `x_nalada`) a slova v nich. Složka tak funguje stejně, ať ji otevře kdokoli; čtení přijímá i anglická slova.
- Vestavěné nálady a jejich věty se ukazují v jazyce rozhraní, i když jsou v souboru česky; vlastní nálady se ukazují tak, jak je autor napsal.
- Podpříkazy a volby mají české názvy a anglické přezdívky (`melo akordy --tonina` = `melo chords --key`). V angličtině nápověda i chybové hlášky ukazují anglické názvy, české fungují dál.
- Hra Ozvěny střídačka se anglicky jmenuje seesaw (název „back and forth“ se nevešel do sloupce); `alternate` funguje také.
- Zadání psacích her zůstávají anglicky v obou jazycích, protože texty písní jsou anglické (beze změny).

## Audit

- Automatický commit v datové složce (`melo` po uložení) commituje jen tuto složku (`git commit -- .`), aby nikdy nesebral změny jinde v nadřazeném repozitáři.
- `NO_COLOR` vypne barvy: rozhraní pak zvýrazňuje inverzí a tučným písmem.

## Pedál na hlas

- Efekty byly v zadání mimo rozsah; autor si je v prosinci 2026 výslovně vyžádal jako náhradu fyzického pedálu, takže vznikly mimo pořadí fází jako Ozvěna.
- Pedál má jen efekty, které Beatles, Nine Inch Nails nebo Marilyn Manson prokazatelně použili na hlas, se zdroji v `docs/efekty.md`; autor chtěl, aby to bylo doložené.
- Chorus a posouvání výšky v pedálu nejsou, protože je Trent Reznor podle Seana Beavana na hlase odmítá; vokodér ne, protože potřebuje druhý nosný zvuk; ladění hlasu ne, protože by zakrylo to, co trénuje Ozvěna.
- Suchý hlas jde ze zvukovky (knob Mix) a pedál přidává jen efekty, protože cesta přes počítač má zpoždění a zpožděný suchý hlas by zněl jako ozvěna; efekty, které mění samotný hlas, pouštějí změněný hlas a volba `suchy` přidá i čistý (sluchátka).
- Na pedál se šlape klávesou `f` odkudkoli kromě psaní, jako na šlapku; po spuštění je vždycky vypnutý, aby nezačal nečekaně pískat.
- Nastavení pedálu je v `mistni.toml` (`[pedal]`), protože co zní dobře, záleží na místnosti a bednách.
- Ochrana proti pískání vypne pedál, když je mikrofon déle než 1,5 s hlasitější než −6 dB, a výstup hlídá limiter na −3 dB; zpěv na rozumném zesílení takovou úroveň nedrží.
- Velikost bloku zvuku jde nastavit (`blok` v `mistni.toml`); bez nastavení rozhoduje zařízení, protože malý blok na slabém počítači praská, a pro pedál dokumentace doporučuje 128 (zpoždění v emulaci z 53 na 21 ms).
- Mikrofon jde do enginu přes `rtrb` s polštářem 128 vzorků, který se po výpadku zdvojí (nejvýš 0,1 s), a přebytky se zahazují, takže se zpoždění nesčítá, když se hodiny vstupu a výstupu rozejdou.
- Echo „v rytmu“ bere tempo otevřené písně, jinak tempo smyčky.
- Efekt echo se česky jmenuje „echo“, protože „ozvěna“ je hra; anglicky „tape echo“, protože „Echo“ je anglický název hry.
- U efektů rozhraní ukazuje jen interpreta a rok, názvy písní jsou jen v dokumentaci, aby je neobsahovaly testy a snapshoty.
- Ukázky efektů ve slovníčku zpívá hlas vyrobený syntézou (samohláska „a“ na čtyřech tónech), takže nepotřebují žádnou nahrávku.

## Příručka

- Příručka je v Typstu (`docs/prirucka/prirucka.typ`), protože je to textový soubor, který jde verzovat vedle kódu, a vysází se jedním příkazem bez TeXu; PDF vzniká při vydání a přikládá se k němu.
- Příručka je česky jako ostatní dokumentace; anglicky čtoucí má README a `docs/guide.md`.
- Fonty IBM Plex (SIL OFL 1.1) jsou přibalené v `docs/prirucka/fonts/`, aby příručka vypadala všude stejně; znaky, které Plex Mono nemá (◎ ○ ▶ ■ ▲ ▼), bere sazba z DejaVu Sans Mono, kterou má Typst vestavěnou.
- Obrázky obrazovek v příručce jsou tytéž SVG jako v README (`assets/screenshots/*-cs.svg`), takže se obnovují spolu s nimi.
- Klávesy jsou v příručce sázené jako v rozhraní, krémové na černé; červená je jen u varování před pískáním, stejně jako v rozhraní jen u chyb.
