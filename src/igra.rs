//! Tok igre kao masina stanja u virtuelnom vremenu. Ne zna za ekran, zvucnu kartu ni sistemski sat:
//! `napred(dt)` pomera vreme, `dogadjaji` govore sta treba pustiti, a `scena()` sta treba nacrtati.
use crate::drustvo::{Drustvo, Prekid};
use crate::igraonica::{crtaj_listu, crtaj_upis, kucaj, Igraonica, Mera, DESNO, LEVO};
use crate::liste::{sredi_ime, Upis};
use crate::ploca;
use crate::zadatak::Ishod;
use crate::opcije::{self, Opcije, Promena};
use crate::ponuda;
use crate::pravila::*;
use std::collections::{HashMap, HashSet};

/// Trajanja u sekundama; brojevi animacija su isti kao u originalu (K001..K122).
#[derive(Default)]
pub struct Katalog {
    /// originalni remake: bez svega cega nije bilo 2002.
    pub remake: bool,
    /// mini igre za koje ima slika, redom iz menija
    pub mini: Vec<usize>,
    /// najveci izbor kvaliteta slika
    pub grafika: u8,
    pub anim: HashMap<u8, Vec<f64>>,
    pub zvuk: HashMap<String, f64>,
    pub uvod: [f64; 2],
    /// (kategorija, broj, tacno) za BumBam
    pub bumbam: Vec<(u8, u8, bool)>,
    /// koliko slika postoji za slagalicu
    pub mozaika: usize,
    /// prirodne velicine slika sa odgovorima (trecina sacuvane)
    pub mere: HashMap<String, (f32, f32)>,
    /// snimci koje cita AI glas i njihova trajanja; u `zvuk` su samo dok je ukljucen
    pub ai_glas: HashMap<String, f64>,
}

/// Tvrdnja na koju je original davao pogresan odgovor: Manila jeste glavni grad Filipina.
/// Slika sa diska se i dalje zove po starom odgovoru (N3_07_05_0), a remake ga i racuna kao 2002.
const ISPRAVLJENA: (u8, u8) = (7, 5);
/// Ime slike za tvrdnju (kategorija, broj, tacno).
pub fn slika_tvrdnje((a, b, tacno): (u8, u8, bool)) -> String {
    format!("N3_{a:02}_{b:02}_{}", (tacno && (a, b) != ISPRAVLJENA) as u8)
}

impl Katalog {
    pub fn ucitaj(iz: &crate::disk::Izvori) -> Self {
        // slike sa diskova drugih igara nisu u javnoj verziji, pa igra radi i bez njih
        let kef = iz.velicina("KP_AP01_1_01").is_some();
        let mini = (0..crate::igraonica::BROJ).filter(|i| crate::mini::OZNAKA.get(*i).is_none_or(|o| iz.ima_kefalo(*o)) && (kef || crate::igraonica::OPISI[*i].kljuc != "kefalo")).collect();
        let slika = (12..).take_while(|i| iz.velicina(&format!("PAR_{:02}", i + 1)).is_some()).count();
        crate::table::SPIL.store(12 + slika, std::sync::atomic::Ordering::Relaxed);
        let mut k = Katalog { remake: iz.remake, mini, grafika: if iz.ima("img_ai") { 2 } else { 1 }, ..Katalog::default() };
        let mut klipovi = vec![];
        for (ime, traje) in iz.trajanja() {
            match (ime.as_str(), ime.strip_prefix('K').and_then(|i| i.split_once('_'))) {
                ("KMINTRO", _) => k.uvod[0] = traje,
                ("DTVINTRO", _) => k.uvod[1] = traje,
                (_, Some((b, v))) => klipovi.extend(b.parse::<u8>().ok().zip(v.parse::<u8>().ok()).map(|(b, v)| (b, v, traje))),
                _ => {
                    k.zvuk.insert(ime, traje);
                }
            }
        }
        k.ai_glas = iz.ai_glas().into_iter().filter_map(|i| Some((i.clone(), *k.zvuk.get(&i)?))).collect();
        klipovi.sort_by_key(|x| (x.0, x.1));
        klipovi.iter().for_each(|x| k.anim.entry(x.0).or_default().push(x.2));
        for ime in iz.spisak() {
            if ["N1_O", "N1_R", "N4_O", "N4_R"].iter().any(|p| ime.starts_with(p)) {
                if let Some((w, h)) = iz.velicina(&ime) {
                    k.mere.insert(ime.clone(), (w as f32 / 3.0, h as f32 / 3.0));
                }
            }
            if !ime.starts_with("N3_") && !ime.starts_with("N2_POK") || iz.remake && !iz.sa_originala(&ime) {
                continue;
            }
            let d: Vec<u8> = ime.split('_').skip(1).filter_map(|x| x.parse().ok()).collect();
            if ime.starts_with("N3_") && d.len() == 3 {
                k.bumbam.push((d[0], d[1], d[2] == 1 || !iz.remake && (d[0], d[1]) == ISPRAVLJENA));
            }
            k.mozaika += ime.starts_with("N2_POK") as usize;
        }
        k.bumbam.sort();
        k
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dogadjaj {
    /// kratak efekat, moze ih biti vise odjednom
    Efekat(u8),
    /// citanje pitanja
    Govor(String),
    StaniGovor,
    /// uputstvo mini igre ili novog dugmeta, samo glas
    Najava(String),
    StaniNajavu,
    /// voditelj ili uvodna spica: slika i zvuk istog imena
    Snimak(String),
    StaniSnimak,
    /// voditelj u igri vise igraca: slika kao Snimak, a glas ide i dok kviz stoji
    Lice(String),
    StaniLice,
    Sacuvaj,
    /// promenjena neka lista najboljih
    Liste,
    /// promenjeno podesavanje
    Podesavanja,
    /// mini igra je otvorena: zvuk glavne igre stoji dok se ne zatvori
    Pauza(bool),
    /// jacina 0..1 i trajanje u milisekundama
    Vibracija(f32, u32),
    Kraj,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taster {
    Levo,
    Desno,
    Gore,
    Dole,
    Potvrda,
    Razmak,
    Brisi,
    Izlaz,
    /// preskace pricu, ako je to dozvoljeno u podesavanjima
    Preskoci,
    /// taster Meni na TV daljinskom
    Meni,
    Slovo(char),
}

/// Kojim se slovima pise: cifre sata, obicna slova za unos, ili rukopis kao na natpisima igre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pismo {
    Cifre,
    Obicno,
    /// Boogaloo: naslovi i odgovori
    Ruka,
    /// Comic Relief: sitni natpisi i dugmad, kao BODOVI i VREME
    Strip,
    /// Belleza: pitanja i saveti
    Opt,
}

type Kljuc = (u8, u8, bool, bool);
/// pod ovim imenom se cuva lista najboljih u kvizu
const KVIZ: &str = "kviz";
const NAJBOLJI: ploca::Polje = (44.0, 18.0, 150.0, 26.0);

#[derive(Clone, Debug, PartialEq)]
pub enum Crtez {
    /// ime, x, y, sirina, visina i deo slike (0..1) koji se vidi
    Slika(String, f32, f32, f32, f32, [f32; 4]),
    Boja([u8; 3], f32, f32, f32, f32),
    /// tekst, x, y, visina, boja, uspravan font, centriran u sirini
    Tekst(String, f32, f32, f32, [u8; 3], Pismo, f32),
    Snimak(f32, f32, f32, f32),
    /// staklo starog televizora preko snimka, vrsta iz crt.rs
    Staklo(f32, f32, f32, f32, u8),
    /// zatamnjenje celog ekrana 0..1
    Mrak(f32),
    /// slika sa providnoscu 0..1
    Duh(String, f32, f32, f32, f32, f32),
    /// providna boja: boja, neprovidnost, x, y, sirina, visina
    Veo([u8; 3], f32, f32, f32, f32, f32),
}
impl Crtez {
    pub fn pomeri(&mut self, dx: f32, dy: f32) {
        match self {
            Crtez::Slika(_, x, y, ..) | Crtez::Boja(_, x, y, ..) | Crtez::Tekst(_, x, y, ..) | Crtez::Snimak(x, y, ..) | Crtez::Staklo(x, y, ..) | Crtez::Duh(_, x, y, ..) | Crtez::Veo(_, _, x, y, ..) => (*x, *y) = (*x + dx, *y + dy),
            Crtez::Mrak(_) => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Nema,
    Izbor,
    Pitanje,
    Tabla,
    Slagalica,
    BumBam,
    Pet,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dugme {
    Ponovo,
    Kraj,
    Abaut,
    Nagrada,
    Vodic,
    Potvrdi,
    Mejl,
    /// deset najboljih u kvizu, u prozoru sa poslednjih pet rezultata
    Najbolji,
    Mini,
    /// igra za jednog do pet igraca
    Drustvo,
    Podesi,
    Preskoci,
}
/// Kako igra popunjava ekran.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Nacin {
    /// 4:3 kao 2002. godine
    #[default]
    Original,
    /// ista slika razvucena preko celog ekrana
    Razvuceno,
    /// novi raspored crtan za 16:9
    Siroko,
}
impl Nacin {
    pub const SVI: [(Nacin, &'static str); 3] = [(Nacin::Original, "original"), (Nacin::Razvuceno, "razvuceno"), (Nacin::Siroko, "siroko")];
    pub fn iz(s: &str) -> Option<Nacin> {
        Self::SVI.iter().find(|x| x.1 == s).map(|x| x.0)
    }
    pub fn ime(self) -> &'static str {
        Self::SVI[self as usize].1
    }
    pub fn sledeci(self) -> Nacin {
        Self::SVI[(self as usize + 1) % 3].0
    }
    /// Velicina zamisljenog platna na kome igra crta.
    pub fn platno(self) -> (f32, f32) {
        if self == Nacin::Siroko { (3200.0 / 3.0, 600.0) } else { (800.0, 600.0) }
    }
}
/// Raspored delova na ekranu: izlazi iz izabranog prikaza i oblika ekrana.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Raspored {
    /// kao 2002, i kad je razvuceno
    Klasik,
    Siroko,
    Dugo,
    /// tabla preko cele visine ekrana, za televizor i telefon
    Krupno,
    KrupnoDugo,
    /// telefon koji stoji uspravno
    Uspravno,
}
impl Raspored {
    /// Raspored slozen od zasebnih delova: prazna podloga, a okvir, semafor, sat i televizor stoje gde treba.
    pub fn slozen(self) -> bool {
        matches!(self, Raspored::Krupno | Raspored::KrupnoDugo | Raspored::Uspravno)
    }
}
/// Red dugmadi u slozenom rasporedu.
const RED_DUGMADI: [Dugme; 7] = [Dugme::Kraj, Dugme::Drustvo, Dugme::Ponovo, Dugme::Mini, Dugme::Nagrada, Dugme::Podesi, Dugme::Abaut];
/// Delovi ekrana koji se u sirokom rasporedu pomeraju zajedno.
#[derive(Clone, Copy, PartialEq)]
enum Deo {
    /// televizor sa panelom, dugmad, unos i komentar
    Glavni,
    Bodovi,
    Voditelj,
    Sat,
    Ikone,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Prozor {
    Rezultati,
    Mejl,
    Abaut,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TvStavka {
    Nastavi,
    PonoviPitanje,
    Drustvo,
    Mini,
    Podesi,
    Rezultati,
    Ponovo,
    Abaut,
    Izlaz,
}

/// Tajmeri originala. Svaki je ili ugasen ili ima trenutak kada okida.
#[derive(Clone, Copy)]
#[repr(usize)]
enum T {
    Snimak,
    Sacekaj,
    Skor,
    Sat,
    Foto,
    Cekaj,
    Govor,
    Plocice,
    Providan,
    Najava,
    Dosada,
    Izlaz,
}
const BR_T: usize = 12;

/// Koraci koji su u originalu isli kroz jedan jedini "Sacekaj" tajmer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Korak {
    PokaziTablu,
    SledeciKliker,
    PocniSlagalicu,
    PocniBumBam,
    SledeceBumBam,
    PocniPeti,
    PocniCetvrti,
    KrajPartije,
    NajavaNivoa,
    OtvoriPitanje,
    SlozenaSlika,
    Podsetnik,
    BiranjePitanja,
    NajavaBumBama,
    NajavaPetog,
    PanelPitanja,
    Klik,
}

#[derive(Clone, Default)]
pub struct Mesto {
    pub polje: Polje,
    pub pitanje: usize,
    /// None dok se ne odgovori, posle toga paket koji je osvojen (nule ako nije tacno)
    pub ishod: Option<Paket>,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Kursor {
    /// None dok kliker ceka pored table
    pub mesto: Option<(usize, usize)>,
    pub boja: u8,
}

/// Poslednjih pet partija: ukupno pa dobitak po nivoima.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Istorija {
    pub partije: Vec<[i32; 6]>,
    /// dan (od 1970) poslednjeg igranja
    pub dan: i64,
    pub zavrsena: bool,
    /// nivo, kategorija i broj pitanja koja su vec bila, da se ne ponavljaju iz partije u partiju
    pub bila: std::collections::BTreeSet<(u8, u8, u8)>,
}
impl Istorija {
    pub fn citaj(t: &str) -> Self {
        let mut i = Istorija::default();
        for l in t.lines() {
            let v: Vec<i64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            match (l.split_whitespace().next(), v.len()) {
                (Some("partija"), 6) => i.partije.push(std::array::from_fn(|k| v[k].clamp(0, 999) as i32)),
                (Some("dan"), 1) => i.dan = v[0],
                (Some("bilo"), 3) => _ = i.bila.insert((v[0] as u8, v[1] as u8, v[2] as u8)),
                (Some("zavrsena"), 1) => i.zavrsena = v[0] != 0,
                _ => {}
            }
        }
        let visak = i.partije.len().saturating_sub(5);
        i.partije.drain(..visak);
        i
    }
    pub fn pisi(&self) -> String {
        let mut s = format!("dan {}\nzavrsena {}\n", self.dan, self.zavrsena as u8);
        for p in &self.partije {
            s += &format!("partija {}\n", p.map(|x| x.to_string()).join(" "));
        }
        for (n, k, b) in &self.bila {
            s += &format!("bilo {n} {k} {b}\n");
        }
        s
    }
}

pub struct Igra {
    /// ekran na dodir: polja su veca, a kad treba kucati pojavi se tastatura
    pub dodir: bool,
    /// Android TV daljinski upravljac: strelice, OK i Nazad upravljaju celom igrom
    pub daljinski: bool,
    /// kursor na tastaturi na ekranu (red 0..4, indeks dirke u redu)
    tast_kursor: (usize, usize),
    /// mini igra cija su pravila procitana
    citana: Option<usize>,
    /// brzi TV meni otvoren tasterom Nazad ili Meni
    tv_meni: Option<usize>,
    /// ekran je bar dva puta siri nego visi
    pub izduzeno: bool,
    /// igra se dzojstikom
    dzojstik: bool,
    cestice: crate::cestice::Cestice,
    /// vreme za ukrase, tece i kad igra stoji
    t_slike: f64,
    /// sta je bilo na tabli i koji je prozor bio otvoren, da se vidi promena
    kljuc: (Kljuc, Kljuc),
    /// od kada je na ekranu sadasnja tabla, i prozor preko nje
    novo_od: (f64, f64),
    /// visina platna kad je ekran uspravan; 0 kad je polozen
    uspravno: f32,
    ekran_w: i32,
    /// prazan prostor levo od platna, u merama igre
    prazno: f32,
    dirka: Option<Taster>,
    pub kat: Katalog,
    pub pitanja: Vec<Pitanje>,
    pub ist: Istorija,
    pub dogadjaji: Vec<Dogadjaj>,
    /// trenutno vreme i trenutak pocetka snimka
    pub t: f64,
    pub snimak_od: f64,
    /// 0 pre igre, 1..5, 6 kraj
    pub nivo: u8,
    pub panel: Panel,
    pub prikaz: i32,
    poeni: i32,
    r: Slucaj,
    danas: i64,
    tajmer: [f64; BR_T],
    korak: Korak,
    /// broj animacije koja ide; 0 je uvodna spica
    pub anim: Option<u8>,
    uvod: usize,
    zbir: [i32; 5],
    /// pocetak partije ceka da brojac dodje do nule
    reset: bool,
    ponavljanja: i32,
    zavrsena: bool,
    poslednji: i32,
    prvi_kliker: bool,
    pub mesta: Vec<Mesto>,
    vidjena: HashSet<usize>,
    /// igrac je zaustavio igru: pitanje je pokriveno, a sat stoji
    pub pauza: bool,
    /// pitanje se cita ponovo dok igrac vec odgovara
    ponavlja: bool,
    nad_satom: bool,
    mis_bio: (f32, f32),
    izabrano: usize,
    nad: Option<usize>,
    pub dozvoljen_izbor: bool,
    odgovoreno: u8,
    tacnih: u8,
    isteklih: u8,
    pub tacan: bool,
    klikeri: [u8; 7],
    tabla: Tabla,
    pub kursor: Option<Kursor>,
    cilj: (usize, usize),
    dobitak: i32,
    foto: (u8, i32),
    sve_vidljivo: bool,
    resenje: bool,
    pub unos: String,
    pub unos_ukljucen: bool,
    pub sekunde: i32,
    pub sat_radi: bool,
    pub slag: Slagalica,
    slika: usize,
    otkriveno: usize,
    pub slag_otkljucana: bool,
    skoro: bool,
    pub bb: Vec<(u8, u8, bool)>,
    pub bb_n: usize,
    bb_tacnih: usize,
    bb_poeni: i32,
    peto: usize,
    peto_vidljivo: bool,
    kom: u8,
    dugme: Option<Dugme>,
    pritisnuto: Option<Dugme>,
    prozor: Option<Prozor>,
    ikona: u8,
    dosada: u32,
    pub izlazi: bool,
    pub op: Opcije,
    podesi: opcije::Tabla,
    pub podesava: bool,
    pub mini: Igraonica,
    /// upis u listu najboljih posle partije: ime, bodovi i kad se pita
    upis: Option<(String, u32, f64)>,
    /// otvorena lista najboljih u kvizu i istaknuto mesto
    lista: Option<Option<usize>>,
    pub mini_otvoren: bool,
    pub drustvo: Drustvo,
    pub drustvo_otvoreno: bool,
    najava_traje: bool,
}

const NIKAD: f64 = f64::INFINITY;
/// Gornji levi ugao sredisnjeg panela.
const PX: f32 = 222.0;
const PY: f32 = 139.0;
const IZBOR_X: [f32; 3] = [56.0, 196.0, 340.0];
const IZBOR_Y: [f32; 3] = [53.0, 165.0, 269.0];
pub const TABLA_X: [f32; 5] = [101.0, 173.0, 245.0, 315.0, 381.0];
pub const TABLA_Y: [f32; 5] = [68.0, 125.0, 180.0, 236.0, 292.0];
const BODOVI: [(f32, f32); 10] = [(28., 179.), (48., 250.), (99., 206.), (129., 263.), (190., 224.), (247., 262.), (300., 223.), (360., 256.), (405., 208.), (459., 247.)];
/// Koliko uzvika KF_DA_n i KF_NE_n postoji u data/zvuk.
/// Sredine slicica pet nivoa u sirokom prikazu, rasporedjene duz celog glavnog prozora.
const IKONA_K: f32 = 1.02;
const SIROKE_IKONE: [f32; 5] = [469., 592., 715., 838., 961.];
const BB_POENI: [i32; 10] = [1, 3, 6, 10, 15, 21, 28, 36, 45, 55];
/// Koliko se slika umanji kad je dole traka sa uputstvima za daljinski.
const UZ_TRAKU: f32 = 0.945;
/// Za koliko je na telefonu (20:9) tabla pomerena udesno.
const DUGO_X: f32 = 650.0 / 3.0;
const CELA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

impl Igra {
    pub fn nova(kat: Katalog, pitanja: Vec<Pitanje>, ist: Istorija, danas: i64, seme: u64) -> Self {
        let vidjena = (0..pitanja.len()).filter(|i| ist.bila.contains(&(pitanja[*i].nivo, pitanja[*i].kategorija, pitanja[*i].broj))).collect();
        let (mini, op) = (kat.mini.clone(), Opcije { ima_ai_glas: !kat.ai_glas.is_empty(), ..Opcije::za(kat.grafika, if kat.remake { 0 } else { 4 }) });
        Igra {
            dodir: false,
            daljinski: false,
            tast_kursor: (1, 0),
            citana: None,
            tv_meni: None,
            izduzeno: false,
            dzojstik: false,
            cestice: Default::default(),
            t_slike: 0.0,
            kljuc: Default::default(),
            novo_od: (-9.0, -9.0),
            uspravno: 0.0,
            ekran_w: 0,
            prazno: 0.0,
            dirka: None,
            kat,
            pitanja,
            ist,
            dogadjaji: vec![],
            t: 0.0,
            snimak_od: 0.0,
            nivo: 0,
            panel: Panel::Nema,
            prikaz: 0,
            poeni: 0,
            r: Slucaj::new(seme),
            danas,
            tajmer: [NIKAD; BR_T],
            korak: Korak::Klik,
            anim: None,
            uvod: 0,
            zbir: [0; 5],
            reset: false,
            ponavljanja: -1,
            zavrsena: false,
            poslednji: 0,
            prvi_kliker: true,
            mesta: vec![Mesto::default(); 9],
            vidjena,
            pauza: false,
            ponavlja: false,
            nad_satom: false,
            mis_bio: (-1.0, -1.0),
            izabrano: 0,
            nad: None,
            dozvoljen_izbor: false,
            odgovoreno: 0,
            tacnih: 0,
            isteklih: 0,
            tacan: false,
            klikeri: [0; 7],
            tabla: Tabla::default(),
            kursor: None,
            cilj: (0, 0),
            dobitak: 0,
            foto: (0, 0),
            sve_vidljivo: false,
            resenje: false,
            unos: String::new(),
            unos_ukljucen: false,
            sekunde: 0,
            sat_radi: false,
            slag: Slagalica(Slagalica::RESENO),
            slika: 0,
            otkriveno: 0,
            slag_otkljucana: false,
            skoro: true,
            bb: vec![],
            bb_n: 0,
            bb_tacnih: 0,
            bb_poeni: 0,
            peto: 0,
            peto_vidljivo: false,
            kom: 0,
            dugme: None,
            pritisnuto: None,
            prozor: None,
            ikona: 0,
            dosada: 0,
            izlazi: false,
            op, podesi: Default::default(), podesava: false,
            mini: Igraonica::sa(seme).sa_igrama(mini),
            upis: None,
            lista: None,
            mini_otvoren: false,
            drustvo: Drustvo::default(),
            drustvo_otvoreno: false,
            najava_traje: false,
        }
    }

    pub fn postavi_daljinski(&mut self, da: bool) {
        self.daljinski = da;
        self.op.tv_rezim = da;
        self.mini.daljinski = da;
        self.drustvo.daljinski = da;
    }
    /// Dzojstik upravlja isto kao TV daljinski, ali se od igara i podesavanja nista ne sklanja.
    pub fn postavi_dzojstik(&mut self, da: bool) {
        if da == self.dzojstik || self.op.tv_rezim {
            return;
        }
        (self.dzojstik, self.daljinski, self.mini.daljinski, self.drustvo.daljinski) = (da, da, da, da);
        if da && self.panel == Panel::Izbor && self.dozvoljen_izbor && self.nad.is_none() {
            self.nad = (0..9).find(|i| self.mesta[*i].ishod.is_none());
        }
    }
    /// Dole je traka sa uputstvima, a sve ostalo je malo umanjeno iznad nje.
    fn sa_trakom(&self) -> bool {
        (self.op.tv_rezim || self.dzojstik) && self.op.uputstva && self.uvod == 0 && self.uspravno == 0.0
    }
    /// Tacka platna -> tacka igre kad je slika umanjena zbog trake, i obrnuto.
    pub fn iz_trake(&self, (x, y): (f32, f32)) -> (f32, f32) {
        if self.sa_trakom() { ((x - self.platno().0 * (1.0 - UZ_TRAKU) / 2.0) / UZ_TRAKU, y / UZ_TRAKU) } else { (x, y) }
    }
    pub fn u_traku(&self, (x, y): (f32, f32)) -> (f32, f32) {
        if self.sa_trakom() { (x * UZ_TRAKU + self.platno().0 * (1.0 - UZ_TRAKU) / 2.0, y * UZ_TRAKU) } else { (x, y) }
    }
    /// Sta koje dugme na daljinskom radi bas sada; ide istim redom kao `taster`.
    pub fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        if self.uvod > 0 {
            return vec![(K::Ok, "preskoči uvod")];
        }
        if self.podesava {
            return if self.podesi.red.is_none() { vec![(K::LevoDesno, "druga kartica"), (K::Dole, "na podešavanja"), (K::Nazad, "zatvori")] } else { vec![(K::GoreDole, "biraj red"), (K::LevoDesno, "promeni"), (K::Nazad, "zatvori")] };
        }
        if self.tv_meni.is_some() {
            return vec![(K::GoreDole, "biraj"), (K::Ok, "potvrdi"), (K::Nazad, "nastavi igru")];
        }
        if self.trazi_sistemski_unos() {
            return vec![(K::Ok, "otvori tastaturu, pa potvrdi odgovor"), (K::Nazad, "sakrij tastaturu")];
        }
        if self.trazi_tekst() {
            let ime = self.ime_sad().is_some();
            return vec![(K::Strelice, "biraj slovo"), (K::Ok, "ukucaj ga"), (K::Nista, if ime { "Na kraju izaberi „Potvrdi“" } else { "Kad napišeš odgovor, izaberi „Potvrdi“" }), (K::Nazad, if ime { "odustani" } else { "meni" })];
        }
        if self.drustvo_otvoreno {
            return self.drustvo.komande();
        }
        if self.mini_otvoren {
            return self.mini.komande();
        }
        if self.pauza {
            return vec![(K::Ok, "nastavi igru"), (K::Meni, "meni")];
        }
        if self.lista.is_some() || self.prozor.is_some() {
            return vec![(K::Ok, "zatvori")];
        }
        let mut v = match self.panel {
            _ if self.moze_da_preskoci() => vec![(K::Ok, "preskoči priču")],
            Panel::Izbor if self.dozvoljen_izbor => vec![(K::Strelice, "biraj polje"), (K::Ok, "otvori pitanje")],
            Panel::Tabla if self.stavlja() => vec![(K::Strelice, "pomeraj kliker"), (K::Ok, "spusti ga")],
            Panel::Slagalica if self.slag_otkljucana => vec![(K::Strelice, "guraj pločicu na prazno mesto")],
            Panel::BumBam if self.sat_radi => vec![(K::Levo, "DA, tačno je"), (K::Desno, "NE, nije tačno")],
            Panel::Pitanje if self.unos_ukljucen => vec![(K::GoreDole, "biraj odgovor"), (K::Ok, "potvrdi")],
            _ => vec![(K::Nista, "Slušaj voditelja")],
        };
        v.push((K::Nazad, "meni: društvo, mini igre, podešavanja"));
        v
    }
    fn crtaj_traku(&self, o: &mut Vec<Crtez>) {
        let (w, h) = self.platno();
        // podloga ostaje preko celog ekrana, a ako je u njoj nacrtan i okvir, umanjuje se i ona
        let od = if self.raspored().slozen() { 1 } else { 0 };
        Self::skaliraj(&mut o[od..], (UZ_TRAKU, w * (1.0 - UZ_TRAKU) / 2.0, 0.0));
        if od == 0 {
            o.insert(0, Crtez::Boja([22, 92, 66], 0.0, 0.0, w, h));
        }
        let y = h * UZ_TRAKU;
        o.push(Crtez::Boja([44, 10, 84], 0.0, y, w, h - y));
        o.push(Crtez::Boja([255, 206, 40], 0.0, y, w, 1.5));
        crate::komande::traka(o, &self.komande(), self.dzojstik, (12.0, y + 2.5, w - 24.0, h - y - 4.0));
    }
    pub fn dzojstik(&self) -> bool {
        self.dzojstik
    }
    /// Android TV: igre koje traze mis, sitna polja ili mnogo kucanja se ne nude ni u meniju ni u drustvu.
    pub fn postavi_tv(&mut self) {
        self.postavi_daljinski(true);
        self.kat.mini.retain(|i| !crate::igraonica::teska_na_tv(*i));
        self.mini.postavi_igre(self.kat.mini.clone());
    }
    pub fn tv_meni_otvoren(&self) -> bool {
        self.tv_meni.is_some()
    }
    fn tv_meni_stavke(&self) -> Vec<(TvStavka, &'static str)> {
        let mut v = vec![(TvStavka::Nastavi, "Nastavi igru")];
        if self.unos_ukljucen && self.panel == Panel::Pitanje && self.kat.zvuk.contains_key(&format!("N{}_P{}", self.nivo, self.oznaka())) {
            v.push((TvStavka::PonoviPitanje, "Ponovi pitanje"));
        }
        if !self.kat.remake {
            v.push((TvStavka::Drustvo, "Igraj u društvu (1–5)"));
            v.push((TvStavka::Mini, "Mini igre"));
        }
        v.push((TvStavka::Podesi, "Podešavanja"));
        v.push((TvStavka::Rezultati, "Rezultati"));
        if self.nivo > 0 {
            v.push((TvStavka::Ponovo, "Nova partija"));
        }
        v.push((TvStavka::Abaut, "O igri"));
        v.push((TvStavka::Izlaz, "Izađi iz igre"));
        v
    }
    fn otvori_tv_meni(&mut self) {
        if self.izlazi || self.uvod > 0 || self.tv_meni.is_some() {
            return;
        }
        self.tv_meni = Some(0);
        self.prozor = None;
        self.iskljuci(T::Najava);
        self.stani_najavu();
        self.javi(Dogadjaj::Pauza(self.zamrznuto()));
        self.efekat(0);
    }
    fn zatvori_tv_meni(&mut self) {
        if self.tv_meni.take().is_some() {
            self.javi(Dogadjaj::Pauza(self.zamrznuto()));
        }
    }
    fn uradi_tv_meni(&mut self, s: TvStavka) {
        self.zatvori_tv_meni();
        match s {
            TvStavka::Nastavi => self.pauziraj(false),
            TvStavka::PonoviPitanje => {
                self.pauziraj(false);
                self.ponovi_pitanje();
            }
            TvStavka::Drustvo => self.drustvo_prozor(true),
            TvStavka::Mini => self.mini_prozor(true),
            TvStavka::Podesi => self.podesavanja(true),
            TvStavka::Rezultati => {
                self.pauziraj(false);
                self.lista = None;
                self.prozor = Some(Prozor::Rezultati);
            }
            TvStavka::Ponovo => self.ponovo(),
            TvStavka::Abaut => {
                self.pauziraj(false);
                self.prozor = Some(Prozor::Abaut);
            }
            TvStavka::Izlaz => self.izadji(),
        }
    }
    fn dirke_redovi(&self) -> Vec<Vec<(ploca::Polje, Taster, &'static str)>> {
        const RED: [&[&str]; 4] = [
            &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "Briši"],
            &["Q", "W", "E", "R", "T", "Z", "U", "I", "O", "P", "Š", "Đ"],
            &["A", "S", "D", "F", "G", "H", "J", "K", "L", "Č", "Ć", "Ž"],
            &["Y", "X", "C", "V", "B", "N", "M", ",", "Razmak", "U redu"],
        ];
        // u uzak stubac staje samo osam dirki u redu, pa idu azbucnim redom latinice
        const USKO: [&[&str]; 6] = [
            &["1", "2", "3", "4", "5", "6", "7", "8"],
            &["9", "0", "A", "B", "C", "Č", "Ć", "D"],
            &["Đ", "E", "F", "G", "H", "I", "J", "K"],
            &["L", "M", "N", "O", "P", "Q", "R", "S"],
            &["Š", "T", "U", "V", "W", "X", "Y", "Z"],
            &["Ž", ",", "Briši", "Razmak", "U redu"],
        ];
        let (x, y, w, h) = self.mesto_tastature();
        let (red, n): (&[&[&str]], f32) = if self.raspored() == Raspored::Krupno { (&USKO, 8.0) } else { (&RED, 12.0) };
        let (k, v) = (w / n, h / red.len() as f32);
        red.iter()
            .enumerate()
            .map(|(r, red)| {
                let mut i = 0.0;
                red.iter()
                    .map(|&s| {
                        let (n, t) = match s {
                            "Briši" => (2.0, Taster::Brisi),
                            "Razmak" => (2.0, Taster::Razmak),
                            "U redu" => (2.0, Taster::Potvrda),
                            _ => (1.0, Taster::Slovo(s.chars().next().unwrap())),
                        };
                        let p = (x + i * k, y + r as f32 * v, n * k, v);
                        i += n;
                        (p, t, s)
                    })
                    .collect()
            })
            .collect()
    }
    // ------------------------------------------------------------ vreme

    /// `uvod`: da li se prikazuju uvodne spice.
    pub fn pocni(&mut self, uvod: bool) {
        self.ukljuci(T::Dosada, 60.0);
        if uvod {
            self.pusti_uvod(1);
        } else {
            self.pozdrav();
        }
    }
    fn pusti_uvod(&mut self, n: usize) {
        self.uvod = n;
        self.anim = Some(0);
        self.snimak_od = self.t;
        self.javi(Dogadjaj::Snimak(["KMINTRO", "DTVINTRO"][n - 1].into()));
        self.ukljuci(T::Snimak, self.kat.uvod[n - 1]);
    }
    pub fn u_uvodu(&self) -> bool {
        self.uvod > 0
    }
    fn ukljuci(&mut self, t: T, za: f64) {
        self.tajmer[t as usize] = self.t + za;
    }
    fn iskljuci(&mut self, t: T) {
        self.tajmer[t as usize] = NIKAD;
    }
    fn radi(&self, t: T) -> bool {
        self.tajmer[t as usize] < NIKAD
    }
    fn cekaj(&mut self, k: Korak, za: f64) {
        self.korak = k;
        self.ukljuci(T::Sacekaj, za);
    }
    fn javi(&mut self, d: Dogadjaj) {
        self.dogadjaji.push(d);
    }
    fn efekat(&mut self, n: u8) {
        self.javi(Dogadjaj::Efekat(n));
    }

    fn vibriraj(&mut self, jacina: f32, ms: u32) {
        if self.daljinski && self.op.vibracija {
            self.javi(Dogadjaj::Vibracija(jacina, ms));
        }
    }
    fn iskre(&mut self, koliko: usize) {
        if self.op.cestice {
            let (k, a, b) = self.deo(Deo::Glavni);
            self.cestice.iskre((PX + 259.0) * k + a, (PY + 170.0) * k + b, koliko);
        }
    }
    fn konfete(&mut self) {
        if self.op.cestice {
            let w = self.platno().0;
            self.cestice.konfete(w, 110);
        }
    }
    /// Konfete, prelazi i vibracija: menjaju samo ono sto se vidi.
    fn ukrasi(&mut self, dt: f64) {
        self.t_slike += dt;
        self.cestice.napred(dt as f32);
        let (faza, reseno) = self.drustvo.stanje_slike();
        let tabla = (self.panel as u8, if self.drustvo_otvoreno { 1 + faza } else { 0 }, false, false);
        let prozor = (self.prozor.map_or(0, |p| 1 + p as u8), self.mini.igra.map_or(0, |i| 1 + i as u8), self.podesava || self.tv_meni.is_some(), self.mini_otvoren || self.pauza || self.lista.is_some());
        if tabla != self.kljuc.0 {
            self.novo_od.0 = self.t_slike;
            if self.drustvo_otvoreno && tabla.1 != self.kljuc.0.1 {
                match reseno {
                    Some(true) if self.drustvo.na_kraju() => self.konfete(),
                    Some(true) => {
                        self.iskre(45);
                        self.vibriraj(0.5, 180);
                    }
                    Some(false) => self.vibriraj(0.9, 350),
                    None => {}
                }
            }
        }
        if prozor != self.kljuc.1 {
            self.novo_od.1 = self.t_slike;
        }
        self.kljuc = (tabla, prozor);
    }
    /// Pomera vreme i okida sve sto je na redu, tacnim redosledom.
    pub fn napred(&mut self, dt: f64) {
        self.ukrasi(dt);
        if self.mini_otvoren {
            let i = self.mini.napred(dt as f32);
            self.ishod_mini(i);
        }
        if self.drustvo_otvoreno && !self.podesava {
            self.drustvo.napred(dt as f32, &self.mini.liste);
            self.iz_drustva();
        }
        if self.zamrznuto() {
            return; // glavna igra stoji dok je otvorena mini igra ili podesavanje
        }
        let cilj = self.t + dt;
        while let Some((i, kad)) = (0..BR_T).map(|i| (i, self.tajmer[i])).filter(|x| x.1 <= cilj).min_by(|a, b| a.1.total_cmp(&b.1)) {
            self.t = self.t.max(kad);
            self.tajmer[i] = NIKAD;
            const SVI: [T; BR_T] = [T::Snimak, T::Sacekaj, T::Skor, T::Sat, T::Foto, T::Cekaj, T::Govor, T::Plocice, T::Providan, T::Najava, T::Dosada, T::Izlaz];
            match SVI[i] {
                T::Snimak => self.kraj_snimka(),
                T::Sacekaj => self.uradi(self.korak),
                T::Skor => self.korak_skora(),
                T::Sat => self.otkucaj(),
                T::Foto => self.odmotaj_fotografiju(),
                T::Cekaj => self.procitaj_pitanje(),
                T::Govor => self.kraj_govora(),
                T::Plocice => self.otkrij_plocicu(),
                T::Providan => self.korak_providnog(),
                T::Najava => self.najavi_dugme(),
                T::Dosada => {
                    self.ukljuci(T::Dosada, 60.0);
                    self.dosada += 1;
                    if self.dosada % 10 == 0 && self.uvod == 0 {
                        self.voditelj(0x34, false);
                    }
                }
                T::Izlaz => self.javi(Dogadjaj::Kraj),
            }
        }
        self.t = cilj;
    }

    // ------------------------------------------------------------ voditelj

    /// `prekini`: da li sme da prekine animaciju koja vec ide.
    fn voditelj(&mut self, broj: u8, prekini: bool) {
        if self.izlazi || !prekini && self.anim.is_some() {
            return;
        }
        let v = self.kat.anim.get(&broj).map_or(0, |v| v.len());
        let k = self.r.br(v);
        self.voditelj_v(broj, k);
    }
    fn voditelj_v(&mut self, broj: u8, varijanta: usize) {
        let traje = self.kat.anim.get(&broj).and_then(|v| v.get(varijanta)).copied().unwrap_or(1.0);
        self.stani_najavu();
        self.anim = Some(broj);
        self.snimak_od = self.t;
        self.javi(Dogadjaj::Snimak(format!("K{broj:03}_{}", varijanta + 1)));
        self.ukljuci(T::Snimak, traje);
    }
    fn prekini_voditelja(&mut self) {
        if self.anim.take().is_some() {
            self.iskljuci(T::Snimak);
            self.javi(Dogadjaj::StaniSnimak);
        }
    }
    /// 0..1 za 1. i 4. nivo; 4. nivo nosi duplo.
    fn mnozilac(&self) -> i32 {
        (self.nivo >> 2) as i32 + 1
    }
    fn pozdrav(&mut self) {
        let dana = self.danas - self.ist.dan;
        let kako = match self.ist.partije.last() {
            Some(p) if self.ist.zavrsena && p[0] >= 101 => 2,
            Some(p) if self.ist.zavrsena && p[0] >= 61 => 1,
            _ => 0,
        };
        let a = match () {
            _ if self.ist.partije.is_empty() => 1,
            _ if dana < 3 => 2 + kako,
            _ if dana < 11 => 8 + kako,
            _ => 5 + kako,
        };
        self.ist.zavrsena = false;
        self.voditelj(a, true);
    }
    fn kraj_snimka(&mut self) {
        let Some(a) = self.anim.take() else { return };
        match a {
            0 if self.uvod == 1 => self.pusti_uvod(2),
            0 => {
                self.uvod = 0;
                self.pozdrav();
            }
            1..=0xa => {
                self.ponavljanja += !self.zavrsena as i32;
                self.reset_partije();
            }
            0xb..=0xd | 0xf..=0x12 | 0x57 => self.cekaj(Korak::BiranjePitanja, 0.11),
            0xe => self.izadji(),
            0x1b | 0x1c => self.cekaj(Korak::PokaziTablu, 1.0),
            0x1d..=0x2a if a % 2 == 1 => {
                let grupa = self.mesta[self.izabrano].polje.grupa as i32;
                self.dodaj(grupa * self.mnozilac());
            }
            0x1e..=0x2a => self.cekaj(Korak::PokaziTablu, 2.5),
            0x2c => self.ukljuci(T::Providan, 0.55),
            0x2e..=0x33 => self.dodaj(self.dobitak * self.mnozilac()),
            0x36..=0x3a => {
                self.nivo += 1;
                self.cekaj(if self.nivo == 2 { Korak::PocniSlagalicu } else { Korak::PocniPeti }, 0.5);
            }
            0x3b => {
                self.slag_otkljucana = true;
                self.sekunde = 300;
                self.pokreni_sat(1.0);
                self.kom = 3;
            }
            0x3f => self.dodaj(self.poeni),
            0x40 | 0x7a => self.cekaj(Korak::PocniBumBam, 0.5),
            0x41 | 0x43..=0x56 => self.cekaj(Korak::SledeceBumBam, 1.0),
            0x58 => {
                self.pokreni_sat(3.0);
                self.unos.clear();
                self.unos_ukljucen = true;
                self.kom = 8;
                self.peto_vidljivo = true;
            }
            0x5c | 0x5e => self.cekaj(Korak::KrajPartije, 0.5),
            0x5d => self.dodaj(self.poeni),
            _ => {}
        }
    }

    // ------------------------------------------------------------ poeni

    fn dodaj(&mut self, n: i32) {
        self.poeni = (self.poeni + n).min(999);
        self.ukljuci(T::Skor, 0.11);
    }
    fn korak_skora(&mut self) {
        let d = self.poeni - self.prikaz;
        if d != 0 {
            self.efekat(2);
            self.prikaz += d.signum();
            if self.prikaz != self.poeni {
                let sporo = self.panel != Panel::Nema && !self.reset;
                return self.ukljuci(T::Skor, if sporo { 0.11 } else { 0.055 });
            }
        }
        if self.reset {
            self.reset = false;
            self.nivo = 1;
            self.pripremi_nivo();
            return self.cekaj(Korak::NajavaNivoa, 0.5);
        }
        match self.panel {
            Panel::Pitanje => self.cekaj(Korak::PokaziTablu, 2.5),
            Panel::Tabla => self.cekaj(Korak::SledeciKliker, 0.5),
            Panel::Slagalica => self.cekaj(Korak::PocniBumBam, 0.5),
            Panel::BumBam => self.cekaj(Korak::PocniCetvrti, 0.5),
            Panel::Pet => self.cekaj(Korak::KrajPartije, 0.5),
            Panel::Izbor | Panel::Nema => {}
        }
    }
    fn reset_partije(&mut self) {
        self.zbir = [0; 5];
        self.poeni = 0;
        self.sekunde = 0;
        self.reset = true;
        self.prvi_kliker = true;
        self.ikona = 1;
        self.ukljuci(T::Skor, 0.055);
    }

    // ------------------------------------------------------------ koraci

    fn uradi(&mut self, k: Korak) {
        match k {
            Korak::PokaziTablu => {
                self.panel = Panel::Tabla;
                self.kom = self.tacan as u8;
                self.cekaj(Korak::SledeciKliker, 0.5);
            }
            Korak::SledeciKliker => self.sledeci_kliker(),
            Korak::PocniSlagalicu => {
                self.zbir[0] = self.poeni;
                self.unos.clear();
                self.panel = Panel::Slagalica;
                self.ikona = 2;
                self.kom = 0;
                self.skoro = true;
                self.slag_otkljucana = false;
                self.slika = self.r.br(self.kat.mozaika.max(1)) + 1;
                self.slag = Slagalica::slucajna(&mut self.r);
                self.otkriveno = 0;
                self.ukljuci(T::Plocice, 0.495);
            }
            Korak::PocniBumBam => {
                self.zbir[1] = self.poeni;
                self.nivo = 3;
                self.bb = (1..=10)
                    .map(|k| {
                        let v: Vec<_> = self.kat.bumbam.iter().filter(|p| p.0 == k).copied().collect();
                        if v.is_empty() { (0, 0, true) } else { v[self.r.br(v.len())] }
                    })
                    .collect();
                (self.bb_n, self.bb_tacnih, self.bb_poeni) = (0, 0, 0);
                self.sekunde = 60;
                self.panel = Panel::BumBam;
                self.kom = 5;
                self.ikona = 3;
                self.cekaj(Korak::NajavaBumBama, 0.22);
            }
            Korak::SledeceBumBam => {
                self.bb_n += 1;
                if self.bb_n <= 10 {
                    let (k, q, _) = self.bb[self.bb_n - 1];
                    self.govor(format!("N3_A{k:02}_{q:02}"));
                    self.pokreni_sat(2.0);
                } else if self.bb_poeni > 0 {
                    self.dodaj(self.bb_poeni);
                } else {
                    self.cekaj(Korak::PocniCetvrti, 0.5);
                }
            }
            Korak::PocniCetvrti => {
                self.zbir[2] = self.poeni;
                self.nivo = 4;
                self.prvi_kliker = true;
                self.pripremi_nivo();
                self.cekaj(Korak::NajavaNivoa, 0.5);
            }
            Korak::PocniPeti => {
                self.zbir[3] = self.poeni;
                self.peto = self.izvuci(5, None);
                self.peto_vidljivo = false;
                self.unos.clear();
                self.sekunde = self.pitanja[self.peto].broj as i32 * 60;
                self.panel = Panel::Pet;
                self.ikona = 5;
                self.kom = 0;
                self.cekaj(Korak::NajavaPetog, 0.22);
            }
            Korak::KrajPartije => {
                self.zavrsena = true;
                self.nivo = 6;
                self.zbir[4] = self.poeni;
                self.poslednji = self.poeni;
                let p = self.poeni;
                let rekord = !self.ist.partije.is_empty() && self.ist.partije.iter().all(|x| x[0] < p);
                let z = self.zbir;
                self.ist.partije.push([p, z[0], z[1] - z[0], z[2] - z[1], z[3] - z[2], z[4] - z[3]]);
                if self.ist.partije.len() > 5 {
                    self.ist.partije.remove(0);
                }
                self.ist.zavrsena = true;
                self.ist.dan = self.danas;
                self.javi(Dogadjaj::Sacuvaj);
                if p > 0 && !self.kat.remake && self.mini.liste.mesto(KVIZ, p as u32, false).is_some() {
                    // jos malo se vidi zavrsena tabla
                    self.upis = Some((self.mini.liste.poslednje.clone(), p as u32, self.t + 2.5));
                }
                self.voditelj(zavrsna_rec(p, rekord), true);
                self.kom = 9;
            }
            Korak::NajavaNivoa => {
                let a = match (self.nivo, self.zavrsena, self.ponavljanja) {
                    (4, _, _) => 0x57,
                    (_, true, _) if self.poslednji < 61 => 0xf,
                    (_, true, _) if self.poslednji < 101 => 0x10,
                    (_, true, _) => 0x11,
                    (_, _, ..=0) => 0x12,
                    (_, _, 1 | 2) => 0xb,
                    (_, _, 3) => 0xc,
                    (_, _, 4) => 0xd,
                    // posle petog odustajanja zaredom voditelju prekipi i gasi igru, kao u originalu
                    _ => 0xe,
                };
                if self.nivo == 1 {
                    self.zavrsena = false;
                }
                self.voditelj(a, true);
            }
            Korak::OtvoriPitanje => {
                self.voditelj(0x12 + self.mesta[self.izabrano].polje.grupa, true);
                self.foto = (1, 16);
                self.ukljuci(T::Foto, 0.055);
            }
            Korak::SlozenaSlika => self.voditelj(0x3f, true),
            Korak::Podsetnik => {
                if self.sat_radi {
                    self.voditelj(0x75, true);
                }
            }
            Korak::BiranjePitanja => {
                let a = match self.odgovoreno {
                    0 => 0x76,
                    1..=7 if self.tacan => 0x77,
                    1..=7 => 0x76,
                    _ => 0x78,
                };
                self.voditelj(a, true);
            }
            Korak::NajavaBumBama => self.voditelj(0x41, true),
            Korak::NajavaPetog => self.voditelj(0x58, true),
            Korak::PanelPitanja => {
                self.panel = Panel::Pitanje;
                self.sve_vidljivo = false;
                self.resenje = false;
                self.foto = (0, 0);
                self.unos.clear();
                self.kom = 0;
                self.cekaj(Korak::OtvoriPitanje, 0.5);
            }
            Korak::Klik => self.efekat(4),
        }
    }

    fn izvuci(&mut self, nivo: u8, kat: Option<u8>) -> usize {
        let sva: Vec<usize> = (0..self.pitanja.len()).filter(|i| self.pitanja[*i].nivo == nivo && kat.is_none_or(|k| self.pitanja[*i].kategorija == k)).collect();
        let mut nova: Vec<usize> = sva.iter().copied().filter(|i| !self.vidjena.contains(i)).collect();
        if nova.is_empty() {
            for i in &sva {
                self.vidjena.remove(i);
                let p = &self.pitanja[*i];
                self.ist.bila.remove(&(p.nivo, p.kategorija, p.broj));
            }
            nova = sva;
        }
        let i = nova[self.r.br(nova.len())];
        self.vidjena.insert(i);
        let p = &self.pitanja[i];
        self.ist.bila.insert((p.nivo, p.kategorija, p.broj));
        i
    }
    /// Pocetak 1. i 4. nivoa: nova podela pitanja i prazna tabla.
    fn pripremi_nivo(&mut self) {
        let p = podeli(&mut self.r);
        self.mesta = p.iter().map(|p| Mesto { polje: *p, pitanje: self.izvuci(self.nivo, Some(p.kategorija)), ishod: None }).collect();
        self.tabla = Tabla::default();
        self.klikeri = [0; 7];
        self.kursor = None;
        self.nad = if self.daljinski { Some(0) } else { None };
        (self.odgovoreno, self.tacnih, self.isteklih) = (0, 0, 0);
        self.dozvoljen_izbor = true;
        self.panel = Panel::Izbor;
        self.kom = 2;
        self.ikona = self.nivo;
    }

    // ------------------------------------------------------------ pitanje

    fn izaberi(&mut self, i: usize) {
        self.prekini_voditelja();
        self.izabrano = i;
        self.nad = None;
        self.dozvoljen_izbor = false;
        self.odgovoreno += 1;
        self.efekat(4);
        self.cekaj(Korak::PanelPitanja, 0.9);
    }
    fn odmotaj_fotografiju(&mut self) {
        let (faza, e) = self.foto;
        self.foto = match (faza, e) {
            (1, 1) => (2, 0),
            (1, e) => (1, e - 1),
            (2, 14) => (3, 0),
            (2, e) => (2, e + 1),
            _ => {
                self.foto = (4, 0);
                self.sve_vidljivo = true;
                self.sekunde = 10 + 10 * self.mesta[self.izabrano].polje.grupa as i32;
                self.kom = self.pitanje().komentar;
                return self.ukljuci(T::Cekaj, 0.22);
            }
        };
        self.ukljuci(T::Foto, 0.055);
    }
    fn pitanje(&self) -> &Pitanje {
        &self.pitanja[if self.panel == Panel::Pet { self.peto } else { self.mesta[self.izabrano].pitanje }]
    }
    fn oznaka(&self) -> String {
        let p = self.pitanje();
        format!("{:02}_{:02}", p.kategorija, p.broj)
    }
    fn govor(&mut self, ime: String) {
        let traje = self.kat.zvuk.get(&ime).copied().unwrap_or(1.0);
        self.stani_najavu();
        self.ponavlja = false;
        self.javi(Dogadjaj::Govor(ime));
        self.ukljuci(T::Govor, traje);
    }
    fn stani_govor(&mut self) {
        if self.radi(T::Govor) {
            self.iskljuci(T::Govor);
            self.javi(Dogadjaj::StaniGovor);
        }
    }
    fn procitaj_pitanje(&mut self) {
        if self.anim.is_some() {
            return self.ukljuci(T::Cekaj, 0.22);
        }
        self.govor(format!("N{}_P{}", self.nivo, self.oznaka()));
    }
    /// Procita pitanje jos jednom; sat za to vreme ide dalje.
    fn ponovi_pitanje(&mut self) {
        let ime = format!("N{}_P{}", self.nivo, self.oznaka());
        if self.unos_ukljucen && self.panel == Panel::Pitanje && self.kat.zvuk.contains_key(&ime) {
            self.govor(ime);
            self.ponavlja = true;
        }
    }
    fn na_pitanju(&self, x: f32, y: f32) -> bool {
        let (a, b) = self.u_delu(Deo::Glavni, x, y);
        self.unos_ukljucen && self.panel == Panel::Pitanje && ploca::u((55., 43., 267., 291.), a - PX, b - PY)
    }
    fn na_satu(&self, x: f32, y: f32) -> bool {
        let (a, b) = self.u_delu(Deo::Sat, x, y);
        self.moze_pauza() && ploca::u((55., 473., 107., 48.), a, b)
    }
    fn moze_pauza(&self) -> bool {
        (1..=5).contains(&self.nivo) && self.panel != Panel::Nema && !self.izlazi && self.uvod == 0 && !self.mini_otvoren && !self.podesava && !self.drustvo_otvoreno
    }
    /// Zaustavlja kviz na bilo kom mestu i posle nastavlja tacno odatle.
    pub fn pauziraj(&mut self, da: bool) {
        if da == self.pauza || da && !self.moze_pauza() {
            return;
        }
        self.pauza = da;
        self.prozor = None;
        self.iskljuci(T::Najava);
        self.stani_najavu();
        self.javi(Dogadjaj::Pauza(self.zamrznuto()));
    }
    fn kraj_govora(&mut self) {
        if std::mem::take(&mut self.ponavlja) {
            return;
        }
        if self.panel == Panel::Pitanje {
            self.unos_ukljucen = true;
            self.pokreni_sat(1.0);
            if self.nivo == 1 && self.odgovoreno == 1 {
                self.cekaj(Korak::Podsetnik, 3.0);
            }
        }
    }
    fn potvrdi(&mut self) {
        if self.unos_ukljucen && !self.unos.trim().is_empty() {
            self.oceni(false);
        }
    }
    fn oceni(&mut self, isteklo: bool) {
        let prazno = self.unos.trim().is_empty();
        let ocena = proveri(self.pitanje(), &self.unos);
        if ocena == Ocena::NijeBroj && !isteklo {
            self.zaustavi_sat();
            self.unos.clear();
            return self.pokreni_sat(1.0);
        }
        self.zaustavi_sat();
        self.stani_govor();
        if self.radi(T::Sacekaj) && self.korak == Korak::Podsetnik {
            self.iskljuci(T::Sacekaj);
        }
        self.unos_ukljucen = false;
        let dobro = ocena == Ocena::Tacno;
        if dobro {
            self.iskre(if self.panel == Panel::Pet { 90 } else { 45 });
        }
        self.vibriraj(if dobro { 0.5 } else { 0.9 }, if dobro { 180 } else { 350 });
        if self.panel == Panel::Pet {
            return self.voditelj(if dobro { 0x5d } else if prazno { 0x5c } else { 0x5e }, true);
        }
        self.tacan = dobro;
        self.tacnih += dobro as u8;
        let m = &mut self.mesta[self.izabrano];
        let osvojeno = if dobro { m.polje.paket } else { [0; 5] };
        m.ishod = Some(osvojeno);
        self.klikeri = [0; 7];
        self.klikeri[1..6].copy_from_slice(&osvojeno);
        self.klikeri[PROVIDAN as usize] = !dobro as u8;
        self.resenje = true;
        let a = if prazno && !dobro {
            self.isteklih += 1;
            if self.isteklih < 3 { 0x1b } else { 0x1c }
        } else {
            let pct = 100 * self.tacnih as i32 / self.odgovoreno as i32;
            let (a, malo, puno) = match (self.odgovoreno, dobro) {
                (..=2, _) => (0x1d, 0, 101),
                (3..=8, true) => (0x1f, 25, 81),
                (3..=8, false) => (0x1f, 21, 71),
                _ => (0x25, 31, 71),
            };
            let stepen = if self.odgovoreno <= 2 || pct < malo { 0 } else if pct < puno { 2 } else { 4 };
            a + stepen + !dobro as u8
        };
        self.voditelj(a, true);
    }

    // ------------------------------------------------------------ stoperica

    fn pokreni_sat(&mut self, za: f64) {
        self.efekat(10);
        self.sat_radi = true;
        self.ukljuci(T::Sat, za);
    }
    fn zaustavi_sat(&mut self) {
        if self.sat_radi {
            self.efekat(10);
        }
        self.sat_radi = false;
        self.iskljuci(T::Sat);
    }
    fn otkucaj(&mut self) {
        self.sekunde -= 1;
        self.ukljuci(T::Sat, 1.0);
        // poslednjih deset sekundi se cuje, a u BumBamu sat otkucava sve vreme
        if self.panel == Panel::BumBam || !self.kat.remake && self.op.otkucaj && (0..10).contains(&self.sekunde) {
            self.efekat(7);
        }
        match (self.panel, self.sekunde) {
            (Panel::Pitanje, 10) => self.voditelj(0x18, true),
            (Panel::Pitanje, 5) => self.voditelj(0x19, true),
            (Panel::Slagalica, 30) => self.voditelj(0x3c, true),
            (Panel::Slagalica, 10) => {
                if self.nadomak() {
                    self.voditelj(0x3e, false);
                } else {
                    self.voditelj(0x3d, true);
                }
            }
            (Panel::Pet, 60) => self.voditelj(0x59, true),
            (Panel::Pet, 15) => self.voditelj(0x5a, true),
            (Panel::Pet, 3) => self.voditelj(0x5b, true),
            (Panel::Pitanje | Panel::Pet, ..=0) => self.oceni(true),
            (Panel::Slagalica, ..=0) => {
                self.zaustavi_sat();
                self.slag_otkljucana = false;
                self.voditelj(if self.skoro { 0x40 } else { 0x7a }, true);
            }
            (Panel::BumBam, ..=0) => self.oceni_bumbam(false),
            _ => {}
        }
    }

    // ------------------------------------------------------------ klikeri na tabli

    fn sledeci_kliker(&mut self) {
        self.kursor = None;
        let Some(b) = (1..7).find(|b| self.klikeri[*b] > 0) else {
            if self.odgovoreno < 9 {
                self.kom = 2;
                self.panel = Panel::Izbor;
                self.dozvoljen_izbor = true;
                if self.daljinski {
                    self.nad = (0..9).find(|i| self.mesta[*i].ishod.is_none());
                }
                return self.cekaj(Korak::BiranjePitanja, 0.5);
            }
            let s = if self.nivo == 1 { self.poeni } else { self.poeni - self.zbir[2] };
            let m = self.mnozilac();
            let a = [6, 15, 25, 36].iter().filter(|g| s >= m * **g).count() as u8;
            self.kom = 0;
            return self.voditelj(0x36 + a, true);
        };
        self.klikeri[b] -= 1;
        let poc_mesto = if self.daljinski && b as u8 != PROVIDAN {
            if self.tabla.p[2][2] == 0 {
                Some((2, 2))
            } else {
                (0..25).find(|i| self.tabla.p[i / 5][i % 5] == 0).map(|i| (i % 5, i / 5))
            }
        } else {
            None
        };
        self.kursor = Some(Kursor { mesto: poc_mesto, boja: b as u8 });
        if b as u8 == PROVIDAN {
            let c = if self.kat.remake { self.tabla.cilj_providnog(&mut self.r) } else { self.tabla.pametan_providan(&mut self.r) };
            self.cilj = c.unwrap_or((0, 0));
            self.voditelj(0x2c, true);
        } else if self.prvi_kliker {
            self.prvi_kliker = false;
            self.voditelj(if self.nivo == 1 { 0x2b } else { 0x79 }, true);
        } else if self.odgovoreno < 2 {
            self.voditelj_v(0x2d, 0);
        } else {
            self.voditelj(0x2d, true);
        }
    }
    fn korak_providnog(&mut self) {
        let Some(mut k) = self.kursor else { return };
        let (x, y) = match k.mesto {
            None => (0, 0),
            Some(m) if m == self.cilj => return self.spusti(),
            Some((x, y)) if x < self.cilj.0 => (x + 1, y),
            Some((x, y)) => (x, y + 1),
        };
        k.mesto = Some((x, y));
        self.kursor = Some(k);
        self.efekat(3);
        self.ukljuci(T::Providan, 0.55);
    }
    /// Da li igrac trenutno sme da pomera kliker.
    pub fn stavlja(&self) -> bool {
        self.panel == Panel::Tabla && self.kursor.is_some_and(|k| k.boja != PROVIDAN)
    }
    fn pomeri_kursor(&mut self, dx: i32, dy: i32) {
        let Some(k) = &mut self.kursor else { return };
        k.mesto = Some(match k.mesto {
            None => (0, 0),
            Some((x, y)) => ((x as i32 + dx).clamp(0, 4) as usize, (y as i32 + dy).clamp(0, 4) as usize),
        });
        self.efekat(3);
    }
    fn spusti(&mut self) {
        let Some(k) = self.kursor else { return };
        let Some((x, y)) = k.mesto else { return self.efekat(8) };
        if self.tabla.p[y][x] != 0 {
            return self.voditelj(0x74, true);
        }
        self.kursor = None;
        self.dobitak = self.tabla.stavi(x, y, k.boja);
        if self.dobitak == 0 {
            self.efekat(4);
            self.cekaj(Korak::SledeciKliker, 1.0);
        } else {
            // 3, 4 ili 5 u nizu; cetvrti nivo ima svoje tri animacije
            let niz = self.najduzi_niz(x, y, k.boja);
            self.voditelj(0x2b + niz + (self.nivo >> 2) * 3, true);
        }
    }
    fn najduzi_niz(&self, x: usize, y: usize, b: u8) -> u8 {
        let ista = |x: i32, y: i32| (0..5).contains(&x) && (0..5).contains(&y) && self.tabla.p[y as usize][x as usize] == b;
        let krak = |dx: i32, dy: i32| (1..5).take_while(|i| ista(x as i32 + dx * i, y as i32 + dy * i)).count();
        [(1, 0), (0, 1), (1, 1), (1, -1)].iter().map(|(a, b)| 1 + krak(*a, *b) + krak(-a, -b)).max().unwrap().clamp(3, 5) as u8
    }

    // ------------------------------------------------------------ slagalica

    fn otkrij_plocicu(&mut self) {
        if self.otkriveno < 16 {
            self.otkriveno += 1;
            self.efekat(6);
            self.ukljuci(T::Plocice, 0.495);
        } else {
            self.voditelj(0x3b, true);
        }
    }
    /// "Jos malo!" se kaze samo jednom.
    fn nadomak(&mut self) -> bool {
        let da = self.skoro && self.slag.pogresnih() < 4;
        self.skoro &= !da;
        da
    }
    fn plocica(&mut self, i: usize) {
        if !self.slag_otkljucana {
            return;
        }
        if !self.slag.pomeri(i) {
            self.efekat(8);
            self.kom = 4;
            return;
        }
        self.efekat(5);
        self.kom = 3;
        if self.slag.slozena() {
            self.slag_otkljucana = false;
            self.zaustavi_sat();
            self.cekaj(Korak::SlozenaSlika, 0.5);
        } else if self.sekunde < 10 && self.nadomak() {
            self.voditelj(0x3e, false);
        }
    }

    // ------------------------------------------------------------ BumBam

    fn odgovori_bumbam(&mut self, da: bool) {
        if self.panel == Panel::BumBam && self.sat_radi {
            self.oceni_bumbam(self.bb[self.bb_n - 1].2 == da);
        }
    }
    fn oceni_bumbam(&mut self, dobro: bool) {
        self.zaustavi_sat();
        self.stani_govor();
        let n = self.bb_n as u8;
        if dobro {
            self.bb_poeni = BB_POENI[self.bb_n - 1];
            self.bb_tacnih = self.bb_n;
            if self.bb_n < 10 {
                self.kom = 5;
            }
            self.voditelj(0x42 + n, true);
        } else {
            self.bb_n = 10;
            self.kom = 6;
            self.voditelj(0x4c + n, true);
        }
    }

    // ------------------------------------------------------------ mis i tastatura

    fn budi_se(&mut self) {
        if self.dosada >= 10 {
            self.voditelj(0x35, false);
        }
        self.dosada = 0;
    }
    /// Razmera i pomeraj dela ekrana; van sirokog rasporeda sve stoji gde je i u originalu.
    fn deo(&self, d: Deo) -> (f32, f32, f32) {
        if self.raspored().slozen() {
            return self.slozen_deo(d);
        }
        if self.op.prikaz != Nacin::Siroko {
            return (1.0, 0.0, 0.0);
        }
        if self.izduzeno {
            // telefon: tabla je uz desnu ivicu, bodovi i sat stoje u redu, a televizor je ispod njih
            return match d {
                Deo::Glavni => (1.1, 186.667 + DUGO_X, -60.0),
                Deo::Bodovi => (1.55, 140.0, -203.5),
                Deo::Voditelj => (2.25, 77.6, -368.0),
                Deo::Sat => (1.0, 429.0, -412.0),
                Deo::Ikone => (IKONA_K, DUGO_X, -21.0),
            };
        }
        match d {
            Deo::Glavni => (1.1, 186.667, -60.0),
            // levi stubac: bodovi, televizor i sat, svima je sredina na x = 212
            Deo::Bodovi => (1.55, 48.1, -203.5),
            Deo::Voditelj => (1.6, 45.5, -234.4),
            Deo::Sat => (1.02, 102.5, -8.5),
            Deo::Ikone => (IKONA_K, 0.0, -21.0),
        }
    }
    pub fn raspored(&self) -> Raspored {
        match (self.op.prikaz, self.izduzeno) {
            _ if self.uspravno > 0.0 => Raspored::Uspravno,
            (Nacin::Siroko, true) => if self.op.krupno { Raspored::KrupnoDugo } else { Raspored::Dugo },
            (Nacin::Siroko, false) => if self.op.krupno { Raspored::Krupno } else { Raspored::Siroko },
            _ => Raspored::Klasik,
        }
    }
    /// Kako platno popunjava ekran: uspravan raspored je uvek sirok, ma sta bilo izabrano.
    pub fn nacin(&self) -> Nacin {
        if self.uspravno > 0.0 { Nacin::Siroko } else { self.op.prikaz }
    }
    /// Koliko puta je tabla uvecana u odnosu na platno: toliko finije treba pripremiti slike.
    pub fn uvecanje(&self) -> f32 {
        match self.raspored() {
            Raspored::Klasik => 1.0,
            Raspored::Siroko | Raspored::Dugo => 1.15,
            _ => 1.3,
        }
    }
    /// Dugmad pored table nemaju svrhu kad se igra daljinskim.
    fn bez_dugmadi(&self) -> bool {
        self.op.tv_rezim && !self.dodir
    }
    /// Sirina levog stupca u krupnom rasporedu.
    fn levi_stubac(&self) -> f32 {
        self.platno().0 - 704.0 - if self.bez_dugmadi() { 24.0 } else { 74.0 }
    }
    /// Uspravno: visina gornjeg reda, i da li dole ima mesta za televizor.
    fn uspravne_mere(&self) -> (f32, bool) {
        let ostaje = self.uspravno - 750.0;
        if ostaje > 200.0 { (184.0, true) } else { (150.0 + ostaje.clamp(0.0, 30.0), false) }
    }
    /// Polje ispod dugmadi u uspravnom rasporedu: televizor, a dok se kuca tastatura.
    fn uspravno_dole(&self) -> ploca::Polje {
        let y = self.uspravne_mere().0 + 18.0 + 560.0;
        (6.0, y, 588.0, self.uspravno - y - 8.0)
    }
    fn slozen_deo(&self, d: Deo) -> (f32, f32, f32) {
        const BODOVI: ploca::Polje = (16.0, 122.0, 184.0, 116.0);
        const SAT: ploca::Polje = (33.0, 418.0, 151.0, 160.0);
        const VOD: ploca::Polje = (8.0, 242.0, 195.0, 172.0);
        // deo `r` originala u sredinu polja, najvise `n` puta uvecan
        let u = |r: ploca::Polje, (x, y, w, h): ploca::Polje, n: f32| {
            let k = (w / r.2).min(h / r.3).min(n);
            (k, x + (w - r.2 * k) / 2.0 - r.0 * k, y + (h - r.3 * k) / 2.0 - r.1 * k)
        };
        let kuca = self.trazi_tekst();
        if self.raspored() == Raspored::Uspravno {
            let (g, tv) = self.uspravne_mere();
            return match d {
                Deo::Glavni => (1.09, 300.0 - 481.0 * 1.09, g + 14.0 - 126.0 * 1.09),
                Deo::Bodovi if tv => u(BODOVI, (170.0, 6.0, 236.0, g), 1.5),
                Deo::Sat if tv => u(SAT, (414.0, 6.0, 178.0, g), 1.5),
                Deo::Bodovi => u(BODOVI, (8.0, 6.0, 210.0, g), 1.5),
                Deo::Sat => u(SAT, (224.0, 6.0, 170.0, g), 1.5),
                // dok se kuca, tastatura stoji preko televizora
                Deo::Voditelj if tv => u(VOD, self.uspravno_dole(), 2.6),
                Deo::Voditelj => u(VOD, (400.0, 6.0, 192.0, g), 1.5),
                Deo::Ikone => (1.0, 0.0, 0.0),
            };
        }
        let l = self.levi_stubac();
        let glavni = (1.285, l + 6.0 - 212.0 * 1.285, 5.0 - 126.0 * 1.285);
        if self.raspored() == Raspored::KrupnoDugo {
            return match d {
                Deo::Glavni => glavni,
                Deo::Bodovi => u(BODOVI, (10.0, 6.0, l * 0.56, 180.0), 1.6),
                Deo::Sat => u(SAT, (l * 0.58, 6.0, l * 0.4, 180.0), 1.6),
                Deo::Voditelj => u(VOD, (10.0, 196.0, l - 130.0, 396.0), 2.4),
                Deo::Ikone => (1.0, 0.0, 0.0),
            };
        }
        match d {
            Deo::Glavni => glavni,
            Deo::Bodovi if kuca => u(BODOVI, (6.0, 6.0, l * 0.52, 136.0), 1.6),
            Deo::Sat if kuca => u(SAT, (l * 0.55, 6.0, l * 0.43, 136.0), 1.6),
            Deo::Bodovi => u(BODOVI, (6.0, 6.0, l - 12.0, 158.0), 1.6),
            Deo::Sat => u(SAT, (6.0, 168.0, l * 0.58, 166.0), 1.2),
            Deo::Voditelj => u(VOD, (6.0, 338.0, l - 10.0, 256.0), 1.6),
            Deo::Ikone => (1.0, 0.0, 0.0),
        }
    }
    /// Naslov, polje za semafore i polje za sat igre u drustvu.
    fn mesta_drustva(&self) -> (ploca::Polje, ploca::Polje, ploca::Polje) {
        let (l, kuca) = (self.levi_stubac(), self.trazi_tekst());
        match self.raspored() {
            Raspored::Uspravno => {
                let g = self.uspravne_mere().0;
                ((8.0, 6.0, 400.0, 38.0), (8.0, 48.0, 400.0, g - 40.0), (414.0, 6.0, 180.0, g))
            }
            Raspored::KrupnoDugo if kuca => ((10.0, 6.0, l - 200.0, 38.0), (10.0, 48.0, l - 200.0, 140.0), (l - 182.0, 6.0, 176.0, 182.0)),
            Raspored::KrupnoDugo => ((10.0, 6.0, l - 200.0, 60.0), (10.0, 200.0, l - 16.0, 390.0), (l - 182.0, 6.0, 176.0, 182.0)),
            _ if kuca => ((0.0, 0.0, 0.0, 0.0), (6.0, 6.0, l - 146.0, 140.0), (l - 136.0, 6.0, 132.0, 140.0)),
            _ => ((8.0, 8.0, l - 14.0, 46.0), (8.0, 62.0, l - 14.0, 340.0), (8.0, 410.0, l - 14.0, 184.0)),
        }
    }
    /// Dokle na uspravnom platnu stize traka za unos: iznad sistemske tastature mora da se vidi bar dotle.
    pub fn dno_table(&self) -> Option<f32> {
        (self.uspravno > 0.0).then(|| self.uspravne_mere().0 + 14.0 + 464.0 * 1.09)
    }
    /// Slicica nivoa koji se igra, u slozenom rasporedu.
    fn mesto_nivoa(&self) -> ploca::Polje {
        let l = self.levi_stubac();
        match self.raspored() {
            Raspored::Uspravno if self.uspravne_mere().1 => (24.0, 40.0, 135.0, 120.0),
            Raspored::Uspravno => (0.0, 0.0, 0.0, 0.0),
            Raspored::KrupnoDugo => (l - 118.0, 330.0, 112.0, 99.6),
            _ => (l * 0.6, 204.0, l * 0.38, l * 0.338),
        }
    }
    fn dugo(&self) -> bool {
        self.izduzeno && self.op.prikaz == Nacin::Siroko
    }
    /// Velicina zamisljenog platna: na izduzenom ekranu je siroki raspored jos siri.
    pub fn platno(&self) -> (f32, f32) {
        if self.uspravno > 0.0 { (600.0, self.uspravno) } else if self.dugo() { (4000.0 / 3.0, 600.0) } else { self.op.prikaz.platno() }
    }
    /// Odnos strana ekrana: od 2:1 pa nadalje siroki prikaz dobija raspored za telefon.
    pub fn ekran(&mut self, w: i32, h: i32) {
        self.izduzeno = w as f32 >= h as f32 * 2.0;
        let odnos = h as f32 / w.max(1) as f32;
        // sistemska tastatura sme da smanji prozor, ali telefon time nije legao na stranu
        let odnos = if self.uspravno > 0.0 && self.ekran_w == w && self.trazi_sistemski_unos() { odnos.max(1.11) } else { odnos };
        self.ekran_w = w;
        let moze = self.op.prikaz == Nacin::Siroko || self.dodir;
        self.uspravno = if moze && odnos > 1.1 { (odnos * 600.0).clamp(760.0, 1400.0).round() } else { 0.0 };
        let (pw, ph) = self.platno();
        self.mini.postavi_krupno(self.raspored().slozen());
        self.drustvo.krupno = self.raspored().slozen();
        self.prazno = if self.nacin() == Nacin::Razvuceno { 0.0 } else { ((w as f32 * ph / h.max(1) as f32 - pw) / 2.0).max(0.0) };
    }

    // ------------------------------------------------------------ tastatura na ekranu

    /// Da li igra trenutno ceka unos teksta (bilo preko ugradjene ili sistemske tastature).
    pub fn ceka_unos_teksta(&self) -> bool {
        if self.izlazi || self.uvod > 0 || self.podesava || self.tv_meni.is_some() {
            false
        } else if self.drustvo_otvoreno {
            self.drustvo.trazi_tekst()
        } else if self.mini_otvoren {
            self.mini.trazi_tekst()
        } else {
            !self.pauza && (self.pita_za_ime() || self.lista.is_none() && self.prozor.is_none() && self.unos_ukljucen && self.ponudjeni().is_none())
        }
    }
    /// Odgovori medju kojima se bira, dok je takvo pitanje na tabli.
    pub fn ponudjeni(&self) -> Option<[&'static str; 4]> {
        if self.panel == Panel::Pitanje { ponuda::za(self.pitanje()) } else { None }
    }
    fn odgovor_na(&self, x: f32, y: f32) -> Option<usize> {
        if !self.unos_ukljucen || self.zamrznuto() || self.prozor.is_some() || self.lista.is_some() || self.ponudjeni().is_none() {
            return None;
        }
        let (a, b) = self.u_delu(Deo::Glavni, x, y);
        ponuda::na(a - PX, b - PY)
    }
    /// Igra ceka unos preko nase ugradjene ekran-tastature (dodir ili TV daljinski bez sistemske tastature).
    pub fn trazi_tekst(&self) -> bool {
        (self.dodir || self.daljinski) && !self.op.sistemska_tastatura && self.ceka_unos_teksta()
    }
    /// Igra u TV rezimu koristi ugradjenu Android TV sistemsku tastaturu.
    pub fn trazi_sistemski_unos(&self) -> bool {
        (self.dodir || self.daljinski) && self.op.sistemska_tastatura && self.ceka_unos_teksta()
    }
    /// Da li je aktivno tekstualno polje trenutno prazno (pa OK ponovo otvara sakrivenu Android TV tastaturu).
    pub fn unos_prazan(&self) -> bool {
        if let Some(ime) = self.ime_sad() {
            ime.trim().is_empty()
        } else if !self.drustvo_otvoreno && !self.mini_otvoren && self.unos_ukljucen {
            self.unos.trim().is_empty()
        } else {
            false
        }
    }
    /// Priblizno mesto aktivnog polja za unos teksta na platnu (za SDL_SetTextInputArea).
    pub fn mesto_unosa(&self) -> Option<ploca::Polje> {
        if !self.ceka_unos_teksta() {
            return None;
        }
        let (x, y, w, h) = if self.drustvo_otvoreno {
            (PX + 98.0, PY + 400.0, 280.0, 40.0)
        } else if self.mini_otvoren || self.pita_za_ime() {
            (PX + 110.0, PY + 140.0, 300.0, 90.0)
        } else {
            (280.0, 540.0, 440.0, 44.0)
        };
        let (k, a, b) = self.deo(Deo::Glavni);
        let (x, y) = self.u_traku((x * k + a, y * k + b));
        Some((x, y, w * k, h * k))
    }
    /// Dirke zauzimaju mesto televizora: levo od table, da se pitanje sve vreme vidi.
    fn mesto_tastature(&self) -> ploca::Polje {
        match self.raspored() {
            Raspored::Uspravno => {
                // na kratkom ekranu dirke pokriju i dugmad
                let p = self.uspravno_dole();
                let h = p.3.max(238.0);
                return (p.0, self.uspravno - 8.0 - h.min(400.0), p.2, h.min(400.0));
            }
            Raspored::KrupnoDugo => return (12.0, 200.0, self.levi_stubac() - 18.0, 386.0),
            Raspored::Krupno => return (9.0, 156.0, self.levi_stubac() - 14.0, 432.0),
            _ => {}
        }
        match self.op.prikaz {
            Nacin::Siroko if self.izduzeno => (44.0, 172.0, 566.0, 404.0),
            Nacin::Siroko => (8.0 - self.prazno.min(60.0), 160.0, 398.0 + self.prazno.min(60.0), 250.0),
            _ => {
                let l = self.prazno.min(270.0);
                (12.0 - l, 236.0, 178.0 + l, 226.0)
            }
        }
    }
    fn dirke(&self) -> Vec<(ploca::Polje, Taster, &'static str)> {
        self.dirke_redovi().into_iter().flatten().collect()
    }
    /// Sredina dirke, za robota iz testova.
    #[doc(hidden)]
    pub fn mesto_dirke(&self, t: Taster) -> Option<(f32, f32)> {
        self.dirke().into_iter().find(|d| d.1 == t).map(|((x, y, w, h), ..)| (x + w / 2.0, y + h / 2.0))
    }
    /// Ime koje se upravo kuca.
    fn ime_sad(&self) -> Option<&String> {
        if self.drustvo_otvoreno {
            self.drustvo.ime_sad()
        } else if self.mini_otvoren {
            self.mini.ime_sad()
        } else {
            self.upis.as_ref().filter(|_| self.pita_za_ime()).map(|u| &u.0)
        }
    }
    fn crtaj_tastaturu(&self, o: &mut Vec<Crtez>) {
        let (x, y, w, h) = self.mesto_tastature();
        ploca::prozorcic(o, (x - 3.0, y - 3.0, w + 6.0, h + 6.0));
        let redovi = self.dirke_redovi();
        let kursor = self.daljinski.then(|| self.tast_kursor.0.min(redovi.len() - 1)).map(|r| (r, self.tast_kursor.1.min(redovi[r].len() - 1)));
        for (r, red) in redovi.iter().enumerate() {
            for (k, ((a, b, c, d), t, s)) in red.iter().enumerate() {
                let p = (a + 2.0, b + 2.5, c - 4.0, d - 5.0);
                let fokus = kursor == Some((r, k));
                let boja = if self.dirka == Some(*t) || fokus { "R" } else if s.chars().count() > 1 { "Z" } else { "B" };
                ploca::kucica(o, p, boja);
                if fokus {
                    ploca::Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" }.okvir(o, [255, 210, 0], (*a, *b, *c, *d), 2.5);
                }
                let v = if s.chars().count() > 1 { (c * 0.3).min(24.0) } else { (d * 0.5).min(c * 0.72).min(38.0) };
                ploca::sredina(o, s, p, v, ploca::TAMNO);
            }
        }
    }
    /// Tacka na ekranu -> koordinate originala za taj deo.
    fn u_delu(&self, d: Deo, x: f32, y: f32) -> (f32, f32) {
        let (k, a, b) = self.deo(d);
        ((x - a) / k, (y - b) / k)
    }
    /// Gornji levi ugao slicice dugmeta (34x34), u koordinatama svog dela.
    fn mesto_dugmeta(&self, d: Dugme) -> (f32, f32) {
        let i = RED_DUGMADI.iter().position(|x| *x == d);
        match (self.raspored(), i) {
            (Raspored::Uspravno, Some(i)) => (224.0 + 80.0 * i as f32, 594.0),
            (r, Some(i)) if r.slozen() => (771.0, 140.0 + 65.0 * i as f32),
            _ => Self::mesto(d, self.op.prikaz == Nacin::Siroko),
        }
    }
    /// Gde se u trenutnom prikazu nalazi tacka originalnog rasporeda (koristi je i robot iz testova).
    pub fn na_ekranu(&self, x: f32, y: f32) -> (f32, f32) {
        if self.raspored() == Raspored::Klasik {
            return (x, y);
        }
        let d = [Dugme::Ponovo, Dugme::Kraj, Dugme::Abaut, Dugme::Nagrada, Dugme::Mini, Dugme::Drustvo, Dugme::Podesi].into_iter().find(|d| {
            let (a, b) = Self::mesto(*d, false);
            (a..a + 34.0).contains(&x) && (b..b + 34.0).contains(&y)
        });
        let (x, y) = d.map_or((x, y), |d| {
            let (a, b) = (Self::mesto(d, false), self.mesto_dugmeta(d));
            (x - a.0 + b.0, y - a.1 + b.1)
        });
        let (k, a, b) = self.deo(if x < 205.0 { Deo::Voditelj } else { Deo::Glavni });
        (x * k + a, y * k + b)
    }
    fn mesto(d: Dugme, s: bool) -> (f32, f32) {
        match d {
            Dugme::Potvrdi => (238., 543.),
            Dugme::Vodic => (162., 396.),
            Dugme::Mejl => (PX + 275., PY + 303.),
            Dugme::Najbolji => (PX + NAJBOLJI.0, PY + NAJBOLJI.1),
            Dugme::Preskoci => (491., 543.),
            Dugme::Kraj => if s { (755., 128.) } else { (758., 10.) },
            Dugme::Ponovo => if s { (755., 202.) } else { (753., 143.) },
            Dugme::Drustvo => if s { (755., 74.) } else { (756., 78.) },
            Dugme::Mini => if s { (755., 276.) } else { (755., 224.) },
            Dugme::Nagrada => if s { (755., 350.) } else { (755., 307.) },
            Dugme::Podesi => if s { (755., 424.) } else { (755., 397.) },
            Dugme::Abaut => if s { (755., 498.) } else { (738., 506.) },
        }
    }
    fn dugme_na(&self, x: f32, y: f32) -> Option<Dugme> {
        let u = |(x, y): (f32, f32), a: f32, b: f32, w: f32, h: f32| x >= a && x < a + w && y >= b && y < b + h;
        let g = self.u_delu(Deo::Glavni, x, y);
        if !self.drustvo_otvoreno && self.prozor == Some(Prozor::Rezultati) && u(g, PX + 275.0, PY + 312.0, 200.0, 41.0) {
            return Some(Dugme::Mejl);
        }
        if !self.kat.remake && self.prozor == Some(Prozor::Rezultati) && self.lista.is_none() && ploca::u(NAJBOLJI, g.0 - PX, g.1 - PY) {
            return Some(Dugme::Najbolji);
        }
        if self.moze_da_preskoci() && u(g, 491., 543., 200., 40.) {
            return Some(Dugme::Preskoci);
        }
        let v = self.u_delu(Deo::Voditelj, x, y);
        let siroko = self.op.prikaz == Nacin::Siroko;
        let (slozen, uspravno) = (self.raspored().slozen(), self.uspravno > 0.0);
        [Dugme::Ponovo, Dugme::Kraj, Dugme::Abaut, Dugme::Nagrada, Dugme::Mini, Dugme::Drustvo, Dugme::Podesi, Dugme::Vodic, Dugme::Potvrdi]
            .into_iter()
            .find(|d| {
                let (a, b) = self.mesto_dugmeta(*d);
                match d {
                    Dugme::Vodic => u(v, a - 1., b - 1., 16., 16.),
                    Dugme::Potvrdi => u(g, a - 2., b - 3., 38., 40.),
                    _ if uspravno => u(g, a - 23., b - 6., 80., 50.),
                    _ if slozen => u(g, a - 8., b - 15., 200., 65.),
                    // prstom se tesko pogadja mala ikona, pa polje ide do ivice ekrana i do suseda
                    _ if self.dodir && siroko => u(g, a - 6., b - 19., 200., 73.),
                    _ if self.dodir => u(g, a - 6., b - 14., 200., 62.),
                    _ => u(g, a - 1., b - 2., 37., 38.),
                }
            })
            .filter(|d| !(slozen && self.bez_dugmadi() && RED_DUGMADI.contains(d)))
            .filter(|d| match d {
                // na ekranu za vise igraca su samo izlaz, nova partija i podesavanja
                Dugme::Mini | Dugme::Drustvo if self.kat.remake => false,
                Dugme::Ponovo if self.drustvo_otvoreno => self.drustvo.p.is_some(),
                Dugme::Kraj | Dugme::Podesi => true,
                _ if self.drustvo_otvoreno => false,
                Dugme::Ponovo => self.nivo > 0,
                Dugme::Potvrdi => self.unos_ukljucen && !self.unos.trim().is_empty(),
                _ => true,
            })
    }
    /// Glavna igra stoji dok je preko nje otvorena mini igra ili podesavanje.
    fn zamrznuto(&self) -> bool {
        self.mini_otvoren || self.podesava || self.drustvo_otvoreno || self.pauza || self.tv_meni.is_some()
    }
    pub fn podesavanja(&mut self, da: bool) {
        if self.izlazi || self.uvod > 0 || da == self.podesava {
            return;
        }
        self.mini_prozor(false);
        self.podesava = da;
        self.podesi = Default::default();
        if da && self.daljinski {
            self.podesi.red = None;
        }
        self.tv_meni = None;
        self.prozor = None;
        self.iskljuci(T::Najava);
        // u igri vise igraca podesavanje ne prekida citanje pitanja
        if !self.drustvo_otvoreno {
            self.stani_najavu();
        }
        self.javi(Dogadjaj::Pauza(self.zamrznuto()));
    }
    /// Igra za jednog do pet igraca zauzima ceo ekran, a kviz za to vreme stoji.
    pub fn drustvo_prozor(&mut self, da: bool) {
        if da && self.kat.remake || self.izlazi || self.uvod > 0 || da == self.drustvo_otvoreno {
            return;
        }
        self.podesavanja(false);
        self.mini_prozor(false);
        self.pauza = false;
        self.prozor = None;
        self.lista = None;
        self.iskljuci(T::Najava);
        self.stani_najavu();
        self.drustvo_otvoreno = da;
        self.dugme = None;
        if da {
            self.drustvo.dan = self.mini.dan;
            (self.drustvo.mini, self.drustvo.ima_lice) = (self.kat.mini.clone(), !self.kat.anim.is_empty());
            self.drustvo.otvori(&self.mini.liste);
        }
        self.javi(Dogadjaj::Pauza(da));
    }
    fn iz_drustva(&mut self) {
        let mut j = std::mem::take(&mut self.drustvo.javlja);
        j.retain(|d| !matches!(d, Dogadjaj::Najava(i) if !self.ima_uzvik(i)));
        if j.iter().any(|d| matches!(d, Dogadjaj::Lice(_))) {
            self.snimak_od = self.t;
        }
        self.dogadjaji.append(&mut j);
        if std::mem::take(&mut self.drustvo.zatvori) {
            self.drustvo_prozor(false);
        }
    }
    fn ishod_podesavanja(&mut self, p: Promena) {
        match p {
            Promena::Nista => return,
            Promena::Kartica => return self.efekat(11),
            Promena::Zatvori => return self.podesavanja(false),
            // klizac glasa pusta kratak uzvik da se cuje nova jacina
            Promena::Red(crate::opcije::AI_GLAS) => {
                self.primeni_glas();
                self.efekat(11);
            }
            // nov izgled slike najavljuje i glas
            Promena::Red(0) if self.kat.zvuk.contains_key("E_1") => self.najava(["E_1", "E_2", "E_3"][self.op.prikaz as usize]),
            Promena::Sve => {
                self.primeni_glas();
                self.efekat(11);
            }
            Promena::Red(4) => self.uzvik("DA", 1),
            Promena::Red(_) => self.efekat(11),
        }
        self.javi(Dogadjaj::Podesavanja);
    }
    /// Precica na tastaturi za jedan red podesavanja.
    pub fn prebaci(&mut self, red: usize) {
        let p = self.op.pomeri(red, 1);
        self.ishod_podesavanja(p);
    }
    /// Ceka li igrac da se neka prica ili animacija zavrsi, a da ga u tome nista ne sprecava osim vremena.
    pub fn moze_da_preskoci(&self) -> bool {
        let na_potezu = self.unos_ukljucen || self.sat_radi || self.stavlja() || self.slag_otkljucana || self.panel == Panel::Izbor && self.dozvoljen_izbor;
        self.op.preskoci
            && !self.izlazi
            && self.uvod == 0
            && !self.zamrznuto()
            && self.prozor.is_none()
            && !na_potezu
            && !matches!(self.anim, Some(0xe))
            && (self.anim.is_some() || [T::Sacekaj, T::Foto, T::Cekaj, T::Govor, T::Plocice, T::Providan].iter().any(|t| self.radi(*t)))
    }
    /// Odmah okida sve na sta se ceka, dok ne dodje red na igraca, na zbrajanje poena ili na novu pricu.
    pub fn preskoci(&mut self) {
        if !self.moze_da_preskoci() {
            return;
        }
        // kod pitanja se ide pravo do odgovora; inace se preskace samo jedna prica, da nista ne promakne
        let do_odgovora = self.panel == Panel::Pitanje && !self.resenje || self.korak == Korak::PanelPitanja && self.radi(T::Sacekaj);
        let mut prica = 0;
        for _ in 0..200 {
            if !self.moze_da_preskoci() {
                break;
            }
            if self.anim.is_some() {
                if prica > 0 && !do_odgovora {
                    break;
                }
                prica += 1;
                self.iskljuci(T::Snimak);
                self.javi(Dogadjaj::StaniSnimak);
                self.kraj_snimka();
            } else if self.radi(T::Foto) {
                self.iskljuci(T::Foto);
                self.odmotaj_fotografiju();
            } else if self.radi(T::Cekaj) {
                self.iskljuci(T::Cekaj);
                self.procitaj_pitanje();
            } else if self.radi(T::Govor) {
                self.stani_govor();
                self.kraj_govora();
            } else if self.radi(T::Plocice) {
                self.iskljuci(T::Plocice);
                self.otkrij_plocicu();
            } else if self.radi(T::Providan) {
                self.iskljuci(T::Providan);
                self.korak_providnog();
            } else if self.radi(T::Sacekaj) {
                self.iskljuci(T::Sacekaj);
                self.uradi(self.korak);
            }
        }
        // od preskocenih zvukova ostaje samo jedan, da ne zatresti sve odjednom
        let mut cuo = false;
        self.dogadjaji.retain(|d| !matches!(d, Dogadjaj::Efekat(_)) || !std::mem::replace(&mut cuo, true));
    }
    /// Otvara ili zatvara izbor mini igara; glavna igra za to vreme stoji.
    pub fn mini_prozor(&mut self, da: bool) {
        if self.izlazi || self.uvod > 0 || da == self.mini_otvoren || da && self.kat.remake {
            return;
        }
        self.podesavanja(false);
        self.drustvo_prozor(false);
        self.mini_otvoren = da;
        self.mini.u_meni();
        self.citana = None;
        self.prozor = None;
        self.iskljuci(T::Najava);
        self.javi(Dogadjaj::Pauza(self.zamrznuto()));
        // pravila mini igara stoje na tabli, pa ih niko ne cita
        self.stani_najavu();
    }
    /// AI glas se ukljucuje i iskljucuje bez ponovnog pokretanja; sto nema snimka, ide bez glasa.
    pub fn primeni_glas(&mut self) {
        for (ime, traje) in &self.kat.ai_glas {
            if self.op.ai_glas { _ = self.kat.zvuk.insert(ime.clone(), *traje) } else { _ = self.kat.zvuk.remove(ime) }
        }
    }
    /// Uputstvo koje se cuje samo kao glas u pozadini, bez snimka voditelja.
    fn najava(&mut self, ime: &str) {
        if !self.ima_uzvik(ime) {
            return;
        }
        self.najava_traje = true;
        self.javi(Dogadjaj::Najava(ime.into()));
    }
    /// Uzvici iz drugog kviza postoje samo u licnom paketu.
    fn ima_uzvik(&self, ime: &str) -> bool {
        !ime.starts_with("KF_") || self.kat.zvuk.contains_key(ime)
    }
    fn stani_najavu(&mut self) {
        if std::mem::take(&mut self.najava_traje) {
            self.javi(Dogadjaj::StaniNajavu);
        }
    }
    /// Pravi voditeljevi uzvici iz igre "Imas li kefalo".
    fn uzvik(&mut self, vrsta: &str, koliko: usize) {
        let k = self.r.br(koliko) + 1;
        self.najava(&format!("KF_{vrsta}_{k}"));
    }
    /// Zvuk je onaj iz igre "Imas li kefalo"; gde ga tamo nema, ostaje tisina.
    fn ishod_mini(&mut self, i: Ishod) {
        // pravila igre se i cuju, ako za nju ima snimka
        if self.mini.igra != self.citana {
            self.citana = self.mini.igra;
            self.stani_najavu();
            if let Some(ime) = self.citana.and_then(|n| crate::mini::OZNAKA.get(n)).map(|o| format!("M_{o:02}")).filter(|i| self.kat.zvuk.contains_key(i)) {
                self.najava(&ime);
            }
        }
        match i {
            Ishod::Zatvori => return self.mini_prozor(false),
            Ishod::Sacuvaj => self.javi(Dogadjaj::Liste),
            Ishod::Nista => return,
            _ => {}
        }
        if self.mini.zvuk > 0 {
            self.efekat(self.mini.zvuk);
        }
        if i == Ishod::Reseno {
            self.efekat(14);
            self.konfete();
            self.vibriraj(0.6, 250);
            let k = self.mini.uzvik();
            self.uzvik(&format!("R{k}"), 3);
        }
    }
    fn izbor_na(&self, x: f32, y: f32) -> Option<usize> {
        if self.panel != Panel::Izbor || !self.dozvoljen_izbor || self.prozor.is_some() {
            return None;
        }
        let (x, y) = self.u_delu(Deo::Glavni, x, y);
        (0..9).find(|i| {
            let (a, b) = (PX + IZBOR_X[i % 3], PY + IZBOR_Y[i / 3]);
            x >= a && x < a + 110.0 && y >= b && y < b + 70.0 && self.mesta[*i].ishod.is_none()
        })
    }
    fn celija_na(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let (x, y) = self.u_delu(Deo::Glavni, x, y);
        let naj = |v: &[f32; 5], p: f32, d: f32| (0..5).find(|i| (v[*i] + 16.0 - p).abs() <= d);
        Some((naj(&TABLA_X, x - PX, 32.0)?, naj(&TABLA_Y, y - PY, 27.0)?))
    }
    fn plocica_na(&self, x: f32, y: f32) -> Option<usize> {
        let (x, y) = self.u_delu(Deo::Glavni, x, y);
        let (a, b) = ((x - PX - 228.0) / 55.0, (y - PY - 81.0) / 55.0);
        ((0.0..4.0).contains(&a) && (0.0..4.0).contains(&b)).then_some(b as usize * 4 + a as usize)
    }
    fn da_ne_na(&self, x: f32, y: f32) -> Option<bool> {
        let (x, y) = self.u_delu(Deo::Glavni, x, y);
        let (dx, dy) = (x - PX - 443.0, y - PY - 130.0);
        (dx * dx + dy * dy < 52.0 * 52.0).then_some(dy < 0.0)
    }
    fn pita_za_ime(&self) -> bool {
        self.upis.as_ref().is_some_and(|u| self.t >= u.2)
    }
    fn upisi_ime(&mut self) {
        let Some((ime, rezultat, _)) = self.upis.take() else { return };
        let ime = sredi_ime(&ime);
        if !ime.is_empty() {
            self.mini.liste.poslednje = ime.clone();
        }
        let u = Upis { ime, rezultat, dan: self.mini.dan };
        self.lista = Some(self.mini.liste.upisi(KVIZ, u, false));
        self.javi(Dogadjaj::Liste);
    }
    /// Klik u prozorcicu za ime ili u listi; false ako nijedan nije otvoren.
    fn klik_liste(&mut self, (x, y): (f32, f32)) -> bool {
        let (da, ne) = (ploca::u(DESNO, x - PX, y - PY), ploca::u(LEVO, x - PX, y - PY));
        if self.pita_za_ime() {
            if da {
                self.upisi_ime();
            } else if ne {
                self.upis = None;
            }
            return true;
        }
        if da {
            return self.lista.take().is_some();
        }
        self.lista.is_some()
    }
    /// Da li na tom mestu ima nesto za klik (za oblik strelice misa).
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        if self.izlazi || self.uvod > 0 {
            return false;
        }
        if self.zamrznuto() && self.dugme_na(x, y).is_none() {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            if self.drustvo_otvoreno && !self.podesava {
                return self.drustvo.klikabilno(a - PX, b - PY);
            }
            if self.pauza && !self.podesava && !self.mini_otvoren {
                return true;
            }
            return if self.podesava { self.podesi.klikabilno(&self.op, a - PX, b - PY) } else { self.mini.klikabilno(a - PX, b - PY) };
        }
        if self.dugme_na(x, y).is_none() && (self.pita_za_ime() || self.lista.is_some()) {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            return ploca::u(DESNO, a - PX, b - PY) || self.pita_za_ime() && ploca::u(LEVO, a - PX, b - PY);
        }
        if self.odgovor_na(x, y).is_some() || self.na_satu(x, y) || self.na_pitanju(x, y) && self.kat.zvuk.contains_key(&format!("N{}_P{}", self.nivo, self.oznaka())) {
            return true;
        }
        if self.prozor.is_some() || self.dugme_na(x, y).is_some() || self.izbor_na(x, y).is_some() {
            return true;
        }
        match self.panel {
            Panel::Tabla => self.stavlja() && self.celija_na(x, y).is_some_and(|(a, b)| self.tabla.p[b][a] == 0),
            Panel::Slagalica => self.slag_otkljucana && self.plocica_na(x, y).is_some(),
            Panel::BumBam => self.sat_radi && self.da_ne_na(x, y).is_some(),
            _ => false,
        }
    }
    pub fn mis(&mut self, x: f32, y: f32) {
        if self.izlazi || self.uvod > 0 {
            return;
        }
        let d = self.dugme_na(x, y);
        if d != self.dugme {
            self.budi_se();
            self.dugme = d;
            self.iskljuci(T::Najava);
            if d.is_some() {
                self.efekat(0);
                self.ukljuci(T::Najava, 0.77);
            }
        }
        if self.podesava {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            let p = self.podesi.mis(&mut self.op, a - PX, b - PY);
            return self.ishod_podesavanja(p);
        }
        if self.drustvo_otvoreno {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            return self.drustvo.mis(a - PX, b - PY);
        }
        if self.mini_otvoren {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            self.mini.mis(a - PX, b - PY);
            return;
        }
        if self.pauza {
            return;
        }
        let sat = self.na_satu(x, y);
        if std::mem::replace(&mut self.nad_satom, sat) != sat && sat {
            self.efekat(0);
        }
        // strelice pomeraju izbor, pa ga mis menja tek kad se i sam pomeri
        if std::mem::replace(&mut self.mis_bio, (x, y)) == (x, y) {
            return;
        }
        let n = self.izbor_na(x, y);
        if n != self.nad {
            self.nad = n;
            if n.is_some() {
                self.efekat(0);
            }
        }
    }
    fn najavi_dugme(&mut self) {
        let Some(d) = self.dugme else { return };
        let faza = match self.nivo {
            0 => 0,
            1 => 1,
            2..=4 => 2,
            5 => 3,
            _ => 4,
        };
        let a = match d {
            Dugme::Ponovo => [0x6a, 0x6d, 0x6e, 0x6c, 0x6b][faza],
            Dugme::Kraj => [0x65, 0x68, 0x69, 0x67, 0x66][faza],
            Dugme::Nagrada => 0x71,
            Dugme::Abaut => 0x6f,
            Dugme::Vodic => 0x72,
            // nova dugmad objasnjava samo natpis dole desno
            Dugme::Mini | Dugme::Drustvo | Dugme::Podesi | Dugme::Preskoci | Dugme::Potvrdi | Dugme::Mejl | Dugme::Najbolji => return,
        };
        // dok se pitanje cita voditelj cuti
        if !self.radi(T::Govor) && !self.zamrznuto() {
            self.voditelj(a, false);
        }
    }
    pub fn pritisak(&mut self, x: f32, y: f32) {
        if self.izlazi {
            return;
        }
        if self.trazi_tekst() && ploca::u(self.mesto_tastature(), x, y) {
            let d = self.dirke().into_iter().find(|d| ploca::u(d.0, x, y));
            self.dirka = d.map(|d| d.1);
            if let Some(t) = self.dirka {
                self.efekat(0);
                // u imenu je samo prvo slovo veliko
                let malo = self.ime_sad().is_some_and(|i| i.chars().last().is_some_and(|c| c != ' '));
                self.taster(match t {
                    Taster::Slovo(c) if malo => Taster::Slovo(c.to_lowercase().next().unwrap()),
                    t => t,
                });
            }
            return;
        }
        if self.uvod > 0 {
            return self.preskoci_uvod();
        }
        self.budi_se();
        self.mis(x, y);
        self.iskljuci(T::Najava);
        self.pritisnuto = self.dugme;
        match self.dugme {
            Some(Dugme::Kraj) => return self.efekat(9),
            Some(Dugme::Abaut) if self.voditelj_dokon() && !self.zamrznuto() => return self.voditelj(0x70, true),
            Some(_) => return,
            None => {}
        }
        if self.podesava {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            let p = self.podesi.klik(&mut self.op, a - PX, b - PY);
            return self.ishod_podesavanja(p);
        }
        if self.drustvo_otvoreno {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            let seme = self.r.br(1 << 31) as u64;
            self.drustvo.klik(a - PX, b - PY, &mut self.mini.liste, &self.kat, &self.pitanja, seme);
            return self.iz_drustva();
        }
        if self.mini_otvoren {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            let i = self.mini.klik(a - PX, b - PY);
            return self.ishod_mini(i);
        }
        if self.pauza {
            return self.pauziraj(false);
        }
        if self.klik_liste(self.u_delu(Deo::Glavni, x, y)) {
            return;
        }
        if self.na_satu(x, y) {
            return self.pauziraj(true);
        }
        if let Some(i) = self.odgovor_na(x, y) {
            self.unos = ponuda::slovo(i);
            return self.potvrdi();
        }
        if self.na_pitanju(x, y) {
            return self.ponovi_pitanje();
        }
        if self.prozor.take().is_some() {
            return;
        }
        if let Some(i) = self.izbor_na(x, y) {
            return self.izaberi(i);
        }
        match self.panel {
            Panel::Tabla if self.stavlja() => {
                if let (Some(c), Some(k)) = (self.celija_na(x, y), &mut self.kursor) {
                    k.mesto = Some(c);
                    self.spusti();
                }
            }
            Panel::Slagalica => {
                if let Some(i) = self.plocica_na(x, y) {
                    self.plocica(i);
                }
            }
            Panel::BumBam => {
                if let Some(da) = self.da_ne_na(x, y) {
                    self.odgovori_bumbam(da);
                }
            }
            _ => {}
        }
    }
    /// Voditelj ne prica nista vazno (cuti ili samo opisuje dugmad).
    fn voditelj_dokon(&self) -> bool {
        self.anim.is_none_or(|a| (0x65..0x74).contains(&a)) && !self.radi(T::Govor)
    }
    pub fn otpust(&mut self, x: f32, y: f32) {
        let p = self.podesi.pusti();
        self.ishod_podesavanja(p);
        self.dirka = None;
        if self.izlazi || self.uvod > 0 {
            return;
        }
        let Some(p) = self.pritisnuto.take() else { return };
        if self.dugme_na(x, y) != Some(p) {
            return;
        }
        if self.drustvo_otvoreno {
            match p {
                Dugme::Podesi => self.podesavanja(!self.podesava),
                Dugme::Kraj | Dugme::Ponovo => {
                    self.podesavanja(false);
                    self.drustvo.prekini(if p == Dugme::Kraj { Prekid::Izlaz } else { Prekid::Nova });
                    self.iz_drustva();
                }
                _ => {}
            }
            return;
        }
        if (self.podesava || self.mini_otvoren) && p != Dugme::Vodic {
            let isto = if self.podesava { Dugme::Podesi } else { Dugme::Mini };
            self.mini_prozor(false);
            self.podesavanja(false);
            if p == isto {
                return;
            }
        }
        match p {
            Dugme::Mini => self.mini_prozor(true),
            Dugme::Drustvo => self.drustvo_prozor(true),
            Dugme::Podesi => self.podesavanja(true),
            Dugme::Preskoci => self.preskoci(),
            Dugme::Kraj => self.izadji(),
            Dugme::Ponovo => self.ponovo(),
            Dugme::Nagrada => {
                self.pauziraj(false);
                self.lista = None;
                self.prozor = Some(Prozor::Rezultati);
            }
            Dugme::Najbolji => {
                self.prozor = None;
                self.lista = Some(None);
            }
            Dugme::Mejl => self.prozor = Some(Prozor::Mejl),
            Dugme::Abaut => {
                self.pauziraj(false);
                self.prozor = Some(Prozor::Abaut);
            }
            Dugme::Vodic => {
                if self.voditelj_dokon() && !self.zamrznuto() {
                    self.voditelj(0x73, true);
                }
            }
            Dugme::Potvrdi => self.potvrdi(),
        }
    }
    fn ponovo(&mut self) {
        self.pauziraj(false);
        self.upisi_ime();
        self.lista = None;
        self.prekini_voditelja();
        self.stani_govor();
        for t in [T::Sacekaj, T::Skor, T::Foto, T::Cekaj, T::Plocice, T::Providan] {
            self.iskljuci(t);
        }
        self.zaustavi_sat();
        self.ponavljanja += !self.zavrsena as i32;
        self.unos.clear();
        self.unos_ukljucen = false;
        self.slag_otkljucana = false;
        self.dozvoljen_izbor = false;
        self.kursor = None;
        self.prozor = None;
        self.prikaz = 0;
        self.reset_partije();
    }
    pub fn izadji(&mut self) {
        self.drustvo_prozor(false);
        self.mini_prozor(false);
        self.podesavanja(false);
        self.tv_meni = None;
        self.pauza = false;
        if !self.izlazi {
            self.upisi_ime();
            self.izlazi = true;
            self.anim = None;
            self.zaustavi_sat();
            self.javi(Dogadjaj::StaniGovor);
            self.javi(Dogadjaj::StaniSnimak);
            self.tajmer = [NIKAD; BR_T];
            self.ukljuci(T::Izlaz, 1.2);
        }
    }
    fn preskoci_uvod(&mut self) {
        self.iskljuci(T::Snimak);
        self.kraj_snimka();
    }
    pub fn taster(&mut self, k: Taster) {
        if self.izlazi {
            return;
        }
        if self.uvod > 0 {
            if matches!(k, Taster::Izlaz | Taster::Potvrda | Taster::Razmak) {
                self.preskoci_uvod();
            }
            return;
        }
        self.budi_se();
        if self.podesava {
            let p = self.podesi.taster(&mut self.op, k);
            return self.ishod_podesavanja(p);
        }
        if let Some(m) = self.tv_meni {
            let stavke = self.tv_meni_stavke();
            let n = stavke.len();
            let m = m.min(n - 1);
            match k {
                Taster::Gore => {
                    self.tv_meni = Some((m + n - 1) % n);
                    self.efekat(0);
                }
                Taster::Dole => {
                    self.tv_meni = Some((m + 1) % n);
                    self.efekat(0);
                }
                Taster::Izlaz | Taster::Meni => self.zatvori_tv_meni(),
                Taster::Potvrda | Taster::Razmak => self.uradi_tv_meni(stavke[m].0),
                _ => {}
            }
            return;
        }
        if self.daljinski && self.trazi_tekst() {
            let redovi = self.dirke_redovi();
            let r = self.tast_kursor.0.min(redovi.len() - 1);
            let c = self.tast_kursor.1.min(redovi[r].len() - 1);
            match k {
                Taster::Levo => {
                    self.tast_kursor = (r, (c + redovi[r].len() - 1) % redovi[r].len());
                    return self.efekat(0);
                }
                Taster::Desno => {
                    self.tast_kursor = (r, (c + 1) % redovi[r].len());
                    return self.efekat(0);
                }
                Taster::Gore | Taster::Dole => {
                    let nr = if k == Taster::Gore { (r + redovi.len() - 1) % redovi.len() } else { (r + 1) % redovi.len() };
                    let cx = redovi[r][c].0.0 + redovi[r][c].0.2 / 2.0;
                    let nc = redovi[nr].iter().enumerate().min_by(|a, b| (a.1.0.0 + a.1.0.2 / 2.0 - cx).abs().total_cmp(&(b.1.0.0 + b.1.0.2 / 2.0 - cx).abs())).map_or(0, |x| x.0);
                    self.tast_kursor = (nr, nc);
                    return self.efekat(0);
                }
                Taster::Potvrda | Taster::Razmak => {
                    let t = redovi[r][c].1;
                    self.efekat(0);
                    let malo = self.ime_sad().is_some_and(|i| i.chars().last().is_some_and(|ch| ch != ' '));
                    let t = match t {
                        Taster::Slovo(ch) if malo => Taster::Slovo(ch.to_lowercase().next().unwrap()),
                        t => t,
                    };
                    return self.taster_bez_tastature(t);
                }
                Taster::Izlaz => {
                    if !self.drustvo_otvoreno && !self.mini_otvoren && !self.pita_za_ime() {
                        return self.otvori_tv_meni();
                    }
                    return self.taster_bez_tastature(Taster::Izlaz);
                }
                Taster::Meni => {
                    if !self.drustvo_otvoreno && !self.mini_otvoren {
                        return self.otvori_tv_meni();
                    }
                    return self.taster_bez_tastature(Taster::Meni);
                }
                _ => return self.taster_bez_tastature(k),
            }
        }
        self.taster_bez_tastature(k);
    }
    fn taster_bez_tastature(&mut self, k: Taster) {
        if self.drustvo_otvoreno {
            if k == Taster::Meni {
                return self.podesavanja(true);
            }
            let seme = self.r.br(1 << 31) as u64;
            let k = if self.op.obrnute_strelice && self.drustvo.p.as_ref().is_some_and(|p| p.faza == crate::partija::Faza::Zadatak && p.zad().vrsta == crate::partija::Vrsta::Slozi) {
                match k {
                    Taster::Levo => Taster::Desno,
                    Taster::Desno => Taster::Levo,
                    Taster::Gore => Taster::Dole,
                    Taster::Dole => Taster::Gore,
                    Taster::Slovo('a' | 'A') => Taster::Slovo('d'),
                    Taster::Slovo('d' | 'D') => Taster::Slovo('a'),
                    Taster::Slovo('w' | 'W') => Taster::Slovo('s'),
                    Taster::Slovo('s' | 'S') => Taster::Slovo('w'),
                    k => k,
                }
            } else {
                k
            };
            self.drustvo.taster(k, &mut self.mini.liste, &self.kat, &self.pitanja, seme);
            return self.iz_drustva();
        }
        if self.mini_otvoren {
            if k == Taster::Meni {
                return self.podesavanja(true);
            }
            let i = self.mini.taster(k);
            return self.ishod_mini(i);
        }
        if self.pauza {
            if k == Taster::Meni && self.daljinski {
                return self.otvori_tv_meni();
            }
            if matches!(k, Taster::Izlaz | Taster::Potvrda | Taster::Razmak | Taster::Slovo('p' | 'P')) {
                self.pauziraj(false);
            }
            return;
        }
        if self.pita_za_ime() {
            return match (k, &mut self.upis) {
                (Taster::Potvrda, _) => self.upisi_ime(),
                (Taster::Izlaz, u) => *u = None,
                (_, Some(u)) => kucaj(&mut u.0, k),
                _ => {}
            };
        }
        if self.lista.is_some() {
            if matches!(k, Taster::Izlaz | Taster::Potvrda | Taster::Razmak) {
                self.lista = None;
            }
            return;
        }
        if let Some(p) = self.prozor {
            match k {
                Taster::Izlaz => self.prozor = None,
                Taster::Potvrda | Taster::Razmak if p == Prozor::Rezultati && !self.kat.remake => {
                    self.prozor = None;
                    self.lista = Some(None);
                }
                Taster::Potvrda | Taster::Razmak => self.prozor = None,
                _ => {}
            }
            return;
        }
        if k == Taster::Meni {
            return self.otvori_tv_meni();
        }
        if k == Taster::Izlaz {
            if self.daljinski {
                return self.otvori_tv_meni();
            }
            return self.izadji();
        }
        if k == Taster::Preskoci || self.daljinski && matches!(k, Taster::Potvrda | Taster::Razmak) && self.moze_da_preskoci() {
            return self.preskoci();
        }
        let smer = match k {
            Taster::Levo => Some((-1, 0)),
            Taster::Desno => Some((1, 0)),
            Taster::Gore => Some((0, -1)),
            Taster::Dole => Some((0, 1)),
            _ => None,
        };
        if self.unos_ukljucen {
            if let Some(i) = ponuda::taster(&self.unos, k).filter(|_| self.ponudjeni().is_some()) {
                self.unos = ponuda::slovo(i);
                return self.efekat(0);
            }
            match k {
                Taster::Potvrda => self.potvrdi(),
                Taster::Brisi => {
                    self.unos.pop();
                }
                Taster::Razmak if self.unos.chars().count() < 20 => self.unos.push(' '),
                Taster::Slovo(c) if self.unos.chars().count() < 20 && !c.is_control() => self.unos.push(c),
                _ => {}
            }
            return;
        }
        if matches!(k, Taster::Slovo('p' | 'P')) {
            return self.pauziraj(true);
        }
        match self.panel {
            Panel::Izbor if self.dozvoljen_izbor && self.prozor.is_none() => match (smer, self.nad, k) {
                (Some((dx, dy)), _, _) => {
                    // ide se dalje u istom smeru dok se ne naidje na pitanje koje jos nije otvoreno
                    let od = self.nad.unwrap_or(if dx + dy > 0 { 8 } else { 0 }) as i32;
                    let mut i = od;
                    for _ in 0..9 {
                        i = (i + dx + 3 * dy).rem_euclid(9);
                        if self.mesta[i as usize].ishod.is_none() {
                            break;
                        }
                    }
                    let slobodno = |i: i32| self.mesta[i as usize].ishod.is_none();
                    let i = if slobodno(i) { Some(i as usize) } else { (0..9).find(|i| slobodno(*i)).map(|i| i as usize) };
                    if i != self.nad {
                        self.nad = i;
                        self.efekat(0);
                    }
                }
                (_, Some(i), Taster::Potvrda | Taster::Razmak) if self.mesta[i].ishod.is_none() => self.izaberi(i),
                _ => {}
            },
            Panel::Tabla if self.stavlja() => match (smer, k) {
                (Some((x, y)), _) => self.pomeri_kursor(x, y),
                (_, Taster::Potvrda | Taster::Razmak) => self.spusti(),
                _ => {}
            },
            // strelica gura plocicu u prazno polje
            Panel::Slagalica if self.slag_otkljucana => {
                // W A S D rade isto sto i strelice
                let slovo = match k {
                    Taster::Slovo('a' | 'A') => Some((-1, 0)),
                    Taster::Slovo('d' | 'D') => Some((1, 0)),
                    Taster::Slovo('w' | 'W') => Some((0, -1)),
                    Taster::Slovo('s' | 'S') => Some((0, 1)),
                    _ => None,
                };
                if let Some((dx, dy)) = smer.or(slovo) {
                    let o = if self.op.obrnute_strelice { -1 } else { 1 };
                    let (dx, dy) = (dx * o, dy * o);
                    let p = self.slag.prazno() as i32;
                    let (x, y) = (p % 4 - dx, p / 4 - dy);
                    if (0..4).contains(&x) && (0..4).contains(&y) {
                        self.plocica((y * 4 + x) as usize);
                    }
                }
            }
            Panel::BumBam if self.sat_radi => match k {
                Taster::Levo | Taster::Gore | Taster::Slovo('d' | 'D' | 'y' | 'Y') => self.odgovori_bumbam(true),
                Taster::Desno | Taster::Dole | Taster::Slovo('n' | 'N' | 'x' | 'X') => self.odgovori_bumbam(false),
                _ => {
                    self.voditelj(0x42, false);
                    self.kom = 7;
                }
            },
            _ => {}
        }
    }

    // ------------------------------------------------------------ slika

    /// Pomera i uvecava crteze od `od` do kraja na mesto koje taj deo ima u trenutnom rasporedu.
    fn smesti(&self, o: &mut [Crtez], d: Deo) {
        Self::skaliraj(o, self.deo(d));
    }
    fn skaliraj(o: &mut [Crtez], (k, a, b): (f32, f32, f32)) {
        for c in o {
            match c {
                Crtez::Slika(_, x, y, w, h, _) => {
                    (*x, *y) = (*x * k + a, *y * k + b);
                    // negativna velicina znaci prirodna velicina slike
                    if *w > 0.0 {
                        (*w, *h) = (*w * k, *h * k);
                    }
                }
                Crtez::Boja(_, x, y, w, h) | Crtez::Snimak(x, y, w, h) | Crtez::Staklo(x, y, w, h, _) | Crtez::Duh(_, x, y, w, h, _) | Crtez::Veo(_, _, x, y, w, h) => (*x, *y, *w, *h) = (*x * k + a, *y * k + b, *w * k, *h * k),
                Crtez::Tekst(_, x, y, v, _, _, w) => (*x, *y, *v, *w) = (*x * k + a, *y * k + b, *v * k, *w * k),
                Crtez::Mrak(_) => {}
            }
        }
    }
    /// Sve sto se vidi, od dna ka vrhu, u koordinatama platna (`Nacin::platno`).
    pub fn scena(&self) -> Vec<Crtez> {
        let mut o = self.scena_igre();
        if self.sa_trakom() {
            self.crtaj_traku(&mut o);
        }
        o
    }
    fn scena_igre(&self) -> Vec<Crtez> {
        let (sirina, visina) = self.platno();
        if self.uvod > 0 {
            let mut v = vec![Crtez::Boja([0, 0, 0], 0., 0., sirina, visina), Crtez::Snimak((sirina - 800.) / 2., 0., 800., 600.)];
            if self.op.crt > 0 {
                v.push(Crtez::Staklo((sirina - 800.) / 2., 0., 800., 600., self.op.crt));
            }
            if (self.op.tv_rezim || self.dzojstik) && self.op.uputstva && self.t - self.snimak_od < 6.0 {
                crate::komande::traka(&mut v, &self.komande(), self.dzojstik, (0.0, visina - 48.0, sirina, 30.0));
            }
            return v;
        }
        let slika = |ime: &str, x: f32, y: f32, w: f32, h: f32| Crtez::Slika(ime.into(), x, y, w, h, CELA);
        let siroko = self.op.prikaz == Nacin::Siroko;
        if self.drustvo_otvoreno {
            return self.scena_drustva(siroko);
        }
        let slozen = self.raspored().slozen();
        let mut o = if slozen { self.podloga() } else { vec![slika(if self.dugo() { "UI_DUGO" } else if siroko { "UI_SIROKO" } else { "UI_IMGPOZADINA" }, 0., 0., sirina, visina)] };
        let mut deo = |d: Deo, mut v: Vec<Crtez>| {
            self.smesti(&mut v, d);
            o.append(&mut v);
        };

        let mut v = vec![];
        if slozen {
            deli(&mut v, "KR_BODOVI", (16., 122., 184., 116.));
            // natpis u originalu stoji pola na okviru, a pola na zelenoj podlozi, pa se pise ponovo
            for (dx, dy, b) in [(-1.2, 0., [16, 70, 50]), (1.2, 0., [16, 70, 50]), (0., -1.2, [16, 70, 50]), (1., 1.8, [16, 70, 50]), (0., 0., [255, 255, 255])] {
                v.push(Crtez::Tekst("BODOVI".into(), 54. + dx, 132. + dy, 20., b, Pismo::Strip, 100.));
            }
        }
        v.push(slika("UI_IMGBRPODLOGA", 43., 165., 126., 50.));
        for (i, d) in [100, 10, 1].iter().enumerate() {
            let c = (self.prikaz / d % 10) as f32;
            v.push(Crtez::Slika("CIFRE".into(), 43. + 42. * i as f32, 165., 42., 50., [c / 10., 0., (c + 1.) / 10., 1.]));
        }
        deo(Deo::Bodovi, v);
        if let Some(i) = self.ikona_nivoa().filter(|_| self.raspored() != Raspored::Krupno || !self.trazi_tekst()) {
            let n = i as usize - 1;
            let x = if siroko { SIROKE_IKONE[n] / IKONA_K - 45. } else { [260., 351., 440., 530., 620.][n] };
            if slozen {
                let (x, y, w, h) = self.mesto_nivoa();
                if w > 0.0 {
                    deo(Deo::Ikone, vec![slika(&format!("UI_SIRINIVO{i}"), x, y, w, h)]);
                }
            } else {
                deo(Deo::Ikone, vec![slika(&format!("UI_{}{i}", if siroko { "SIRINIVO" } else { "ICONIVO" }), x, 22., 90., 80.)]);
            }
        }
        let mut v = vec![];
        let pokriven = slozen && self.trazi_tekst();
        if slozen && !pokriven {
            deli(&mut v, "KR_VOD", (8., 242., 195., 172.));
        }
        v.push(Crtez::Snimak(26., 260., 160., 128.));
        if self.op.crt > 0 {
            v.push(Crtez::Staklo(26., 260., 160., 128., self.op.crt));
        }
        if self.dugme == Some(Dugme::Vodic) && self.pritisnuto == self.dugme {
            v.push(slika("UI_ICOSPIKOFF", 162., 396., 14., 14.));
        }
        deo(Deo::Voditelj, if pokriven { vec![] } else { v });
        let sek = self.sekunde.max(0);
        let mut v = vec![];
        if slozen {
            deli(&mut v, "KR_SAT", (33., 418., 151., 160.));
        }
        v.extend([Crtez::Boja([0, 0, 0], 61., 479., 95., 36.), Crtez::Tekst(format!("{:02}:{:02}", sek / 60, sek % 60), 61., 480., 31., [255, 0, 0], Pismo::Cifre, 95.)]);
        deo(Deo::Sat, v);

        let mut v = vec![];
        if slozen {
            senka(&mut v, "KR_OKVIR", (206., 122., 548., 418.));
            v.push(slika("KR_UGAO", 594., 394., 160., 146.7));
            v.push(slika("KR_OKVIR", 206., 122., 548., 418.));
            v.push(slika("KR_TRAKA", 207., 541., 548., 45.));
            v.push(slika("KR_D_POTVRDI", 221., 538., 56., 52.));
        }
        if !siroko && !slozen {
            v.push(slika("UI_IMGABDUGME", 726., 500., 57., 47.));
        }
        if slozen {
            self.crtaj_dugmad(&mut v);
        }
        for (d, ime) in [(Dugme::Mini, "UI_DUGMEMINI"), (Dugme::Podesi, "UI_DUGMEPRIKAZ")].into_iter().filter(|_| !slozen) {
            if d == Dugme::Podesi || !self.kat.remake {
                let (x, y) = self.mesto_dugmeta(d);
                v.push(slika(ime, x - 5., y - 6., 44., 46.));
            }
        }
        if !self.kat.remake && !slozen {
            let (x, y) = self.mesto_dugmeta(Dugme::Drustvo);
            v.push(slika("UI_DUGMEDRUSTVO", x - 4., y - 4., 42., 42.));
        }
        if self.moze_da_preskoci() {
            ploca::dugme_v(&mut v, (491., 546., if siroko { 186. } else { 200. }, 34.), "Preskoči", 23.5, if self.dugme == Some(Dugme::Preskoci) { "ZEL" } else { "ZUT" });
        } else if self.nad_satom && !self.zamrznuto() {
            ploca::sredina(&mut v, "Klikni na sat za pauzu", (491., 544., 186., 40.), 22., ploca::LJUB);
        } else if self.dugme == Some(Dugme::Drustvo) {
            ploca::sredina(&mut v, "Igraj u društvu (1–5 igrača)", (491., 544., 186., 40.), 22., ploca::LJUB);
        } else if self.kom_sada() == 15 && self.ponudjeni().is_some() {
            // u originalu ovde pise "Upisi a, b, c ili d", a sada se bira
            ploca::sredina(&mut v, "Izaberi odgovor", (491., 544., 186., 40.), 22., ploca::LJUB);
        } else if self.kom_sada() > 0 {
            // u sirokom prikazu bi natpis presao preko okvira, pa je malo uzi
            let k = if siroko { 0.93 } else { 1.0 };
            if slozen {
                v.push(Crtez::Slika(format!("KOMENT_K{:02}", self.kom_sada()), 502., 546., 200., 35., CELA));
            } else {
                v.push(Crtez::Slika(format!("KOMENT_K{:02}", self.kom_sada()), 491., 544., 200. * k, 40., CELA));
            }
        }
        if let Some(d) = self.dugme.filter(|d| !slozen || *d == Dugme::Potvrdi) {
            let b = 1 + (self.pritisnuto == Some(d)) as u8;
            let ime = match d {
                Dugme::Ponovo => "PONOVO",
                Dugme::Kraj => "KRAJ",
                Dugme::Abaut => "ABAUT",
                Dugme::Nagrada => "NAGRADA",
                Dugme::Potvrdi => "POTVRDI",
                Dugme::Mini => "MINI",
                Dugme::Podesi => "PRIKAZ",
                Dugme::Drustvo => "DRUSTVO",
                Dugme::Vodic | Dugme::Mejl | Dugme::Najbolji | Dugme::Preskoci => "",
            };
            if !ime.is_empty() {
                let (x, y) = self.mesto_dugmeta(d);
                // okruglo dugme sa klikerima je crtano sa svojim rubom
                let e = if d == Dugme::Drustvo { 4. } else { 0. };
                v.push(slika(&format!("UI_ICO{ime}{b}"), x - e, y - e, 34. + 2. * e, 34. + 2. * e));
            }
        }
        if slozen {
            v.push(Crtez::Boja([76, 22, 150], 280.5, 546.5, 203., 33.));
            v.push(Crtez::Boja([255, 212, 254], 282., 548., 200., 30.));
        } else {
            v.push(Crtez::Boja([255, 212, 254], 290., 550., 175., 22.));
        }
        // uz ponudjene odgovore u polju pise ceo izabrani, a ne samo slovo
        let izbor = self.ponudjeni().zip(ponuda::izabran(&self.unos)).map(|(t, i)| t[i].chars().take(18).collect::<String>());
        let unos = izbor.as_ref().unwrap_or(&self.unos);
        let kursor = if self.unos_ukljucen && self.ponudjeni().is_none() && self.t % 1.0 < 0.55 { "|" } else { "" };
        let boja = if self.unos_ukljucen { [0, 0, 0] } else { [110, 100, 110] };
        if slozen {
            let v0 = 24.0f32.min(24.0 * 190.0 / ploca::sirina(unos, 24.0).max(1.0));
            ploca::natpis(&mut v, &format!("{unos}{kursor}"), 287., 563. - v0 * 0.62, v0, boja);
        } else {
            v.push(Crtez::Tekst(format!("{unos}{kursor}"), 290., 548., 17., boja, Pismo::Obicno, 0.));
        }
        self.crtaj_panel(&mut v);
        self.veo(&mut v);
        if let Some(p) = self.prozor {
            v.push(slika(["OKRUZ_NAGRADA", "OKRUZ_MAILNAGR", "OKRUZ_ABAUT"][p as usize], PX, PY, 518., 390.));
            if p == Prozor::Rezultati {
                for (j, z) in self.ist.partije.iter().enumerate() {
                    for (i, x) in [385., 72., 133., 192., 254., 312.].iter().enumerate() {
                        v.push(Crtez::Tekst(format!("{:>3}", z[i]), PX + x, PY + 92. + 40. * j as f32, 21., [235, 0, 0], Pismo::Cifre, 43.));
                    }
                }
                let (a, b, c, d) = NAJBOLJI;
                if !self.kat.remake {
                    ploca::dugme(&mut v, (PX + a, PY + b, c, d), "Najboljih deset", if self.dugme == Some(Dugme::Najbolji) { "ZUT" } else { "ZEL" });
                }
                if self.dugme == Some(Dugme::Mejl) && self.pritisnuto == self.dugme {
                    v.push(slika("UI_ICOMAIL", PX + 275., PY + 303., 200., 65.));
                }
            }
        }
        let mut l = vec![];
        if let (true, Some((ime, p, _))) = (self.pita_za_ime(), &self.upis) {
            let m = self.mini.liste.mesto(KVIZ, *p, false).unwrap_or(0);
            crtaj_upis(&mut l, m, Mera::Bodovi, *p, ime, self.t as f32);
        } else if let Some(m) = self.lista {
            crtaj_listu(&mut l, "Najbolji u kvizu", Mera::Bodovi, self.mini.liste.lista(KVIZ), m);
        }
        l.iter_mut().for_each(|c| c.pomeri(PX, PY));
        v.append(&mut l);
        if self.mini_otvoren {
            self.mini.scena(&mut v, PX, PY);
        }
        if self.pauza && !self.mini_otvoren {
            // pokriva ceo panel, da pauza ne bude dodatno vreme za razmisljanje
            ploca::prozorcic(&mut v, (PX + 4., PY + 4., 510., 382.));
            ploca::naslov(&mut v, "Pauza", (PX + 109., PY + 70., 300., 60.), 46.);
            ploca::sredina(&mut v, "Klikeri te čekaju, a sat stoji.", (PX + 59., PY + 165., 400., 30.), 22., ploca::TAMNO);
            ploca::dugme_v(&mut v, (PX + 184., PY + 240., 150., 38.), "Nastavi", 22., "ZEL");
        }
        if let Some(m) = self.tv_meni {
            let stavke = self.tv_meni_stavke();
            let m = m.min(stavke.len() - 1);
            ploca::prozorcic(&mut v, (PX + 96., PY + 14., 326., 362.));
            ploca::naslov(&mut v, "Meni", (PX + 116., PY + 24., 286., 34.), 28.);
            let korak = (296.0 / stavke.len() as f32).min(36.0);
            let h = (korak - 5.0).max(24.0);
            for (i, (s, tekst)) in stavke.iter().enumerate() {
                let y = PY + 68.0 + i as f32 * korak;
                let boja = if i == m { "ZUT" } else if *s == TvStavka::Nastavi { "ZEL" } else if *s == TvStavka::Izlaz { "CRV" } else { "PLA" };
                ploca::dugme(&mut v, (PX + 126., y, 266., h), tekst, boja);
            }
        }
        if self.podesava {
            self.podesi.scena(&self.op, &mut v, PX, PY);
        }
        self.iskoci(&mut v);
        deo(Deo::Glavni, v);
        if siroko && !slozen {
            // u uglu slika glavnog prozora ostao je komad starog dugmeta: preko njega ide cista pozadina
            let (x, y, w, h) = (985. + if self.izduzeno { DUGO_X } else { 0. }, 488., 18., 36.);
            o.push(Crtez::Slika(if self.izduzeno { "UI_DUGO" } else { "UI_SIROKO" }.into(), x, y, w, h, [x / sirina, y / visina, (x + w) / sirina, (y + h) / visina]));
        }
        self.cestice.scena(&mut o);
        if self.trazi_tekst() {
            self.crtaj_tastaturu(&mut o);
        }
        if self.izlazi {
            o.push(Crtez::Mrak((1.0 - (self.tajmer[T::Izlaz as usize].min(self.t + 1.2) - self.t) / 1.0).clamp(0., 1.) as f32));
        }
        o
    }
    /// Zelena podloga preko celog platna, isecena da se preliv ne razvuce.
    fn podloga(&self) -> Vec<Crtez> {
        let (w, h) = self.platno();
        let d = if w > h { [0.0, 0.0, 1.0, (h / w * 1.6).min(1.0)] } else { [0.0, 0.0, 1.0, 1.0] };
        let mut o = vec![Crtez::Slika("KR_POZ".into(), 0., 0., w, h, d)];
        if self.uspravno > 0.0 && self.uspravne_mere().1 && self.nivo == 0 && !self.drustvo_otvoreno {
            o.push(Crtez::Slika("KR_LOGO".into(), 0., 0., 180., 141., CELA));
        }
        o
    }
    fn crtaj_dugmad(&self, v: &mut Vec<Crtez>) {
        if self.bez_dugmadi() {
            return;
        }
        for d in RED_DUGMADI {
            // slika, pomeraj od mesta dugmeta i velicina
            let (ime, a, b, w, h) = match d {
                Dugme::Kraj => ("KR_D_KRAJ", -6., -7., 48., 48.),
                Dugme::Ponovo => ("KR_D_PONOVO", -5., -7., 50., 50.),
                Dugme::Nagrada => ("KR_D_NAGRADA", -7., -9., 50., 54.),
                Dugme::Abaut => ("KR_D_ABAUT", -10., -10., 60., 56.),
                Dugme::Mini => ("UI_DUGMEMINI", -5., -6., 44., 46.),
                Dugme::Podesi => ("UI_DUGMEPRIKAZ", -5., -6., 44., 46.),
                _ => ("UI_DUGMEDRUSTVO", -4., -4., 42., 42.),
            };
            let ne = if self.drustvo_otvoreno { !matches!(d, Dugme::Kraj | Dugme::Podesi) && !(d == Dugme::Ponovo && self.drustvo.p.is_some()) } else { self.kat.remake && matches!(d, Dugme::Mini | Dugme::Drustvo) };
            if ne {
                continue;
            }
            // dugme ispod misa malo poraste, a pritisnuto se spusti
            let k = if self.dugme != Some(d) { 1.0 } else if self.pritisnuto == Some(d) { 0.94 } else { 1.12 };
            let (x, y) = self.mesto_dugmeta(d);
            let mut s = |ime: &str, a: f32, b: f32, w: f32, h: f32| v.push(Crtez::Slika(ime.into(), x + 17. + (a - 17.) * k, y + 17. + (b - 17.) * k, w * k, h * k, CELA));
            s(ime, a, b, w, h);
            match d {
                Dugme::Mini => s("UI_ICOMINI1", 0., 0., 34., 34.),
                Dugme::Podesi => s("UI_ICOPRIKAZ1", 0., 0., 34., 34.),
                _ => {}
            }
        }
    }
    /// Nova tabla se pojavi iz svetla, kao kad reditelj promeni kameru.
    fn veo(&self, v: &mut Vec<Crtez>) {
        let p = ((self.t_slike - self.novo_od.0) / 0.32) as f32;
        if self.op.animacije && p < 1.0 {
            v.push(Crtez::Veo([214, 255, 240], 0.75 * (1.0 - p) * (1.0 - p), PX, PY, 518., 390.));
        }
    }
    /// Prozor preko table se isto otvori iz svetla, samo brze.
    fn iskoci(&self, v: &mut Vec<Crtez>) {
        let p = ((self.t_slike - self.novo_od.1) / 0.18) as f32;
        if self.op.animacije && (0.0..1.0).contains(&p) {
            v.push(Crtez::Veo([255, 255, 255], 0.6 * (1.0 - p), PX, PY, 518., 390.));
        }
    }
    /// Voditelj na malom televizoru, isecenom iz originalne pozadine.
    fn televizor(&self, o: &mut Vec<Crtez>, (x, y, k): (f32, f32, f32)) {
        let r = 52.0 / 3.0 * k;
        o.push(Crtez::Slika("KR_VODS".into(), x - r, y - r, 195.0 * k + 2.0 * r, 172.0 * k + 2.0 * r, CELA));
        o.push(Crtez::Slika("KR_VOD".into(), x, y, 195.0 * k, 172.0 * k, CELA));
        o.push(Crtez::Snimak(x + 18.0 * k, y + 18.0 * k, 160.0 * k, 128.0 * k));
        if self.op.crt > 0 {
            o.push(Crtez::Staklo(x + 18.0 * k, y + 18.0 * k, 160.0 * k, 128.0 * k, self.op.crt));
        }
    }
    fn scena_drustva(&self, siroko: bool) -> Vec<Crtez> {
        let slozen = self.raspored().slozen();
        let mut o = if slozen {
            let mut o = self.podloga();
            let (naslov, mesta, sat) = self.mesta_drustva();
            // televizor stoji ispod naslova ili uz sat, gde ima mesta
            let l = self.levi_stubac();
            let (sat, tv) = match self.raspored() {
                _ if !self.drustvo.ima_lice || self.trazi_tekst() => (sat, None),
                Raspored::KrupnoDugo => (sat, Some(((l - 190.0) / 2.0 - 72.0, 68.0, 0.74))),
                Raspored::Krupno => ((l * 0.52, 422.0, l * 0.46, 160.0), Some((6.0, 440.0, 0.74))),
                Raspored::Uspravno => {
                    // ispod dugmadi, tamo gde se inace otvara tastatura
                    let (_, y, w, h) = self.uspravno_dole();
                    let k = (h / 190.0).min(2.6);
                    (sat, (k > 0.8).then_some((6.0 + (w - 195.0 * k) / 2.0, y + (h - 172.0 * k) / 2.0, k)))
                }
                _ => (sat, None),
            };
            self.drustvo.semafori(&mut o, naslov, mesta, sat);
            tv.into_iter().for_each(|m| self.televizor(&mut o, m));
            o
        } else {
            let mut o = self.drustvo.levo(siroko, self.dugo());
            self.drustvo.mesto_tv(siroko, self.dugo()).into_iter().for_each(|m| self.televizor(&mut o, m));
            o
        };
        let mut v = vec![];
        if slozen {
            senka(&mut v, "KR_OKVIR", (206., 122., 548., 418.));
            v.push(Crtez::Slika("KR_TRAKA".into(), 207., 541., 548., 45., CELA));
            self.crtaj_dugmad(&mut v);
        }
        let mut p = self.drustvo.panel(&self.mini.liste);
        p.iter_mut().for_each(|c| c.pomeri(PX, PY));
        v.append(&mut p);
        if !siroko && !slozen {
            let (x, y) = self.mesto_dugmeta(Dugme::Podesi);
            v.push(Crtez::Slika("UI_DUGMEPRIKAZ".into(), x - 5., y - 6., 44., 46., CELA));
        }
        if let Some((d, ime)) = self.dugme.filter(|_| !slozen).and_then(|d| Some((d, match d { Dugme::Ponovo => "PONOVO", Dugme::Kraj => "KRAJ", Dugme::Podesi => "PRIKAZ", _ => return None }))) {
            let (x, y) = self.mesto_dugmeta(d);
            v.push(Crtez::Slika(format!("UI_ICO{ime}{}", 1 + (self.pritisnuto == Some(d)) as u8), x, y, 34., 34., CELA));
        }
        self.veo(&mut v);
        if self.podesava {
            self.podesi.scena(&self.op, &mut v, PX, PY);
            self.iskoci(&mut v);
        }
        self.smesti(&mut v, Deo::Glavni);
        o.append(&mut v);
        self.cestice.scena(&mut o);
        if self.trazi_tekst() {
            self.crtaj_tastaturu(&mut o);
        }
        if self.izlazi {
            o.push(Crtez::Mrak((1.0 - (self.tajmer[T::Izlaz as usize].min(self.t + 1.2) - self.t) / 1.0).clamp(0., 1.) as f32));
        }
        o
    }
    fn kom_sada(&self) -> u8 {
        match self.dugme {
            Some(Dugme::Mini) => 23,
            Some(Dugme::Podesi) => 24,
            _ if self.podesava => 25,
            // natpisi u slici govore o misu
            _ if self.mini_otvoren && self.daljinski => 0,
            _ if self.mini_otvoren => if self.mini.igra.is_none() { 27 } else if self.mini.reseno() { 29 } else { 28 },
            _ if self.prozor.is_some() => 22,
            Some(Dugme::Ponovo) => 10,
            Some(Dugme::Kraj) => 11,
            Some(Dugme::Abaut) => 12,
            Some(Dugme::Nagrada) => 13,
            _ => self.kom,
        }
    }
    /// Dok se predstavlja novom igracu, voditelj pokazuje redom svih pet nivoa.
    fn ikona_nivoa(&self) -> Option<u8> {
        if self.anim == Some(1) {
            let k = ((self.t - self.snimak_od) * 15.0) as u32;
            return Some(match k {
                208..=277 => 1,
                278..=395 => 2,
                396..=537 => 3,
                538..=635 => 4,
                636..=778 => 5,
                _ => return None,
            });
        }
        (self.ikona > 0).then_some(self.ikona)
    }
    fn crtaj_panel(&self, o: &mut Vec<Crtez>) {
        let mut s = |ime: String, x: f32, y: f32, w: f32, h: f32| o.push(Crtez::Slika(ime, PX + x, PY + y, w, h, CELA));
        let n = self.nivo;
        // posle 1. i 4. nivoa tabla jos stoji dok voditelj sabira
        let sl = if matches!(self.panel, Panel::Izbor | Panel::Pitanje | Panel::Tabla) { if n >= 4 { 4 } else { 1 } } else { n };
        let ab = if sl == 1 { 'A' } else { 'B' };
        match self.panel {
            Panel::Nema => {}
            Panel::Izbor => {
                s(format!("OKRUZ_IZBPIT{sl}"), 0., 0., 518., 390.);
                for (i, m) in self.mesta.iter().enumerate() {
                    let (x, y) = (IZBOR_X[i % 3], IZBOR_Y[i / 3]);
                    match m.ishod {
                        Some(p) => s(format!("OKRUZ_S{ab}{}", ime_paketa(&p)), x + 10., y, 90., 70.),
                        None => {
                            let u = self.nad == Some(i) || self.dozvoljen_izbor_u_toku(i);
                            s(format!("OKRUZ_{ab}{}PIT{}", if u { 'U' } else { 'D' }, i + 1), x, y, 110., 70.)
                        }
                    }
                }
            }
            Panel::Pitanje => {
                s(format!("OKRUZ_POSPIT{sl}"), 0., 0., 518., 390.);
                let oz = self.oznaka();
                let (faza, e) = (self.foto.0, self.foto.1 as f32);
                let omot = format!("N{n}_{ab}PIT{}", self.izabrano + 1);
                match faza {
                    1 if self.foto.1 < 16 => s(omot, 55., 43. + e * 7., 267., (15. - e) * 14. + 3.),
                    2 => s(omot, 55. + e * 9., 43. + e * 7., (15. - e) * 18. - 3., (15. - e) * 14. + 3.),
                    _ => {}
                }
                if self.sve_vidljivo {
                    s(format!("N{n}_S{oz}"), 55., 43., 267., 213.);
                    s(format!("N{n}_P{oz}"), 60., 274., 260., 60.);
                    s(format!("OKRUZ_{ab}{}", ime_paketa(&self.mesta[self.izabrano].polje.paket)), 365., 263., 78., 64.);
                }
                if let Some(t) = self.ponudjeni().filter(|_| self.sve_vidljivo || self.resenje) {
                    let tacan = if self.resenje { ponuda::izabran(&self.pitanje().slovo) } else { None };
                    let z = ponuda::Izgled { izbor: ponuda::izabran(&self.unos), nad: self.odgovor_na(self.mis_bio.0, self.mis_bio.1), tacan, radi: self.unos_ukljucen, bili: [false; 4] };
                    ponuda::crtaj(o, &ploca::Mesto { x: PX, y: PY, k: 1.0, suf: "" }, &t, &z);
                    return;
                }
                // velicina -1: prirodna velicina slike (trecina sacuvane)
                if self.resenje {
                    s(format!("N{n}_R{oz}"), 329., 46., -1., -1.);
                } else if self.sve_vidljivo && self.pitanje().ponudjeni {
                    s(format!("N{n}_O{oz}"), 329., 46., -1., -1.);
                }
            }
            Panel::Tabla => {
                s(format!("OKRUZ_SLAKLI{sl}"), 0., 0., 518., 390.);
                for y in 0..5 {
                    for x in 0..5 {
                        if self.tabla.p[y][x] > 0 {
                            s(format!("OKRUZ_{ab}{}", BOJE[self.tabla.p[y][x] as usize]), TABLA_X[x], TABLA_Y[y], 32., 32.);
                        }
                    }
                }
                if let Some(k) = self.kursor {
                    let (x, y) = k.mesto.map_or((29., 68.), |(x, y)| (TABLA_X[x], TABLA_Y[y]));
                    s(format!("OKRUZ_KRST{ab}_{}", BOJE[k.boja as usize]), x, y, 32., 32.);
                }
            }
            Panel::Slagalica => {
                s("OKRUZ_POCSTA2".into(), 0., 0., 518., 390.);
                s(format!("N2_POK{}", self.slika), 59., 51., 120., 120.);
                for i in 0..self.otkriveno {
                    let ime = if self.slag.0[i] == 0 { "N2_P0_00".into() } else { format!("N2_P{}_{:02}", self.slika, self.slag.0[i]) };
                    s(ime, 228. + 55. * (i % 4) as f32, 81. + 55. * (i / 4) as f32, 55., 55.);
                }
            }
            Panel::BumBam => {
                s("OKRUZ_POCSTA3".into(), 0., 0., 518., 390.);
                let ime = match self.bb_n {
                    0 => "N3_00_00".into(),
                    // posle greske ostaje poslednje postavljeno pitanje
                    k => {
                        let k = if self.bb_tacnih < 10 { k.min(self.bb_tacnih + 1) } else { 10 };
                        slika_tvrdnje(self.bb[k - 1])
                    }
                };
                s(ime, 122., 80., 250., 75.);
                for i in 0..self.bb_tacnih {
                    s(format!("UI_ICOBODOVI{}", i + 1), BODOVI[i].0, BODOVI[i].1, 34., 22.);
                }
                let w = self.sekunde.clamp(0, 60) as f32 / 60.;
                o.push(Crtez::Slika("UI_IMGSKALA".into(), PX + 40., PY + 337., 420. * w, 20., [0., 0., w, 1.]));
            }
            Panel::Pet => {
                s("OKRUZ_POCSTA5".into(), 0., 0., 518., 390.);
                if self.peto_vidljivo {
                    s(format!("N5_P{:02}", self.pitanje().kategorija), 29., 97., 458., 269.);
                }
            }
        }
    }
    fn dozvoljen_izbor_u_toku(&self, i: usize) -> bool {
        !self.dozvoljen_izbor && self.izabrano == i && self.korak == Korak::PanelPitanja && self.radi(T::Sacekaj)
    }
    pub fn trenutno_pitanje(&self) -> &Pitanje {
        self.pitanje()
    }
    /// Stanje u jednom redu, za dnevnik i automatske testove.
    pub fn opis(&self) -> String {
        let mut s = format!("nivo={} panel={:?} poeni={} prikaz={} rb={} anim={:?} sat={}", self.nivo, self.panel, self.poeni, self.prikaz, self.odgovoreno, self.anim, self.sat_radi);
        match self.panel {
            Panel::Izbor => s += &format!(" biraj={} slobodno={:?}", self.dozvoljen_izbor, (1..10).filter(|i| self.mesta[i - 1].ishod.is_none()).collect::<Vec<_>>()),
            Panel::Pitanje | Panel::Pet => s += &format!(" unos={} odgovor={} pitanje={}", self.unos_ukljucen, self.pitanje().odgovor, self.oznaka()),
            Panel::Tabla => s += &format!(" kursor={:?} tabla={:?}", self.kursor, self.tabla.p),
            Panel::Slagalica => s += &format!(" otkljucana={} plocice={:?}", self.slag_otkljucana, self.slag.0),
            Panel::BumBam => s += &format!(" pitanje={:?}", self.bb.get(self.bb_n.wrapping_sub(1))),
            Panel::Nema => {}
        }
        s
    }
    /// Lista najboljih stoji preko table i prima klikove i tastere dok se ne zatvori.
    pub fn lista_otvorena(&self) -> bool {
        self.lista.is_some()
    }
    pub fn sakriven_prozor(&self) -> bool {
        self.prozor.is_none()
    }
}

/// Meka senka ispod dela interfejsa isecenog iz originalne pozadine.
fn senka(v: &mut Vec<Crtez>, ime: &str, (x, y, w, h): ploca::Polje) {
    let r = 52.0 / 3.0;
    v.push(Crtez::Slika(format!("{ime}S"), x - r, y - r, w + 2.0 * r, h + 2.0 * r, CELA));
}
fn deli(v: &mut Vec<Crtez>, ime: &str, p: ploca::Polje) {
    senka(v, ime, p);
    v.push(Crtez::Slika(ime.into(), p.0, p.1, p.2, p.3, CELA));
}

/// Koju zavrsnu rec voditelj kaze. Original je dvaput proveravao isti uslov, pa se K099
/// ("oborio si sopstveni rekord, odlicno!") nikad nije cula. Ovde ima svoje mesto.
pub fn zavrsna_rec(poeni: i32, rekord: bool) -> u8 {
    match poeni {
        ..61 if rekord => 0x61,
        ..31 => 0x5f,
        ..61 => 0x60,
        ..101 if rekord => 0x63,
        ..101 => 0x62,
        // TODO(human): da li rekord iznad 100 poena zasluzuje K099 umesto obicne pohvale K100?
        _ => 0x64,
    }
}
