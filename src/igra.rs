//! Tok igre kao masina stanja u virtuelnom vremenu. Ne zna za ekran, zvucnu kartu ni sistemski sat:
//! `napred(dt)` pomera vreme, `dogadjaji` govore sta treba pustiti, a `scena()` sta treba nacrtati.
use crate::mini::{self, Ishod, Mini};
use crate::pravila::*;
use std::collections::{HashMap, HashSet};

/// Trajanja u sekundama; brojevi animacija su isti kao u originalu (K001..K122).
#[derive(Default)]
pub struct Katalog {
    pub anim: HashMap<u8, Vec<f64>>,
    pub zvuk: HashMap<String, f64>,
    pub uvod: [f64; 2],
    /// (kategorija, broj, tacno) za BumBam
    pub bumbam: Vec<(u8, u8, bool)>,
    /// koliko slika postoji za slagalicu
    pub mozaika: usize,
}

impl Katalog {
    /// Trajanja cita iz zaglavlja zvukova; snimci voditelja imaju istoimen zvuk iste duzine.
    pub fn ucitaj(podaci: &std::path::Path) -> std::io::Result<Self> {
        use std::io::Read;
        let mut k = Katalog::default();
        let mut klipovi = vec![];
        for f in std::fs::read_dir(podaci.join("zvuk"))? {
            let f = f?.path();
            let ime = f.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let mut z = [0u8; 12];
            if f.extension().is_none_or(|e| e != "kla") || std::fs::File::open(&f)?.read_exact(&mut z).is_err() {
                continue;
            }
            let u = |i: usize| u32::from_le_bytes([z[i], z[i + 1], z[i + 2], z[i + 3]]) as f64;
            let traje = u(8) / u(4).max(1.0);
            match (ime.as_str(), ime.strip_prefix('K').and_then(|i| i.split_once('_'))) {
                ("KMINTRO", _) => k.uvod[0] = traje,
                ("DTVINTRO", _) => k.uvod[1] = traje,
                (_, Some((b, v))) => klipovi.extend(b.parse::<u8>().ok().zip(v.parse::<u8>().ok()).map(|(b, v)| (b, v, traje))),
                _ => {
                    k.zvuk.insert(ime, traje);
                }
            }
        }
        klipovi.sort_by_key(|x| (x.0, x.1));
        klipovi.iter().for_each(|x| k.anim.entry(x.0).or_default().push(x.2));
        for f in std::fs::read_dir(podaci.join("img"))? {
            let ime = f?.file_name().to_string_lossy().to_string();
            let d: Vec<u8> = ime.trim_end_matches(".png").split('_').skip(1).filter_map(|x| x.parse().ok()).collect();
            if ime.starts_with("N3_") && d.len() == 3 {
                k.bumbam.push((d[0], d[1], d[2] == 1));
            }
            k.mozaika += ime.starts_with("N2_POK") as usize;
        }
        k.bumbam.sort();
        Ok(k)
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
    Sacuvaj,
    /// promenjen prikaz ili rekord u mini igri
    Podesavanja,
    /// mini igra je otvorena: zvuk glavne igre stoji dok se ne zatvori
    Pauza(bool),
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
    Slovo(char),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Crtez {
    /// ime, x, y, sirina, visina i deo slike (0..1) koji se vidi
    Slika(String, f32, f32, f32, f32, [f32; 4]),
    Boja([u8; 3], f32, f32, f32, f32),
    /// tekst, x, y, visina, boja, uspravan font, centriran u sirini
    Tekst(String, f32, f32, f32, [u8; 3], bool, f32),
    Snimak(f32, f32, f32, f32),
    /// zatamnjenje celog ekrana 0..1
    Mrak(f32),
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
    Mini,
    Prikaz,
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
}
impl Istorija {
    pub fn citaj(t: &str) -> Self {
        let mut i = Istorija::default();
        for l in t.lines() {
            let v: Vec<i64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            match (l.split_whitespace().next(), v.len()) {
                (Some("partija"), 6) => i.partije.push(std::array::from_fn(|k| v[k].clamp(0, 999) as i32)),
                (Some("dan"), 1) => i.dan = v[0],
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
        s
    }
}

pub struct Igra {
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
    pub nacin: Nacin,
    pub mini: Mini,
    pub mini_otvoren: bool,
    mini_gresaka: u32,
    najava_traje: bool,
}

const NIKAD: f64 = f64::INFINITY;
/// Gornji levi ugao sredisnjeg panela.
const PX: f32 = 222.0;
const PY: f32 = 139.0;
const IZBOR_X: [f32; 3] = [56.0, 196.0, 340.0];
const IZBOR_Y: [f32; 3] = [53.0, 165.0, 269.0];
const TABLA_X: [f32; 5] = [101.0, 173.0, 245.0, 315.0, 381.0];
const TABLA_Y: [f32; 5] = [68.0, 125.0, 180.0, 236.0, 292.0];
const BODOVI: [(f32, f32); 10] = [(28., 179.), (48., 250.), (99., 206.), (129., 263.), (190., 224.), (247., 262.), (300., 223.), (360., 256.), (405., 208.), (459., 247.)];
/// Koliko uzvika KF_DA_n i KF_NE_n postoji u data/zvuk.
const UZVIKA_DA: usize = 7;
const UZVIKA_NE: usize = 4;
/// Sredine slicica pet nivoa u sirokom prikazu, rasporedjene duz celog glavnog prozora.
const IKONA_K: f32 = 1.02;
const SIROKE_IKONE: [f32; 5] = [469., 592., 715., 838., 961.];
const BB_POENI: [i32; 10] = [1, 3, 6, 10, 15, 21, 28, 36, 45, 55];
const CELA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

impl Igra {
    pub fn nova(kat: Katalog, pitanja: Vec<Pitanje>, ist: Istorija, danas: i64, seme: u64) -> Self {
        Igra {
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
            vidjena: HashSet::new(),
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
            nacin: Nacin::Original,
            mini: Mini::default(),
            mini_otvoren: false,
            mini_gresaka: 0,
            najava_traje: false,
        }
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

    /// Pomera vreme i okida sve sto je na redu, tacnim redosledom.
    pub fn napred(&mut self, dt: f64) {
        if self.mini_otvoren {
            return; // glavna igra stoji dok se igra mini igra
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
                self.slag = Slagalica::nova(self.r.br(5));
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
            sva.iter().for_each(|i| {
                self.vidjena.remove(i);
            });
            nova = sva;
        }
        let i = nova[self.r.br(nova.len())];
        self.vidjena.insert(i);
        i
    }
    /// Pocetak 1. i 4. nivoa: nova podela pitanja i prazna tabla.
    fn pripremi_nivo(&mut self) {
        let p = podeli(&mut self.r);
        self.mesta = p.iter().map(|p| Mesto { polje: *p, pitanje: self.izvuci(self.nivo, Some(p.kategorija)), ishod: None }).collect();
        self.tabla = Tabla::default();
        self.klikeri = [0; 7];
        self.kursor = None;
        self.nad = None;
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
    fn kraj_govora(&mut self) {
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
        if self.panel == Panel::BumBam {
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
                return self.cekaj(Korak::BiranjePitanja, 0.5);
            }
            let s = if self.nivo == 1 { self.poeni } else { self.poeni - self.zbir[2] };
            let m = self.mnozilac();
            let a = [6, 15, 25, 36].iter().filter(|g| s >= m * **g).count() as u8;
            self.kom = 0;
            return self.voditelj(0x36 + a, true);
        };
        self.klikeri[b] -= 1;
        self.kursor = Some(Kursor { mesto: None, boja: b as u8 });
        if b as u8 == PROVIDAN {
            self.cilj = self.tabla.cilj_providnog(&mut self.r).unwrap_or((0, 0));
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
        if self.nacin != Nacin::Siroko {
            return (1.0, 0.0, 0.0);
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
    /// Tacka na ekranu -> koordinate originala za taj deo.
    fn u_delu(&self, d: Deo, x: f32, y: f32) -> (f32, f32) {
        let (k, a, b) = self.deo(d);
        ((x - a) / k, (y - b) / k)
    }
    /// Gornji levi ugao slicice dugmeta (34x34), u koordinatama svog dela.
    fn mesto_dugmeta(&self, d: Dugme) -> (f32, f32) {
        Self::mesto(d, self.nacin == Nacin::Siroko)
    }
    /// Gde se u trenutnom prikazu nalazi tacka originalnog rasporeda (koristi je i robot iz testova).
    pub fn na_ekranu(&self, x: f32, y: f32) -> (f32, f32) {
        if self.nacin != Nacin::Siroko {
            return (x, y);
        }
        let d = [Dugme::Ponovo, Dugme::Kraj, Dugme::Abaut, Dugme::Nagrada, Dugme::Mini, Dugme::Prikaz].into_iter().find(|d| {
            let (a, b) = Self::mesto(*d, false);
            (a..a + 34.0).contains(&x) && (b..b + 34.0).contains(&y)
        });
        let (x, y) = d.map_or((x, y), |d| {
            let (a, b) = (Self::mesto(d, false), Self::mesto(d, true));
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
            Dugme::Kraj => if s { (755., 128.) } else { (758., 10.) },
            Dugme::Ponovo => if s { (755., 202.) } else { (753., 143.) },
            Dugme::Mini => if s { (755., 276.) } else { (755., 224.) },
            Dugme::Nagrada => if s { (755., 350.) } else { (755., 307.) },
            Dugme::Prikaz => if s { (755., 424.) } else { (755., 397.) },
            Dugme::Abaut => if s { (755., 498.) } else { (738., 506.) },
        }
    }
    fn dugme_na(&self, x: f32, y: f32) -> Option<Dugme> {
        let u = |(x, y): (f32, f32), a: f32, b: f32, w: f32, h: f32| x >= a && x < a + w && y >= b && y < b + h;
        let g = self.u_delu(Deo::Glavni, x, y);
        if self.prozor == Some(Prozor::Rezultati) && u(g, PX + 275.0, PY + 312.0, 200.0, 41.0) {
            return Some(Dugme::Mejl);
        }
        let v = self.u_delu(Deo::Voditelj, x, y);
        [Dugme::Ponovo, Dugme::Kraj, Dugme::Abaut, Dugme::Nagrada, Dugme::Mini, Dugme::Prikaz, Dugme::Vodic, Dugme::Potvrdi]
            .into_iter()
            .find(|d| {
                let (a, b) = self.mesto_dugmeta(*d);
                match d {
                    Dugme::Vodic => u(v, a - 1., b - 1., 16., 16.),
                    Dugme::Potvrdi => u(g, a - 2., b - 3., 38., 40.),
                    _ => u(g, a - 1., b - 2., 37., 38.),
                }
            })
            .filter(|d| match d {
                Dugme::Ponovo => self.nivo > 0,
                Dugme::Potvrdi => self.unos_ukljucen && !self.unos.trim().is_empty(),
                _ => true,
            })
    }
    /// Menja prikaz: original, razvuceno, novi siroki raspored.
    pub fn sledeci_prikaz(&mut self) {
        self.nacin = self.nacin.sledeci();
        self.dugme = None;
        self.pritisnuto = None;
        self.nad = None;
        self.javi(Dogadjaj::Podesavanja);
        if self.voditelj_dokon() || self.mini_otvoren {
            self.najava(["E_1", "E_2", "E_3"][self.nacin as usize]);
        }
    }
    /// Otvara ili zatvara izbor mini igara; glavna igra za to vreme stoji.
    pub fn mini_prozor(&mut self, da: bool) {
        if self.izlazi || self.uvod > 0 || da == self.mini_otvoren {
            return;
        }
        self.mini_otvoren = da;
        self.mini.igra = None;
        self.prozor = None;
        self.iskljuci(T::Najava);
        self.javi(Dogadjaj::Pauza(da));
        if da {
            self.najava("M_UVOD");
        } else {
            self.stani_najavu();
        }
    }
    /// Uputstvo koje se cuje samo kao glas u pozadini, bez snimka voditelja.
    fn najava(&mut self, ime: &str) {
        self.najava_traje = true;
        self.javi(Dogadjaj::Najava(ime.into()));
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
    /// Klik ili taster u mini igri; ulazak u igru cita njena pravila, a povratak na izbor prekida citanje.
    fn u_mini(&mut self, pre: Option<usize>, i: Ishod) {
        self.ishod_mini(i);
        match self.mini.igra {
            Some(n) if pre != Some(n) => self.najava(&format!("M_{:02}", mini::OZNAKA[n])),
            None if pre.is_some() => self.stani_najavu(),
            _ => {}
        }
    }
    fn ishod_mini(&mut self, i: Ishod) {
        match i {
            Ishod::Nista => {}
            Ishod::Potez => {
                self.mini_gresaka = 0;
                self.efekat(5);
            }
            Ishod::Izbor => self.efekat(4),
            Ishod::NeMoze => {
                self.efekat(8);
                self.mini_gresaka += 1;
                // voditelj se javi tek na svaki treci uzastopni promasaj, kao sto ni u kvizu ne prica stalno
                if self.mini_gresaka % 3 == 0 {
                    self.uzvik("NE", UZVIKA_NE);
                }
            }
            Ishod::Reseno => {
                self.efekat(5);
                self.efekat(9);
                self.uzvik("DA", UZVIKA_DA);
                self.javi(Dogadjaj::Podesavanja);
            }
            Ishod::Zatvori => self.mini_prozor(false),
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
    /// Da li na tom mestu ima nesto za klik (za oblik strelice misa).
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        if self.izlazi || self.uvod > 0 {
            return false;
        }
        if self.mini_otvoren && self.dugme_na(x, y).is_none() {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            return self.mini.klikabilno(a - PX, b - PY);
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
        if self.mini_otvoren {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            if self.mini.mis(a - PX, b - PY) {
                self.efekat(0);
            }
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
            Dugme::Mini | Dugme::Prikaz => {
                if self.voditelj_dokon() && !self.mini_otvoren {
                    self.najava(if d == Dugme::Mini { "D_MINI" } else { "D_PRIKAZ" });
                }
                return;
            }
            Dugme::Potvrdi | Dugme::Mejl => return,
        };
        // dok se pitanje cita voditelj cuti
        if !self.radi(T::Govor) {
            self.voditelj(a, false);
        }
    }
    pub fn pritisak(&mut self, x: f32, y: f32) {
        if self.izlazi {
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
            Some(Dugme::Abaut) if self.voditelj_dokon() && !self.mini_otvoren => return self.voditelj(0x70, true),
            Some(_) => return,
            None => {}
        }
        if self.mini_otvoren {
            let (a, b) = self.u_delu(Deo::Glavni, x, y);
            let pre = self.mini.igra;
            let i = self.mini.klik(a - PX, b - PY);
            return self.u_mini(pre, i);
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
        if self.izlazi || self.uvod > 0 {
            return;
        }
        let Some(p) = self.pritisnuto.take() else { return };
        if self.dugme_na(x, y) != Some(p) {
            return;
        }
        if self.mini_otvoren && !matches!(p, Dugme::Prikaz | Dugme::Vodic) {
            self.mini_prozor(false);
            if p == Dugme::Mini {
                return;
            }
        }
        match p {
            Dugme::Mini => self.mini_prozor(true),
            Dugme::Prikaz => self.sledeci_prikaz(),
            Dugme::Kraj => self.izadji(),
            Dugme::Ponovo => self.ponovo(),
            Dugme::Nagrada => self.prozor = Some(Prozor::Rezultati),
            Dugme::Mejl => self.prozor = Some(Prozor::Mejl),
            Dugme::Abaut => self.prozor = Some(Prozor::Abaut),
            Dugme::Vodic => {
                if self.voditelj_dokon() && !self.mini_otvoren {
                    self.voditelj(0x73, true);
                }
            }
            Dugme::Potvrdi => self.potvrdi(),
        }
    }
    fn ponovo(&mut self) {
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
        self.mini_prozor(false);
        if !self.izlazi {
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
        if self.mini_otvoren {
            let pre = self.mini.igra;
            let i = self.mini.taster(k);
            return self.u_mini(pre, i);
        }
        if k == Taster::Izlaz {
            // Esc prvo zatvara otvoren prozorcic, pa tek onda igru
            return if self.prozor.take().is_none() { self.izadji() };
        }
        let smer = match k {
            Taster::Levo => Some((-1, 0)),
            Taster::Desno => Some((1, 0)),
            Taster::Gore => Some((0, -1)),
            Taster::Dole => Some((0, 1)),
            _ => None,
        };
        if self.unos_ukljucen {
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
        match self.panel {
            Panel::Tabla if self.stavlja() => match (smer, k) {
                (Some((x, y)), _) => self.pomeri_kursor(x, y),
                (_, Taster::Potvrda | Taster::Razmak) => self.spusti(),
                _ => {}
            },
            // strelica gura plocicu u prazno polje
            Panel::Slagalica if self.slag_otkljucana => {
                if let Some((dx, dy)) = smer {
                    let p = self.slag.prazno() as i32;
                    let (x, y) = (p % 4 - dx, p / 4 - dy);
                    if (0..4).contains(&x) && (0..4).contains(&y) {
                        self.plocica((y * 4 + x) as usize);
                    }
                }
            }
            Panel::BumBam if self.sat_radi => match k {
                Taster::Levo | Taster::Slovo('d' | 'D') => self.odgovori_bumbam(true),
                Taster::Desno | Taster::Slovo('n' | 'N') => self.odgovori_bumbam(false),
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
        let (k, a, b) = self.deo(d);
        for c in o {
            match c {
                Crtez::Slika(_, x, y, w, h, _) => {
                    (*x, *y) = (*x * k + a, *y * k + b);
                    // negativna velicina znaci prirodna velicina slike
                    if *w > 0.0 {
                        (*w, *h) = (*w * k, *h * k);
                    }
                }
                Crtez::Boja(_, x, y, w, h) | Crtez::Snimak(x, y, w, h) => (*x, *y, *w, *h) = (*x * k + a, *y * k + b, *w * k, *h * k),
                Crtez::Tekst(_, x, y, v, _, _, w) => (*x, *y, *v, *w) = (*x * k + a, *y * k + b, *v * k, *w * k),
                Crtez::Mrak(_) => {}
            }
        }
    }
    /// Sve sto se vidi, od dna ka vrhu, u koordinatama platna (`Nacin::platno`).
    pub fn scena(&self) -> Vec<Crtez> {
        let (sirina, visina) = self.nacin.platno();
        if self.uvod > 0 {
            return vec![Crtez::Boja([0, 0, 0], 0., 0., sirina, visina), Crtez::Snimak((sirina - 800.) / 2., 0., 800., 600.)];
        }
        let slika = |ime: &str, x: f32, y: f32, w: f32, h: f32| Crtez::Slika(ime.into(), x, y, w, h, CELA);
        let siroko = self.nacin == Nacin::Siroko;
        let mut o = vec![slika(if siroko { "UI_SIROKO" } else { "UI_IMGPOZADINA" }, 0., 0., sirina, visina)];
        let mut deo = |d: Deo, mut v: Vec<Crtez>| {
            self.smesti(&mut v, d);
            o.append(&mut v);
        };

        let mut v = vec![slika("UI_IMGBRPODLOGA", 43., 165., 126., 50.)];
        for (i, d) in [100, 10, 1].iter().enumerate() {
            let c = (self.prikaz / d % 10) as f32;
            v.push(Crtez::Slika("CIFRE".into(), 43. + 42. * i as f32, 165., 42., 50., [c / 10., 0., (c + 1.) / 10., 1.]));
        }
        deo(Deo::Bodovi, v);
        if let Some(i) = self.ikona_nivoa() {
            let n = i as usize - 1;
            let x = if siroko { SIROKE_IKONE[n] / IKONA_K - 45. } else { [260., 351., 440., 530., 620.][n] };
            deo(Deo::Ikone, vec![slika(&format!("UI_{}{i}", if siroko { "SIRINIVO" } else { "ICONIVO" }), x, 22., 90., 80.)]);
        }
        let mut v = vec![Crtez::Snimak(26., 260., 160., 128.)];
        if self.dugme == Some(Dugme::Vodic) && self.pritisnuto == self.dugme {
            v.push(slika("UI_ICOSPIKOFF", 162., 396., 14., 14.));
        }
        deo(Deo::Voditelj, v);
        let sek = self.sekunde.max(0);
        deo(Deo::Sat, vec![Crtez::Boja([0, 0, 0], 61., 479., 95., 36.), Crtez::Tekst(format!("{:02}:{:02}", sek / 60, sek % 60), 61., 480., 31., [255, 0, 0], false, 95.)]);

        let mut v = vec![];
        if !siroko {
            v.push(slika("UI_IMGABDUGME", 726., 500., 57., 47.));
            // dva nova dugmeta: u sirokoj pozadini su vec nacrtana
            for (d, ime) in [(Dugme::Mini, "UI_DUGMEMINI"), (Dugme::Prikaz, "UI_DUGMEPRIKAZ")] {
                let (x, y) = self.mesto_dugmeta(d);
                v.push(slika(ime, x - 5., y - 6., 44., 46.));
            }
        }
        if self.kom_sada() > 0 {
            // u sirokom prikazu bi natpis presao preko okvira, pa je malo uzi
            let k = if siroko { 0.93 } else { 1.0 };
            v.push(Crtez::Slika(format!("KOMENT_K{:02}", self.kom_sada()), 491., 544., 200. * k, 40., CELA));
        }
        if let Some(d) = self.dugme {
            let b = 1 + (self.pritisnuto == Some(d)) as u8;
            let ime = match d {
                Dugme::Ponovo => "PONOVO",
                Dugme::Kraj => "KRAJ",
                Dugme::Abaut => "ABAUT",
                Dugme::Nagrada => "NAGRADA",
                Dugme::Potvrdi => "POTVRDI",
                Dugme::Mini => "MINI",
                Dugme::Prikaz => "PRIKAZ",
                Dugme::Vodic | Dugme::Mejl => "",
            };
            if !ime.is_empty() {
                let (x, y) = self.mesto_dugmeta(d);
                v.push(slika(&format!("UI_ICO{ime}{b}"), x, y, 34., 34.));
            }
        }
        v.push(Crtez::Boja([255, 212, 254], 290., 550., 175., 22.));
        let kursor = if self.unos_ukljucen && self.t % 1.0 < 0.55 { "|" } else { "" };
        let boja = if self.unos_ukljucen { [0, 0, 0] } else { [110, 100, 110] };
        v.push(Crtez::Tekst(format!("{}{kursor}", self.unos), 290., 548., 17., boja, true, 0.));
        self.crtaj_panel(&mut v);
        if let Some(p) = self.prozor {
            v.push(slika(["OKRUZ_NAGRADA", "OKRUZ_MAILNAGR", "OKRUZ_ABAUT"][p as usize], PX, PY, 518., 390.));
            if p == Prozor::Rezultati {
                for (j, z) in self.ist.partije.iter().enumerate() {
                    for (i, x) in [385., 72., 133., 192., 254., 312.].iter().enumerate() {
                        v.push(Crtez::Tekst(format!("{:>3}", z[i]), PX + x, PY + 92. + 40. * j as f32, 21., [235, 0, 0], false, 43.));
                    }
                }
                if self.dugme == Some(Dugme::Mejl) && self.pritisnuto == self.dugme {
                    v.push(slika("UI_ICOMAIL", PX + 275., PY + 303., 200., 65.));
                }
            }
        }
        if self.mini_otvoren {
            self.mini.scena(&mut v, PX, PY);
        }
        deo(Deo::Glavni, v);
        if siroko {
            // u uglu slika glavnog prozora ostao je komad starog dugmeta: preko njega ide cista pozadina
            let (x, y, w, h) = (985., 488., 18., 36.);
            o.push(Crtez::Slika("UI_SIROKO".into(), x, y, w, h, [x / sirina, y / visina, (x + w) / sirina, (y + h) / visina]));
        }
        if self.izlazi {
            o.push(Crtez::Mrak((1.0 - (self.tajmer[T::Izlaz as usize].min(self.t + 1.2) - self.t) / 1.0).clamp(0., 1.) as f32));
        }
        o
    }
    fn kom_sada(&self) -> u8 {
        match self.dugme {
            Some(Dugme::Mini) => 23,
            Some(Dugme::Prikaz) => 24 + self.nacin as u8,
            _ if self.mini_otvoren => if self.mini.igra.is_none() { 27 } else if self.mini.reseno { 29 } else { 28 },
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
                        let (a, b, t) = self.bb[k - 1];
                        format!("N3_{a:02}_{b:02}_{}", t as u8)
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
    pub fn sakriven_prozor(&self) -> bool {
        self.prozor.is_none()
    }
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
