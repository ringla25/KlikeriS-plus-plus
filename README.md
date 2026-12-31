<p align="center"><img src="data/nova/omoti/baner.png" alt="KlikeriS++" width="800"></p>

# KlikeriS++

Nova verzija kviza **„Upotrebi klikere“** (KlikeriS, Kvark Media i Dečja televizija, 2002) za Linux, Windows i Android.
Napisana je ispočetka u Rustu i crta preko biblioteke SDL3, bez drugih Rust paketa.

> **Potreban je originalni disk iz 2002. ili njegova `.iso` slika.** Bez toga igra ne može da se instalira.
> Slike, glasovi, snimci i pitanja iz originala nisu ni u ovom repozitorijumu ni u instalerima: instaler ih prepisuje sa tvog diska.

**[Preuzmi instaler](../../releases/latest)** · **[Pogledaj trejler](trejler/KlikeriS++-trejler.mp4)**

| Mini igre | Pažnja: boja ili reč |
|---|---|
| ![Meni sa mini igrama](slike/mini-igre.png) | ![Boja ili reč](slike/boja-ili-rec.png) |
| **Igra u društvu** | **Na telefonu** |
| ![Igra u društvu](slike/drustvo.png) | ![Raspored za telefon](slike/telefon.png) |

## Šta je ovo, konkretno

Originalni program je iz 2002, pisan za Windows tog doba i sliku 800×600. KlikeriS++ čita njegove podatke sa diska i igra isti kviz po istim pravilima, ali svojim kodom. U instaleru biraš jednu od dve verzije:

| | Originalni remake | Puna verzija |
|---|:---:|:---:|
| Svih pet nivoa, pitanja, glasovi i snimci iz 2002. | da | da |
| Široki prikaz, oštrija slika, ceo ekran | da | da |
| Podešavanja, pauza, ponavljanje pitanja, filteri starog televizora | da | da |
| 131 novo pitanje i nove tvrdnje za BumBam | | da |
| 28 mini igara: pamćenje, logika, pažnja, prostor, reči, brojevi, šah… | | da |
| Igra u društvu za jednog do pet igrača, sa originalnom tablom i najavama voditelja | | da |
| Džojstik, filteri boja, krupan i uspravan raspored | da | da |
| Lista deset najboljih i pozadinska muzika | | da |

Nova pitanja nemaju glas. Glas voditelja u igri je samo originalni.

## Instalacija

**Windows:** pokreni `KlikeriS++-2.2.1-Windows.exe` i pokaži mu disk ili `.iso`. Instaler nije potpisan, pa Windows može da prikaže upozorenje; otisak fajla je u `SHA256.txt`.

**Linux** (x86-64, glibc 2.34 ili noviji):

```bash
sh KlikeriS++-2.2.1-Linux.run
```

**Android** (7 ili noviji, 64-bitni ARM): gotov APK se ne deli, jer bi sadržao originalnu igru. Praviš ga na svom računaru: na kraju instalacije klikni **TELEFON**, ili kasnije pokreni `klikeri --apk`. Fajl od oko 370 MB nastaje u Preuzimanjima; prebaci ga na telefon i instaliraj. Samo je za tebe, nemoj ga deliti.

Tasteri i opcije su u [CITAJ-ME.txt](CITAJ-ME.txt).

### Šta je provereno

- Linux: instalacija, pokretanje igre i pravljenje APK-a, i na sistemu sa starijim glibc 2.41. Nadogradnja i uklanjanje provereni su u verziji 2.0.0.
- Windows: tiha instalacija, pokretanje igre i uklanjanje, ali kroz Proton, ne na pravom Windowsu.
- Android: 2.0.0 na Androidu 9 za x86 u virtuelnoj mašini. **Verzije 2.1.0, 2.2.0 i 2.2.1 nisu isprobane ni na jednom Android uređaju**: ni zvuk, ni sistemska tastatura, ni okretanje ekrana.

## Istorija verzija

Svaka verzija ima svoju oznaku, pa možeš da pogledaš ili preuzmeš kod baš te verzije. Instaleri postoje za 2.0.0 i 2.2.1.

| Verzija | Datum | Šta je novo |
|---|---|---|
| [2.2.1](../../tree/v2.2.1) | 28.12.2026. | ispravljena tri pogrešna odgovora |
| [2.2.0](../../tree/v2.2.0) | 27.12.2026. | ponuđeni odgovori su dugmad, igra u društvu izgleda kao kviz, izbor mini igara, zagonetke svaki put kreću iz drugog rasporeda, uputstva za daljinski na TV-u |
| [2.1.0](../../tree/v2.1.0) | 27.12.2026. | džojstik, krupan i uspravan raspored, filteri i efekti, najave voditelja u igri u društvu, teži tragovi u igri Pogodi reč |
| [2.0.0 za Android TV](../../tree/v2.0.0-androidtv) | 26.12.2026. | upravljanje daljinskim |
| [2.0.0](../../tree/v2.0.0) | 25.12.2026. | prva javna verzija: puna verzija i originalni remake, instaleri, Android |
| [1.1.0](../../tree/v1.1.0) | 24.12.2026. | prva nativna verzija za Linux (samo kod) |

Lične verzije su imale i slike i pitanja iz igre „Imaš li kefalo“, sličice iz drugih igara i AI glas. To pripada drugima, pa nije ni u repozitorijumu ni u instalerima; igra radi i bez toga. Kod koji to koristi je ostao, a spisak izostavljenih fajlova je u [.gitignore](.gitignore).

## Prevođenje iz koda

```bash
cargo build --release
```

Treba Rust i SDL3 (`libSDL3.so`). Podaci sa diska idu u `data/disk` (folderi `SLIKE`, `ZVUK`, `ANIMA` i `KLIKERIS.EXE`); instaler ih sam složi, a drugi folder sa podacima zadaje se sa `--podaci`. Testovi (`cargo test --release`) traže te podatke. Oba instalera pravi `tools/instaler/napravi.sh`, u Dockeru, a bez njega `licni.sh` i `licni_win.sh` u istom folderu. Prazan paket za Android može da se napravi i bez NDK-a i Dockera: `android/bez_ndk.sh`.

## Prava i zasluge

- **Original:** Kvark Media i Dečja televizija, 2002. Ovo je ljubiteljska i besplatna verzija, nije povezana sa njima i oni je nisu odobrili. Ime, pravila i izgled su njihovi. Ako ste nosilac prava i nešto vam smeta, otvorite [issue](../../issues).
- **Kod i nove slike:** autor zadržava prava dok ne izabere licencu. Rađeno uz pomoć veštačke inteligencije (Claude).
- **Fotografije** uz nova pitanja: Wikimedia Commons, isečene na meru table. Autor, licenca i adresa svake su u [data/nova/izvori-slika.txt](data/nova/izvori-slika.txt).
- **Muzika:** nova kompozicija, u izvođenju modela [ACE-Step 1.5](https://github.com/ace-step/ACE-Step-1.5) (MIT). Tonovi u mini igrama: zvučna banka FluidR3 (MIT).
- **Slova:** Boogaloo, Comic Relief, Belleza, Antonio, Sorts Mill Goudy, Bevan i Krona One (SIL OFL), Permanent Marker (Apache 2.0), DejaVu Sans. Licence su u [tools/pismo](tools/pismo).
- **Šahovski problemi:** [Lichess](https://database.lichess.org) (CC0).
- **[SDL3](https://www.libsdl.org)** (zlib). Tabele kodova za stari Microsoft MPEG-4 video preuzete su iz [FFmpeg-a](https://github.com/FFmpeg/FFmpeg) (LGPL 2.1+); dekoder je svoj.

## In English

A from-scratch Rust/SDL3 remake of a 2002 Serbian children's quiz, for Linux, Windows and Android. **You need the original disc or its ISO**: nothing from the original is included here, and the installer copies it from your own disc. The game is in Serbian only.
