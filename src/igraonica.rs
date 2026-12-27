//! Prozor mini igara: izbor, tabla sa brojacem, pravilima i slikom cilja, i liste najboljih.
//! Koordinate su u sredisnjem panelu Klikera (518x390).
use crate::igra::{Crtez, Taster};
use crate::krugovi::{Krugovi, Vrsta};
use crate::liste::{datum, sredi_ime, Liste, Upis, IME_NAJVISE};
use crate::logika::*;
use crate::mini::Mini;
use crate::ploca::*;
use crate::sah::Sah;
use crate::table::*;
use crate::zadatak::{Ishod, Zadatak};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mera {
    Potezi,
    Sekunde,
    Bodovi,
}
impl Mera {
    pub fn manje_je_bolje(self) -> bool {
        self != Mera::Bodovi
    }
    pub fn ime(self) -> &'static str {
        ["Potezi", "Vreme", "Bodovi"][self as usize]
    }
    pub fn pisi(self, r: u32) -> String {
        if self == Mera::Sekunde { format!("{}:{:02}", r / 60, r % 60) } else { r.to_string() }
    }
}
pub struct Opis {
    /// stalna oznaka pod kojom se cuvaju rezultati
    pub kljuc: &'static str,
    pub ime: &'static str,
    pub cilj: &'static str,
    pub pravila: &'static str,
    pub mera: Mera,
}
const fn kef(kljuc: &'static str, ime: &'static str, cilj: &'static str, pravila: &'static str) -> Opis {
    Opis { kljuc, ime, cilj, pravila, mera: Mera::Potezi }
}
const fn nova(kljuc: &'static str, ime: &'static str, cilj: &'static str, pravila: &'static str, mera: Mera) -> Opis {
    Opis { kljuc, ime, cilj, pravila, mera }
}
/// Redosled prvih dvadeset je isti kao u mini.rs.
pub const OPISI: [Opis; 49] = [
    kef("kula5", "Hanojska kula 5", "Složi celu kulu na desni stub!", "Koturovi su razbacani. Složi ih sve na desni stub, jedan po jedan. Veći kotur ne sme na manji. Što manje poteza, to bolje."),
    kef("kula6", "Hanojska kula 6", "Složi celu kulu na desni stub!", "Koturovi su razbacani. Složi ih sve na desni stub, jedan po jedan. Veći kotur ne sme na manji. Što manje poteza, to bolje."),
    kef("kula7", "Hanojska kula 7", "Složi celu kulu na desni stub!", "Koturovi su razbacani. Složi ih sve na desni stub, jedan po jedan. Veći kotur ne sme na manji. Što manje poteza, to bolje."),
    kef("osmica", "Osmica", "Složi brojeve po redu!", "Složi brojeve po redu, tako da prazno polje bude poslednje. Što manje poteza, to bolje."),
    kef("petnaestica", "Petnaestica", "Složi brojeve po redu!", "Složi brojeve po redu, tako da prazno polje bude poslednje. Što manje poteza, to bolje."),
    kef("dvadesetcetvorka", "Dvadesetčetvorka", "Složi brojeve po redu!", "Složi brojeve po redu, tako da prazno polje bude poslednje. Što manje poteza, to bolje."),
    kef("rov7", "Rov 7", "Složi brojeve po redu!", "Poređaj brojeve u rovu od 1 nadesno. Udubljenja služe za mimoilaženje. Što manje poteza, to bolje."),
    kef("rov9", "Rov 9", "Složi brojeve po redu!", "Poređaj brojeve u rovu od 1 nadesno. Udubljenja služe za mimoilaženje. Što manje poteza, to bolje."),
    kef("dual", "Dual", "Žute kuglice desno, crvene levo!", "Razvrstaj žute i crvene kuglice kao na maloj slici. Kuglica ide na susedno polje ili preskače jednu. Što manje poteza, to bolje."),
    kef("dual14", "Dual 1-4", "Rasporedi kuglice kao na maloj slici!", "Složi kuglice tako da brojevi rastu ka krajevima. Sme se preskočiti jedna. Što manje poteza, to bolje."),
    kef("viktorija", "Viktorija", "Razvrstaj plave i zelene kuglice!", "Rasporedi kuglice kao na maloj slici. Kuglica ide ukoso na susedno polje ili preskače jednu. Što manje poteza, to bolje."),
    kef("kmniz", "KM-niz", "Složi kuglice od najmanje do najveće!", "Klikni na kuglicu u otvoru i ona odlazi na vrh. Složi ih po redu od 0 do 9. Što manje poteza, to bolje."),
    kef("zetoni", "Žetoni", "Preseli žetone sasvim desno!", "Žetoni su podeljeni na pet gomila. Prenesi sve na krajnje desno polje, jedan po jedan. Žeton ide na prazno polje ili na veći broj. Što manje poteza, to bolje."),
    kef("namestaj", "Nameštaj", "Preuredi stan kao na slici!", "Razmesti nameštaj kao na maloj slici. Nameštaj se gura samo u praznu sobu. Što manje poteza, to bolje."),
    kef("vozovi", "Vozovi", "Rasporedi vozove kao na slici!", "Dovedi svaki voz na mesto sa male slike. Na sporedni kolosek staje samo jedan. Što manje poteza, to bolje."),
    kef("lokomotiva", "Lokomotiva", "Neka vagoni zamene mesta!", "Zameni mesta vagonima i vrati lokomotivu odakle je krenula. Vagoni ne mogu kroz uski prolaz, a spajaju se kukama. Što manje poteza, to bolje."),
    kef("ljubomora", "Ljubomora", "Preveži sve na drugu obalu!", "Neki su već na ostrvu. Prebaci sve na desnu obalu, najviše dvoje u čamcu. Žena ne sme biti sa tuđim mužem bez svog. Što manje poteza, to bolje."),
    kef("krstarica6", "Krstarica 6", "Pokupi sve brodiće!", "Pojedi sve brodiće. Krstarica ide pravo ili ukoso, a potez traje dok ne promeni pravac. Što manje poteza, to bolje."),
    kef("krstarica8", "Krstarica 8", "Pokupi sve brodiće!", "Pojedi sve brodiće. Krstarica ide pravo ili ukoso, a potez traje dok ne promeni pravac. Što manje poteza, to bolje."),
    kef("mostovi", "Mostovi", "Obiđi sve mostove!", "Pređi svaki most bar jednom i završi na mestu sa male slike. Klikni na most uz koji stojiš. Što manje poteza, to bolje."),
    nova("parovi", "Parovi", "Nađi sve parove u što manje poteza!", "Klikni dve karte. Ako su iste, ostaju otvorene, a ako nisu, zatvaraju se. Zapamti gde je koja slika. Jedan potez su dve otvorene karte.", Mera::Potezi),
    nova("ponovi", "Ponovi niz", "Ponovi što duži niz klikera!", "Klikeri zasvetle jedan po jedan, a ti ih klikni istim redom. Posle svakog tačnog niza dodaje se još jedan kliker. Prva greška završava igru.", Mera::Bodovi),
    nova("kombinacija", "Kombinacija", "Otkrij skrivenu kombinaciju od četiri klikera!", "Boje mogu i da se ponove. Crna tačka znači da je jedan kliker prave boje i na pravom mestu, a bela da je boja prava, ali mesto nije. Imaš osam pokušaja.", Mera::Potezi),
    nova("lazovi", "Ko laže?", "Pročitaj izjave i pronađi krivca!", "Uz svaki zadatak piše koliko njih laže. Proveri redom: ako je kriv prvi, koliko izjava bi bilo netačno? Samo jedan odgovor se slaže. Brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("broj", "Traženi broj", "Dobij traženi broj što pre!", "Klikni broj, pa računsku radnju, pa drugi broj. Svaki broj može da se upotrebi jednom, a ne moraju se upotrebiti svi. Rezultat postaje nov broj. Rešenje uvek postoji.", Mera::Sekunde),
    nova("nizovi", "Nastavi niz", "Koji broj ili kliker dolazi sledeći?", "Otkrij pravilo po kome je niz napravljen i izaberi šta treba da stoji na praznom mestu. Ima deset nizova, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("rec", "Izmešana slova", "Složi pet reči što pre!", "Upotrebi sva slova. Možeš da ih klikćeš ili da kucaš. Lj, nj i dž su jedno slovo. Klik na postavljeno slovo ga vraća.", Mera::Sekunde),
    nova("uljez", "Uljez", "Pronađi šta ne pripada ostalima!", "Četiri pojma imaju nešto zajedničko, a jedan ne pripada tu. Klikni uljeza. Ima deset zadataka, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("figura", "Okrenuta figura", "Koja figura je ista kao zadata, samo okrenuta?", "Figura sme da se okreće, ali ne i da se prevrne kao u ogledalu. Tačna je samo jedna. Brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("papir", "Presavijen papir", "Kako papir izgleda kad se ponovo raširi?", "Papir se presavije kako pokazuju sličice, pa se probuši. Rupa prolazi kroz sve slojeve. Izaberi rašireni papir. Brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("razlike", "Nađi razlike", "Pronađi svih pet razlika što pre!", "Slike su iste, osim na pet mesta: nešto fali, promenjeno je ili je manje. Klikni razliku na bilo kojoj slici. Svaki promašaj dodaje pet sekundi.", Mera::Sekunde),
    nova("boje", "Boja ili reč", "Kojom BOJOM je reč napisana?", "Ne čitaj reč, nego gledaj kojom je bojom napisana i klikni kliker te boje. Ima dvadeset reči, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("poslovice", "Poslovice", "Šta poslovica znači?", "Izaberi objašnjenje koje najbolje pogađa smisao narodne poslovice. Ima deset poslovica, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("procena", "Proceni koliko", "Koliko klikera ima na slici?", "Slika se vidi samo kratko, pa nema vremena za brojanje. Izaberi broj koji je najbliži tvojoj proceni. Ima deset slika.", Mera::Bodovi),
    nova("sah", "Šahovski problemi", "Nađi mat u jednom ili dva poteza!", "Klikni figuru, pa polje na koje ide. Važi svaki potez koji sigurno vodi u mat. Ima osam problema iz pravih partija, a brže rešenje nosi više bodova.", Mera::Bodovi),
    nova("sudoku", "Sudoku", "Popuni tablu brojevima od 1 do 9!", "U svakom redu, svakoj koloni i svakom kvadratu 3×3 svaki broj sme da se pojavi samo jednom. Klikni polje, pa broj, ili kucaj. Brojevi koji se sudaraju pocrvene.", Mera::Sekunde),
    nova("ukrstenica", "Ukrštenica", "Popuni celu ukrštenicu što pre!", "Klikni polje i kucaj reč. Ponovljen klik menja pravac, a Enter prelazi na sledeću reč. Slova sa kvačicom možeš da kucaš i bez kvačice.", Mera::Sekunde),
    nova("mine", "Mine", "Otvori sva polja na kojima nema mine!", "Broj kaže koliko mina dodiruje to polje, računajući i ukoso. Kad si siguran da je negde mina, obeleži je zastavicom. Prvi klik je uvek bezbedan.", Mera::Sekunde),
    nova("slika", "Skrivena slika", "Otkrij sliku pomoću brojeva!", "Brojevi pored reda i iznad kolone kažu koliko je punih polja zajedno, redom. Između dve grupe je bar jedno prazno polje. Svaka slika može da se reši bez pogađanja.", Mera::Sekunde),
    nova("pogodi", "Pogodi reč", "Pogodi pet reči slovo po slovo!", "Svako pogrešno slovo troši jedan od sedam klikera. Klikeri koji ti ostanu na kraju reči su tvoji bodovi. Možeš i da kucaš.", Mera::Bodovi),
    nova("oseti", "Srce i razum", "Razumi šta drugi misle i osećaju!", "Pročitaj šta se desilo, stavi se na tuđe mesto i izaberi najbolji odgovor. Ima deset priča, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("zagonetke", "Zagonetke", "Odgonetni zagonetku!", "Zagonetka opisuje nešto poznato na neobičan način. Ne uzimaj svaku reč doslovno. Ima deset zagonetki, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("redosled", "Po redu", "Poređaj svih pet po redu!", "Klikni prvo ono što je na početku, pa ono što dolazi posle, sve do kraja. Prva greška završava zadatak. Ima deset zadataka, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("sluh", "Oštar sluh", "Otkrij koji ton je promenjen!", "Čuješ istu melodiju dva puta, ali je drugi put jedan ton drugačiji. Klikni kliker sa njegovim brojem. Uključi zvuk! Ima deset melodija, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("put", "Snađi se", "Prati uputstvo i pronađi cilj!", "Kreni od strelice i idi redom kako piše. Levo i desno računaj kao da stojiš na strelici i gledaš kuda ona pokazuje. Ima deset puteva, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("kefalo", "Pitanja iz Kefala", "Odgovori na deset pitanja iz Kefala!", "Pitanja su od lakih ka sve težim. Pogledaj sliku, pa klikni odgovor ili ga upiši i potvrdi. Uz neka pitanja se odgovara slovom ili znakom. Brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("znanje", "Opšte znanje", "Pokaži šta sve znaš o svetu oko sebe!", "Pitanja su o biljkama, životinjama, Zemlji, mitovima i slavnim junacima. Izaberi jedan od tri odgovora. Ima deset pitanja, a brži odgovor nosi više bodova.", Mera::Bodovi),
    nova("soliter", "Kineska dama", "Skini što više klikera sa table!", "Klikerom preskoči susedni kliker i on nestaje. Skače se pravo, nikad ukoso, i uvek u praznu rupu. Potez možeš da vratiš. Pokušaj da ostane samo jedan!", Mera::Bodovi),
    nova("susedi", "Loši susedi", "Popuni tablu tako da se niko ne svađa!", "Neke boje ne smeju da stoje jedna do druge, ni pored ni iznad. Svake boje ima jednako. Izaberi boju, pa klikni polje, a ponovljen klik skida kliker. Tamna polja su zadata.", Mera::Sekunde),
];
/// Prvih dvadeset je iz Kefala, ostale su nove.
pub const KEFALO: usize = 20;
pub const BROJ: usize = OPISI.len();
/// Sa daljinskim upravljacem se ne igraju kako treba: velike resetke, trazenje mesta na slici, kose table i dugo kucanje.
const TESKE_NA_TV: [&str; 11] = ["viktorija", "lokomotiva", "krstarica6", "krstarica8", "mostovi", "razlike", "sah", "sudoku", "ukrstenica", "mine", "slika"];
pub fn teska_na_tv(i: usize) -> bool {
    TESKE_NA_TV.contains(&OPISI[i].kljuc)
}
const NA_STRANI: usize = 20;
/// tihi zvuk za dugmad i ikone
const MENI: u8 = 11;
const IKONA: (f32, f32) = (68.0, 58.0);
const TABLA: Mesto = Mesto { x: 34.0, y: 58.0, k: 0.72, suf: "" };
const CILJ: Mesto = Mesto { x: 36.0, y: 282.0, k: 0.215, suf: "@4" };
/// krupan raspored: zadatak zauzima skoro ceo panel, a pravila se otvaraju dugmetom
const TABLA_K: Mesto = Mesto { x: 23.0, y: 47.0, k: 0.9, suf: "" };
const CILJ_K: Mesto = Mesto { x: 24.0, y: 321.0, k: 0.17, suf: "@4" };
const DUGMAD_K: [Polje; 4] = [(336.0, 320.0, 76.0, 25.0), (418.0, 320.0, 76.0, 25.0), (418.0, 348.0, 76.0, 25.0), (336.0, 348.0, 76.0, 25.0)];
const ISPOCETKA: Polje = (416.0, 170.0, 62.0, 23.0);
const LISTA: Polje = (416.0, 197.0, 62.0, 23.0);
const NAZAD: Polje = (416.0, 224.0, 62.0, 23.0);
/// prozorcic za upis imena i listu
const PROZOR: Polje = (104.0, 52.0, 310.0, 284.0);
pub const DESNO: Polje = (324.0, 302.0, 80.0, 25.0);
pub const LEVO: Polje = (114.0, 302.0, 80.0, 25.0);
const STR_L: Polje = (150.0, 338.5, 34.0, 16.0);
const STR_D: Polje = (334.0, 338.5, 34.0, 16.0);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Prozorcic {
    Nema,
    /// igra cija se lista gleda i osvetljeno mesto
    Lista(usize, Option<usize>),
    /// upis imena: mesto na koje rezultat dolazi
    Ime(usize),
    /// meni tokom mini igre na TV daljinskom: 0 nastavi, 1 ispocetka, 2 lista, 3 nazad u meni
    Meni(usize),
    /// pravila igre, krupno
    Pravila,
}
pub struct Igraonica {
    /// None dok se bira igra
    pub igra: Option<usize>,
    /// upravljanje TV daljinskim
    pub daljinski: bool,
    /// veca tabla i vece ikone, za televizor i telefon
    krupno: bool,
    /// izabrana ikona u meniju mini igara, po redu u `igrive`
    izbor: usize,
    igre: Vec<Option<Box<dyn Zadatak>>>,
    pub liste: Liste,
    pub dan: u32,
    /// zvuk koji treba pustiti posle poslednjeg dogadjaja; 0 je tisina
    pub zvuk: u8,
    /// rekord pre upravo zavrsene igre
    pub prosli_rekord: Option<u32>,
    /// menja se sa svakom novom igrom, da zadaci ne budu isti
    pub seme: u64,
    strana: usize,
    /// igre u meniju; ostale nemaju slike u ovoj instalaciji ili ne odgovaraju uredjaju
    pub igrive: Vec<usize>,
    nad: (f32, f32),
    prozor: Prozorcic,
    ime: String,
    /// od resenja do upisa imena, da se vidi zavrsen zadatak
    ceka: f32,
    t: f32,
}
impl Default for Igraonica {
    fn default() -> Self {
        Igraonica { igra: None, daljinski: false, krupno: false, izbor: 0, igre: (0..BROJ).map(|_| None).collect(), liste: Liste::default(), dan: 0, zvuk: 0, prosli_rekord: None, seme: 1, strana: 0, igrive: (0..BROJ).collect(), nad: (0.0, 0.0), prozor: Prozorcic::Nema, ime: String::new(), ceka: 0.0, t: 0.0 }
    }
}
/// Krupno: cetiri u redu, dvanaest na strani.
fn ikona_krupna(i: usize) -> Polje {
    let i = i % 12;
    (34.0 + 118.0 * (i % 4) as f32, 58.0 + 93.0 * (i / 4) as f32, 88.0, 70.0)
}
fn ikona(i: usize) -> Polje {
    let i = i % NA_STRANI;
    (39.0 + 93.0 * (i % 5) as f32, 57.0 + 70.0 * (i / 5) as f32, IKONA.0, IKONA.1)
}
/// Nov zadatak. `zadatak` je kraci oblik za igru vise igraca; igre iz Kefala su u oba slucaja iste.
pub fn napravi(i: usize, seme: u64, zadatak: bool) -> Box<dyn Zadatak> {
    let krug = |v| Box::new(Krugovi::nova(v, seme, zadatak));
    match i.wrapping_sub(KEFALO) {
        0 => Box::new(Parovi::nova(seme, zadatak)),
        1 => Box::new(Ponovi::nova(seme, zadatak)),
        2 => Box::new(Kombinacija::nova(seme, zadatak)),
        3 => krug(Vrsta::Lazovi),
        4 => Box::new(Broj::nova(seme, zadatak)),
        5 => krug(Vrsta::Niz),
        6 => Box::new(Rec::nova(seme, zadatak)),
        7 => krug(Vrsta::Uljez),
        8 => krug(Vrsta::Figura),
        9 => krug(Vrsta::Papir),
        10 => Box::new(Razlike::nova(seme, zadatak)),
        11 => krug(Vrsta::Boje),
        12 => krug(Vrsta::Poslovice),
        13 => krug(Vrsta::Procena),
        14 => Box::new(Sah::nova(seme, zadatak)),
        15 => Box::new(Sudoku::nova(seme, zadatak)),
        16 => Box::new(Ukrstenica::nova(seme, zadatak)),
        17 => Box::new(Mine::nova(seme, zadatak)),
        18 => Box::new(Slika::nova(seme, zadatak)),
        19 => Box::new(Pogodi::nova(seme, zadatak)),
        20 => krug(Vrsta::Oseti),
        21 => krug(Vrsta::Zagonetke),
        22 => krug(Vrsta::Redosled),
        23 => krug(Vrsta::Sluh),
        24 => krug(Vrsta::Put),
        25 => Box::new(Kefalo::nova(seme, zadatak)),
        26 => krug(Vrsta::Znanje),
        27 => Box::new(Dama::nova(seme, zadatak)),
        28 => Box::new(Susedi::nova(seme, zadatak)),
        _ => {
            let mut m = Mini::default();
            m.otvori_slucajno(i, seme);
            Box::new(m)
        }
    }
}
impl Igraonica {
    pub fn sa(seme: u64) -> Self {
        Igraonica { seme, ..Igraonica::default() }
    }
    pub fn sa_igrama(self, igrive: Vec<usize>) -> Self {
        Igraonica { igrive, ..self }
    }
    pub fn postavi_krupno(&mut self, da: bool) {
        if da != self.krupno {
            self.krupno = da;
            self.strana = self.izbor / self.po_strani();
        }
    }
    fn po_strani(&self) -> usize {
        if self.krupno { 12 } else { NA_STRANI }
    }
    fn u_redu(&self) -> usize {
        if self.krupno { 4 } else { 5 }
    }
    fn ikona(&self, i: usize) -> Polje {
        if self.krupno { ikona_krupna(i) } else { ikona(i) }
    }
    fn mesto_table(&self) -> Mesto {
        if self.krupno { TABLA_K } else { TABLA }
    }
    fn mesto_cilja(&self) -> Mesto {
        if self.krupno { CILJ_K } else { CILJ }
    }
    /// Dugmad za prethodnu i sledecu stranu menija.
    fn strelice(&self) -> [Polje; 2] {
        if self.krupno { [(110.0, 338.0, 62.0, 26.0), (346.0, 338.0, 62.0, 26.0)] } else { [STR_L, STR_D] }
    }
    /// Ispocetka, lista, nazad i pravila (samo krupno).
    fn dugmad(&self) -> [Option<Polje>; 4] {
        if self.krupno { DUGMAD_K.map(Some) } else { [Some(ISPOCETKA), Some(LISTA), Some(NAZAD), None] }
    }
    fn dugme_na(&self, x: f32, y: f32) -> Option<usize> {
        self.dugmad().iter().position(|p| p.is_some_and(|p| u(p, x, y)))
    }
    pub fn postavi_igre(&mut self, igrive: Vec<usize>) {
        (self.igrive, self.izbor, self.strana) = (igrive, 0, 0);
    }
    fn z(&self) -> Option<&dyn Zadatak> {
        self.igre[self.igra?].as_deref()
    }
    pub fn reseno(&self) -> bool {
        self.z().is_some_and(|z| z.reseno())
    }
    pub fn rezultat(&self) -> u32 {
        self.z().map_or(0, |z| z.rezultat())
    }
    fn nova(&mut self, i: usize) {
        self.seme = self.seme.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.igre[i] = Some(napravi(i, self.seme >> 20, false));
    }
    /// Otvara igru tamo gde je stala; zavrsena pocinje iz pocetka.
    fn otvori(&mut self, i: usize) {
        self.igra = Some(i);
        if self.igre[i].is_none() || self.reseno() {
            self.nova(i);
        }
    }
    #[doc(hidden)]
    pub fn pregled(&mut self, i: usize) {
        self.otvori(i);
    }
    pub fn u_meni(&mut self) {
        (self.igra, self.prozor, self.ceka) = (None, Prozorcic::Nema, 0.0);
    }
    pub fn pise(&self) -> bool {
        matches!(self.prozor, Prozorcic::Ime(_))
    }
    fn strana_ukupno(&self) -> usize {
        self.igrive.len().div_ceil(self.po_strani())
    }
    /// Mesta u `igrive` na otvorenoj strani menija.
    fn na_strani(&self) -> std::ops::Range<usize> {
        let a = self.strana * self.po_strani();
        a..(a + self.po_strani()).min(self.igrive.len())
    }
    fn strana(&mut self, d: i32) {
        let n = self.strana_ukupno() as i32;
        self.strana = (self.strana as i32 + d).rem_euclid(n) as usize;
    }
    fn ikona_na(&self, x: f32, y: f32) -> Option<usize> {
        self.na_strani().find(|i| {
            let p = self.ikona(*i);
            u((p.0, p.1, p.2, p.3 + 12.0), x, y)
        })
    }
    fn na_tabli(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let (a, b) = ((x - self.mesto_table().x) / self.mesto_table().k, (y - self.mesto_table().y) / self.mesto_table().k);
        ((0.0..525.0).contains(&a) && (0.0..300.0).contains(&b)).then_some((a, b))
    }
    fn nad_ciljem(&self) -> bool {
        let c = self.mesto_cilja();
        u((c.x, c.y, 525.0 * c.k, 300.0 * c.k), self.nad.0, self.nad.1) && self.prozor == Prozorcic::Nema
    }
    /// Zadatak je nesto uradio: upamti zvuk, a na kraju proveri da li rezultat ide na listu.
    fn primi(&mut self, i: Ishod) -> Ishod {
        let Some(k) = self.igra else { return i };
        self.zvuk = if i == Ishod::Nista { 0 } else { self.z().map_or(0, |z| z.zvuk()) };
        if i == Ishod::Reseno {
            self.prosli_rekord = self.liste.najbolji(OPISI[k].kljuc);
            self.ceka = 1.6;
        }
        i
    }
    pub fn napred(&mut self, dt: f32) -> Ishod {
        self.t += dt;
        if self.ceka > 0.0 && self.reseno() {
            self.ceka -= dt;
            if self.ceka <= 0.0 {
                let o = &OPISI[self.igra.unwrap()];
                if let Some(m) = self.liste.mesto(o.kljuc, self.rezultat(), o.mera.manje_je_bolje()) {
                    self.ime = self.liste.poslednje.clone();
                    self.prozor = Prozorcic::Ime(m);
                }
            }
        }
        if self.prozor != Prozorcic::Nema {
            return Ishod::Nista;
        }
        let Some(z) = self.igra.and_then(|i| self.igre[i].as_mut()) else { return Ishod::Nista };
        let i = z.napred(dt);
        self.primi(i)
    }
    fn upisi(&mut self) -> Ishod {
        let Some(k) = self.igra else { return Ishod::Nista };
        let o = &OPISI[k];
        let ime = sredi_ime(&self.ime);
        if !ime.is_empty() {
            self.liste.poslednje = ime.clone();
        }
        let m = self.liste.upisi(o.kljuc, Upis { ime, rezultat: self.rezultat(), dan: self.dan }, o.mera.manje_je_bolje());
        self.prozor = Prozorcic::Lista(k, m);
        Ishod::Sacuvaj
    }
    pub fn mis(&mut self, x: f32, y: f32) {
        self.nad = (x, y);
        let na = self.na_tabli(x, y);
        if let Some(z) = self.igra.and_then(|i| self.igre[i].as_mut()) {
            let (a, b) = na.unwrap_or((-1.0, -1.0));
            z.mis(a, b);
        }
    }
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        match (self.prozor, self.igra) {
            (Prozorcic::Ime(_), _) => u(DESNO, x, y) || u(LEVO, x, y),
            (Prozorcic::Lista(..), _) => u(DESNO, x, y),
            (_, None) => self.ikona_na(x, y).is_some() || self.strana_ukupno() > 1 && self.strelice().iter().any(|p| u(*p, x, y)),
            (Prozorcic::Pravila, _) => true,
            _ => self.dugme_na(x, y).is_some() || !self.nad_ciljem() && self.na_tabli(x, y).is_some_and(|(a, b)| self.z().is_some_and(|z| z.moze(a, b))),
        }
    }
    pub fn ime_sad(&self) -> Option<&String> {
        matches!(self.prozor, Prozorcic::Ime(_)).then_some(&self.ime)
    }
    /// Sta daljinski sada radi u ovom prozoru (kucanje opisuje igra.rs).
    pub fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        match self.prozor {
            Prozorcic::Meni(_) => return vec![(K::GoreDole, "biraj"), (K::Ok, "potvrdi"), (K::Nazad, "sve mini igre")],
            Prozorcic::Nema => {}
            _ => return vec![(K::Ok, "zatvori")],
        }
        let Some(z) = self.z() else { return vec![(K::Strelice, "biraj igru"), (K::Ok, "igraj"), (K::Nazad, "nazad u kviz")] };
        let mut v = if z.reseno() { vec![(K::Nista, "Zadatak je gotov")] } else { z.komande() };
        v.push((K::Nazad, "pauza, pravila i nova igra"));
        v
    }
    pub fn trazi_tekst(&self) -> bool {
        match self.prozor {
            Prozorcic::Ime(_) => true,
            Prozorcic::Nema => self.z().is_some_and(|z| z.trazi_tekst()),
            _ => false,
        }
    }
    pub fn klik(&mut self, x: f32, y: f32) -> Ishod {
        self.zvuk = MENI;
        if !u((0.0, 0.0, 518.0, 390.0), x, y) {
            return Ishod::Zatvori;
        }
        self.mis(x, y);
        match self.prozor {
            Prozorcic::Ime(_) if u(DESNO, x, y) => return self.upisi(),
            Prozorcic::Ime(_) | Prozorcic::Lista(..) if u(LEVO, x, y) && self.pise() || u(DESNO, x, y) => {
                self.prozor = Prozorcic::Nema;
                return Ishod::Izbor;
            }
            Prozorcic::Pravila => {
                self.prozor = Prozorcic::Nema;
                return Ishod::Izbor;
            }
            Prozorcic::Nema => {}
            _ => return Ishod::Nista,
        }
        let Some(i) = self.igra else {
            if self.strana_ukupno() > 1 && self.strelice().iter().any(|p| u(*p, x, y)) {
                self.strana(if u(self.strelice()[0], x, y) { -1 } else { 1 });
                return Ishod::Izbor;
            }
            let Some(i) = self.ikona_na(x, y) else { return Ishod::Nista };
            self.izbor = i;
            self.otvori(self.igrive[i]);
            return Ishod::Izbor;
        };
        let dugme = self.dugme_na(x, y);
        if dugme == Some(3) {
            self.prozor = Prozorcic::Pravila;
            return Ishod::Izbor;
        }
        if dugme == Some(0) {
            self.nova(i);
            self.ceka = 0.0;
            return Ishod::Izbor;
        }
        if dugme == Some(1) {
            self.prozor = Prozorcic::Lista(i, None);
            return Ishod::Izbor;
        }
        if dugme == Some(2) {
            self.u_meni();
            return Ishod::Izbor;
        }
        let Some((a, b)) = self.na_tabli(x, y) else { return Ishod::Nista };
        let r = self.igre[i].as_mut().map_or(Ishod::Nista, |z| z.klik(a, b));
        self.primi(r)
    }
    pub fn taster(&mut self, t: Taster) -> Ishod {
        self.zvuk = MENI;
        match self.prozor {
            Prozorcic::Ime(_) => {
                match t {
                    Taster::Potvrda => return self.upisi(),
                    Taster::Izlaz => self.prozor = Prozorcic::Nema,
                    _ => kucaj(&mut self.ime, t),
                }
                return Ishod::Nista;
            }
            Prozorcic::Lista(..) | Prozorcic::Pravila => {
                if matches!(t, Taster::Izlaz | Taster::Potvrda | Taster::Razmak) {
                    self.prozor = Prozorcic::Nema;
                }
                return Ishod::Nista;
            }
            Prozorcic::Meni(m) => {
                match t {
                    Taster::Gore => self.prozor = Prozorcic::Meni((m + 4) % 5),
                    Taster::Dole => self.prozor = Prozorcic::Meni((m + 1) % 5),
                    Taster::Izlaz => {
                        self.u_meni();
                        return Ishod::Izbor;
                    }
                    Taster::Potvrda | Taster::Razmak => {
                        let Some(i) = self.igra else {
                            self.prozor = Prozorcic::Nema;
                            return Ishod::Nista;
                        };
                        self.prozor = Prozorcic::Nema;
                        match m {
                            0 => {}
                            1 => {
                                self.nova(i);
                                self.ceka = 0.0;
                            }
                            2 => self.prozor = Prozorcic::Lista(i, None),
                            3 => self.prozor = Prozorcic::Pravila,
                            _ => self.u_meni(),
                        }
                    }
                    _ => return Ishod::Nista,
                }
                return Ishod::Izbor;
            }
            _ => {}
        }
        match (self.igra, t) {
            (None, Taster::Izlaz) => Ishod::Zatvori,
            (None, Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole) if self.daljinski => {
                let (ns, ur) = (self.po_strani(), self.u_redu());
                let ukupno = self.igrive.len();
                let mut rel = self.izbor.min(ukupno - 1);
                let u_strani = rel % ns;
                let baza = rel - u_strani;
                let na_str = (ukupno - baza).min(ns);
                rel = match t {
                    Taster::Levo => {
                        if u_strani % ur > 0 {
                            rel - 1
                        } else if baza > 0 {
                            (baza - ns + u_strani + ur - 1).min(ukupno - 1)
                        } else {
                            let zadnja = (self.strana_ukupno() - 1) * ns;
                            (zadnja + u_strani + ur - 1).min(ukupno - 1)
                        }
                    }
                    Taster::Desno => {
                        if u_strani % ur < ur - 1 && rel + 1 < baza + na_str {
                            rel + 1
                        } else if baza + ns < ukupno {
                            (baza + ns + u_strani / ur * ur).min(ukupno - 1)
                        } else {
                            (u_strani / ur * ur).min(ukupno - 1)
                        }
                    }
                    Taster::Gore => {
                        if u_strani / ur > 0 {
                            rel - ur
                        } else {
                            let kol = u_strani % ur;
                            let red = (na_str - 1) / ur;
                            let k = baza + red * ur + kol;
                            if k < baza + na_str { k } else { k.saturating_sub(ur) }
                        }
                    }
                    _ => {
                        if rel + ur < baza + na_str {
                            rel + ur
                        } else {
                            baza + (u_strani % ur)
                        }
                    }
                };
                self.izbor = rel;
                self.strana = rel / self.po_strani();
                Ishod::Izbor
            }
            (None, Taster::Potvrda | Taster::Razmak) if self.daljinski => {
                self.otvori(self.igrive[self.izbor.min(self.igrive.len() - 1)]);
                Ishod::Izbor
            }
            (None, Taster::Levo | Taster::Desno) if self.strana_ukupno() > 1 => {
                self.strana(if t == Taster::Levo { -1 } else { 1 });
                Ishod::Izbor
            }
            (None, _) => Ishod::Nista,
            (_, Taster::Izlaz) if self.daljinski => {
                self.prozor = Prozorcic::Meni(0);
                Ishod::Izbor
            }
            (_, Taster::Izlaz) => {
                self.u_meni();
                Ishod::Izbor
            }
            (Some(i), _) => {
                let r = self.igre[i].as_mut().map_or(Ishod::Nista, |z| z.taster(t));
                self.primi(r)
            }
        }
    }

    // ------------------------------------------------------------ slika

    /// Dodaje crteze cija je nula u gornjem levom uglu panela (`px`, `py`).
    pub fn scena(&self, v: &mut Vec<Crtez>, px: f32, py: f32) {
        let mut o = vec![Crtez::Slika("MINI_PRAZNA".into(), 0.0, 0.0, 518.0, 390.0, CELA)];
        match self.igra {
            None => self.meni(&mut o),
            Some(i) => self.tabla(&mut o, i),
        }
        match self.prozor {
            Prozorcic::Nema => {}
            Prozorcic::Lista(i, m) => crtaj_listu(&mut o, OPISI[i].ime, OPISI[i].mera, self.liste.lista(OPISI[i].kljuc), m),
            Prozorcic::Ime(m) => {
                crtaj_upis(&mut o, m, OPISI[self.igra.unwrap_or(0)].mera, self.rezultat(), &self.ime, self.t);
            }
            Prozorcic::Pravila => {
                if let Some(op) = self.igra.map(|i| &OPISI[i]) {
                    prozorcic(&mut o, (40.0, 60.0, 438.0, 262.0));
                    naslov(&mut o, op.ime, (60.0, 72.0, 398.0, 40.0), 32.0);
                    let h = pasus(&mut o, op.cilj, 62.0, 124.0, 394.0, 23.0, CRV);
                    pasus_u(&mut o, op.pravila, (62.0, 130.0 + h, 394.0, 184.0 - h), 21.0, LJUB);
                }
            }
            Prozorcic::Meni(m) => {
                prozorcic(&mut o, (124.0, 86.0, 270.0, 218.0));
                naslov(&mut o, "Mini igra", (134.0, 96.0, 250.0, 32.0), 25.0);
                for (i, (t, b)) in [("Nastavi", "ZEL"), ("Ispočetka", "PLA"), ("Lista najboljih", "PLA"), ("Pravila", "PLA"), ("Nazad u meni", "CRV")].into_iter().enumerate() {
                    dugme(&mut o, (154.0, 132.0 + 33.0 * i as f32, 210.0, 28.0), t, if i == m { "ZUT" } else { b });
                }
            }
        }
        for mut c in o {
            c.pomeri(px, py);
            v.push(c);
        }
    }
    fn meni(&self, o: &mut Vec<Crtez>) {
        naslov(o, "Izaberi mini igru", (100.0, 24.0, 318.0, 30.0), 25.0);
        let nad = self.ikona_na(self.nad.0, self.nad.1).or_else(|| self.daljinski.then_some(self.izbor.min(self.igrive.len() - 1)));
        for m in self.na_strani() {
            let (k, p) = (self.igrive[m], self.ikona(m));
            if nad == Some(m) {
                o.push(Crtez::Boja([255, 40, 90], p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0));
            }
            o.push(Crtez::Slika(ime_ikone(k), p.0, p.1, p.2, p.3, CELA));
            if let Some(r) = self.liste.najbolji(OPISI[k].kljuc) {
                natpis(o, &OPISI[k].mera.pisi(r), p.0 + 4.0, p.1 + 1.0, 14.0, [255, 240, 80]);
            }
            let v = if self.krupno { 17.5 } else { 12.5 };
            sredina(o, OPISI[k].ime, (p.0 - 11.0, p.1 + p.3 + 0.5, p.2 + 22.0, v - 1.0), v, LJUB);
        }
        if self.strana_ukupno() > 1 {
            dugme(o, self.strelice()[0], "<", "PLA");
            dugme(o, self.strelice()[1], ">", "PLA");
            sredina(o, &format!("strana {} od {}", self.strana + 1, self.strana_ukupno()), (190.0, if self.krupno { 342.0 } else { 338.5 }, 138.0, 16.0), if self.krupno { 18.0 } else { 13.0 }, LJUB);
        }
    }
    fn tabla(&self, o: &mut Vec<Crtez>, i: usize) {
        let (op, Some(z)) = (&OPISI[i], self.z()) else { return };
        if self.krupno {
            return self.tabla_krupno(o, op, z, z.najmanje());
        }
        natpis(o, op.ime, 36.0, 26.0, 25.0, CRV);
        let nad = self.nad_ciljem();
        let ima_cilj;
        if nad && { z.cilj(o, &TABLA) } {
            ima_cilj = z.cilj(o, &CILJ);
            sredina(o, "Ovako treba da izgleda", (200.0, 30.0, 278.0, 22.0), 17.0, CRV);
        } else {
            z.scena(o, &TABLA);
            ima_cilj = z.cilj(o, &CILJ);
            let p = if z.reseno() { if self.je_rekord() { "Bravo, oborio si rekord!".into() } else { "Bravo, uspešno si rešio problem!".into() } } else { z.poruka() };
            pasus_u(o, &p, (200.0, 29.0, 278.0, 28.0), 16.5, if z.reseno() { CRV } else { LJUB });
        }
        let mut red = |t: &str, r: String, y: f32| {
            sredina(o, t, (414.0, y, 66.0, 13.0), 13.0, LJUB);
            sredina(o, &r, (414.0, y + 13.0, 66.0, 20.0), 20.0, CRV);
        };
        red(op.mera.ime(), op.mera.pisi(z.rezultat()), 58.0);
        red("Rekord", self.liste.najbolji(op.kljuc).map_or("–".into(), |r| op.mera.pisi(r)), 95.0);
        if let Some(n) = z.najmanje() {
            red("Najmanje", n.to_string(), 132.0);
        }
        dugme(o, ISPOCETKA, "Ispočetka", "ZEL");
        dugme(o, LISTA, "Lista", "ZUT");
        dugme(o, NAZAD, "Nazad", "PLA");
        let x = if ima_cilj { 156.0 } else { 38.0 };
        let h = pasus(o, op.cilj, x, 278.0, 474.0 - x, 14.0, CRV);
        pasus_u(o, op.pravila, (x, 279.0 + h, 474.0 - x, 71.0 - h), 13.0, LJUB);
    }
    fn tabla_krupno(&self, o: &mut Vec<Crtez>, op: &Opis, z: &dyn Zadatak, najmanje: Option<u32>) {
        natpis(o, op.ime, 25.0, 17.0, 27.0, CRV);
        let rekord = self.liste.najbolji(op.kljuc).map_or(String::new(), |r| format!("   Rekord: {}", op.mera.pisi(r)));
        let najmanje = najmanje.map_or(String::new(), |n| format!(" / {n}"));
        sredina(o, &format!("{}: {}{najmanje}{rekord}", op.mera.ime(), op.mera.pisi(z.rezultat())), (212.0, 18.0, 280.0, 26.0), 21.0, LJUB);
        let ima_cilj;
        if self.nad_ciljem() && z.cilj(o, &TABLA_K) {
            ima_cilj = z.cilj(o, &CILJ_K);
        } else {
            z.scena(o, &TABLA_K);
            ima_cilj = z.cilj(o, &CILJ_K);
        }
        let x = if ima_cilj { 120.0 } else { 26.0 };
        let p = z.poruka();
        let t = if z.reseno() { if self.je_rekord() { "Bravo, oborio si rekord!" } else { "Bravo, uspešno si rešio problem!" } } else if p.is_empty() { op.cilj } else { &p };
        pasus_u(o, t, (x, 321.0, 328.0 - x, 52.0), 20.0, if z.reseno() { CRV } else { LJUB });
        for ((p, t), b) in DUGMAD_K.into_iter().zip(["Ispočetka", "Lista", "Nazad", "Pravila"]).zip(["ZEL", "ZUT", "PLA", "NAR"]) {
            dugme(o, p, t, b);
        }
    }
    fn je_rekord(&self) -> bool {
        self.prosli_rekord.is_none_or(|r| self.igra.is_some_and(|i| if OPISI[i].mera.manje_je_bolje() { self.rezultat() < r } else { self.rezultat() > r }))
    }
    /// Koji je od originalnih uzvika na mestu: 0 oboren rekord, pa 1-3 sto je rezultat dalje od rekorda.
    pub fn uzvik(&self) -> usize {
        match self.prosli_rekord {
            _ if self.je_rekord() => 0,
            Some(r) if OPISI[self.igra.unwrap_or(0)].mera.manje_je_bolje() => {
                let k = self.rezultat() as f32 / r.max(1) as f32;
                1 + (k > 2.0) as usize + (k > 5.0) as usize
            }
            _ => 1,
        }
    }
}
pub fn ime_ikone(k: usize) -> String {
    crate::mini::OZNAKA.get(k).map_or_else(|| format!("MI{}_IKONA", k + 1), |o| format!("MI{o:02}_IKONA"))
}
/// Prozorcic sa listom i dugmetom "U redu".
pub fn crtaj_listu(o: &mut Vec<Crtez>, naslov: &str, mera: Mera, l: &[Upis], m: Option<usize>) {
    o.push(Crtez::Slika("ST_ZELENA".into(), PROZOR.0 - 8.0, PROZOR.1 - 8.0, PROZOR.2 + 16.0, PROZOR.3 + 16.0, CELA));
    nacrtaj_listu(o, PROZOR, naslov, mera, l, m);
    dugme(o, DESNO, "U redu", "ZEL");
}
/// Prozorcic koji pita za ime; `m` je osvojeno mesto (od 0), `t` vreme za treptanje kursora.
pub fn crtaj_upis(o: &mut Vec<Crtez>, m: usize, mera: Mera, rezultat: u32, ime: &str, t: f32) {
    let (x, y, w, _) = PROZOR;
    prozorcic(o, PROZOR);
    naslov(o, if m == 0 { "Novi rekord!" } else { "Bravo, na listi si!" }, (x, y + 14.0, w, 34.0), 28.0);
    sredina(o, &format!("{}: {}", mera.ime(), mera.pisi(rezultat)), (x, y + 58.0, w, 24.0), 22.0, LJUB);
    sredina(o, &format!("Zauzimaš {}. mesto. Kako se zoveš?", m + 1), (x + 10.0, y + 96.0, w - 20.0, 24.0), 18.0, LJUB);
    polje_za_ime(o, (x + 40.0, y + 132.0, w - 80.0, 34.0), ime, t % 1.0 < 0.55);
    sredina(o, "Ime nije obavezno: upis bez imena je „Igrač“.", (x + 10.0, y + 178.0, w - 20.0, 18.0), 13.0, LJUB);
    dugme(o, DESNO, "Upiši", "ZEL");
    dugme(o, LEVO, "Preskoči", "SIV");
}
/// Slovo, razmak i brisanje u polju za ime.
pub fn kucaj(ime: &mut String, t: Taster) {
    match t {
        Taster::Brisi => {
            ime.pop();
        }
        Taster::Razmak if ime.chars().count() < IME_NAJVISE => ime.push(' '),
        Taster::Slovo(c) if !c.is_control() && ime.chars().count() < IME_NAJVISE => ime.push(c),
        _ => {}
    }
}
pub fn polje_za_ime(o: &mut Vec<Crtez>, p: Polje, ime: &str, kursor: bool) {
    o.push(Crtez::Boja([60, 30, 90], p.0 - 1.5, p.1 - 1.5, p.2 + 3.0, p.3 + 3.0));
    o.push(Crtez::Boja([255, 212, 254], p.0, p.1, p.2, p.3));
    sredina(o, &format!("{ime}{}", if kursor { "|" } else { " " }), p, p.3 * 0.72, [40, 0, 80]);
}
/// Lista deset najboljih na zelenoj tabli, kao "Poslednjih 5 rezultata"; `m` je red koji se istice.
pub fn nacrtaj_listu(o: &mut Vec<Crtez>, (x, y, w, _): Polje, naslov: &str, mera: Mera, l: &[Upis], m: Option<usize>) {
    sredina(o, &naslov.to_uppercase(), (x + 14.0, y + 9.0, w - 28.0, 24.0), 20.0, [52, 0, 92]);
    if l.is_empty() {
        sredina(o, "Još niko nije na listi. Budi prvi!", (x + 14.0, y + 110.0, w - 28.0, 24.0), 18.0, [52, 0, 92]);
    }
    for (i, e) in l.iter().enumerate() {
        let r = y + 36.0 + 20.8 * i as f32;
        let (ja, b) = (m == Some(i), if m == Some(i) { CRV } else { [40, 20, 60] });
        sredina(o, &format!("{}.", i + 1), (x + 13.0, r, 23.0, 19.5), 15.0, [52, 0, 92]);
        kucica(o, (x + 37.0, r, w - 180.0, 19.6), if ja { "R" } else { "B" });
        natpis(o, if e.ime.is_empty() { "Igrač" } else { &e.ime }, x + 44.0, r, 15.0, b);
        kucica(o, (x + w - 140.0, r, 52.0, 19.6), if ja { "R" } else { "Z" });
        sredina(o, &mera.pisi(e.rezultat), (x + w - 138.0, r, 48.0, 19.6), 15.5, [226, 14, 40]);
        sredina(o, &datum(e.dan), (x + w - 86.0, r, 74.0, 19.6), 12.0, [20, 60, 40]);
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use crate::pravila::Slucaj;
    fn tacka(i: &Igraonica, k: usize) -> (f32, f32) {
        let _ = i;
        let p = ikona(k);
        (p.0 + 20.0, p.1 + 20.0)
    }
    /// Kula od pet koturova u 31 potezu, kroz pravi prozor: potezi, upis imena, lista i cuvanje stanja.
    #[test]
    fn od_menija_do_liste() {
        let mut g = Igraonica { dan: 20812, ..Igraonica::default() };
        let (x, y) = tacka(&g, 0);
        assert_eq!(g.klik(x, y), Ishod::Izbor);
        let kula = |k: usize| (TABLA.x + TABLA.k * [100.0, 262.0, 430.0][k], TABLA.y + TABLA.k * [220.0, 160.0, 220.0][k]);
        // svaki kotur prvo skloni sve manje sa puta, pa ode pravo na desni stub
        fn na(s: &mut [usize], n: usize, ka: usize, o: &mut Vec<usize>) {
            if n == 0 || s[n - 1] == ka {
                return if n > 0 { na(s, n - 1, ka, o) };
            }
            na(s, n - 1, 3 - s[n - 1] - ka, o);
            o.extend([s[n - 1], ka]);
            s[n - 1] = ka;
            na(s, n - 1, ka, o);
        }
        let mut raspored = Mini::default();
        raspored.otvori_slucajno(0, g.seme >> 20);
        let mut p = vec![];
        na(&mut raspored.s.iter().map(|x| *x as usize).collect::<Vec<_>>(), 5, 2, &mut p);
        for (n, k) in p.iter().enumerate() {
            let (x, y) = kula(*k);
            assert!(g.klikabilno(x, y));
            let i = g.klik(x, y);
            assert_eq!(i, if n + 1 == p.len() { Ishod::Reseno } else if n % 2 == 0 { Ishod::Izbor } else { Ishod::Potez });
            assert_eq!(g.zvuk, 20 + (n % 2) as u8);
            if n == 9 {
                // odlazak u meni ne sme da obrise zapocetu igru
                g.taster(Taster::Izlaz);
                assert!(g.igra.is_none());
                let (x, y) = tacka(&g, 0);
                g.klik(x, y);
                assert_eq!(g.rezultat(), 5);
            }
        }
        assert_eq!((g.rezultat(), g.uzvik()), (31, 0));
        (0..30).for_each(|_| assert_eq!(g.napred(0.1), Ishod::Nista));
        assert!(g.pise());
        "Žika".chars().for_each(|c| {
            g.taster(Taster::Slovo(c));
        });
        assert_eq!(g.taster(Taster::Potvrda), Ishod::Sacuvaj);
        assert_eq!(g.liste.lista("kula5"), [Upis { ime: "Žika".into(), rezultat: 31, dan: 20812 }]);
        g.taster(Taster::Izlaz);
        g.taster(Taster::Izlaz);
        assert!(g.igra.is_none() && g.taster(Taster::Izlaz) == Ishod::Zatvori);
    }
    #[test]
    fn nasumicno_klikanje_ne_rusi_i_sve_slike_postoje() {
        let iz = crate::disk::Izvori::za_probu();
        let mut r = Slucaj::new(8);
        let mut g = Igraonica::default().sa_igrama(crate::igra::Katalog::ucitaj(&iz).mini);
        let mut ime = std::collections::HashSet::new();
        for _ in 0..60000 {
            let (x, y) = (r.br(518) as f32, r.br(390) as f32);
            g.mis(x, y);
            g.klik(x, y);
            g.napred(0.1);
            if r.br(9) == 0 {
                g.taster([Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole, Taster::Potvrda, Taster::Slovo('a'), Taster::Brisi][r.br(7)]);
            }
            if r.br(6) == 0 {
                let mut o = vec![];
                g.scena(&mut o, 0.0, 0.0);
                ime.extend(o.into_iter().filter_map(|c| if let Crtez::Slika(i, ..) = c { Some(i.split('@').next().unwrap().to_string()) } else { None }));
            }
        }
        assert!(ime.len() > if iz.ima_kefalo(1) { 200 } else { 80 }, "{}", ime.len());
        for i in ime {
            assert!(iz.velicina(&i).is_some(), "nema slike {i}");
        }
    }
    /// KLIKERI_SCENE=fajl cargo test --release --lib -- --ignored igraonica_za_pregled
    #[test]
    #[ignore]
    fn igraonica_za_pregled() {
        use std::fmt::Write;
        let mut o = String::new();
        let mut r = Slucaj::new(5);
        let mut g = Igraonica { dan: 20812, ..Igraonica::default() };
        for (i, n) in ["Žika", "Đorđe", "Milica", "", "Ćira"].iter().enumerate() {
            g.liste.upisi("kula5", Upis { ime: n.to_string(), rezultat: 31 + 7 * i as u32, dan: 20812 }, true);
        }
        let mut dodaj = |ime: String, g: &Igraonica| {
            let mut c = vec![];
            g.scena(&mut c, 0.0, 0.0);
            writeln!(o, "# {ime} mini (518.0, 390.0)").unwrap();
            c.iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
        };
        for s in 0..BROJ.div_ceil(NA_STRANI) {
            g.strana = s;
            dodaj(format!("meni{s}"), &g);
        }
        g.igra = Some(0);
        g.nova(0);
        g.prozor = Prozorcic::Lista(0, Some(1));
        dodaj("lista".into(), &g);
        (g.prozor, g.ime) = (Prozorcic::Ime(2), "Pera".into());
        dodaj("ime".into(), &g);
        g.prozor = Prozorcic::Nema;
        for i in 0..BROJ {
            g.otvori(i);
            for _ in 0..25 {
                let (x, y) = (TABLA.x + r.br(378) as f32, TABLA.y + r.br(216) as f32);
                g.klik(x, y);
                g.napred(3.0);
            }
            dodaj(OPISI[i].kljuc.into(), &g);
        }
        // cista tabla za ikonu i za zadatak u igri vise igraca
        for i in KEFALO..BROJ {
            for zadatak in [false, true] {
                let mut z = napravi(i, 7, zadatak);
                (0..if i == KEFALO + 1 { 16 } else { 8 }).for_each(|_| _ = z.napred(0.1));
                let mut c = vec![];
                z.scena(&mut c, &Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" });
                writeln!(o, "# {}_{} mini (525.0, 300.0)", if zadatak { "zadatak" } else { "tabla" }, OPISI[i].kljuc).unwrap();
                c.iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
            }
        }
        std::fs::write(std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl"), o).unwrap();
    }
}
