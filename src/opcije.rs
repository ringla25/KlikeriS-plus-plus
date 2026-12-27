//! Podesavanja igre i njihova tabla. Bez SDL-a: glavna petlja ih samo primenjuje.
use crate::crt::VRSTA;
use crate::igra::{Crtez, Nacin, Taster};
use crate::boje::{Boje, FILTERI};
use crate::ploca::{self, dugme, naslov, natpis, Mesto, CELA, CRV, LJUB};

#[derive(Clone, Debug, PartialEq)]
pub struct Opcije {
    pub prikaz: Nacin,
    pub ceo_ekran: bool,
    /// slika starog televizora: 0 iskljuceno, a ostale vrste su u crt.rs
    pub crt: u8,
    /// 0 originalne slike i snimci iz 2002, 1 izostrene, 2 uvecane AI modelom
    pub grafika: u8,
    /// glas, efekti i muzika, od 0 do 10
    pub jacine: [u8; 3],
    pub preskoci: bool,
    pub obrnute_strelice: bool,
    pub spice: bool,
    /// u TV rezimu koristi sistemsku Android TV tastaturu umesto ugradjene ekran-tastature
    pub sistemska_tastatura: bool,
    /// tabla preko cele visine ekrana: za televizor i telefon, gde se gleda izdaleka ili iz ruke
    pub krupno: bool,
    /// polozaj telefona: 0 kako ga drzis, 1 polozeno, 2 uspravno, 3 kako je podeseno u telefonu
    pub polozaj: u8,
    pub vsync: bool,
    /// redni broj u `GRANICE`
    pub granica: u8,
    /// koliko procenata ekrana ostaje prazno uz ivicu, za televizore koji seku sliku
    pub rub: u8,
    /// filter i boje, vidi boje.rs
    pub filter: u8,
    pub boje: [i8; 3],
    /// 0 iskljuceno, 1 linije, 2 zatamnjene ivice, 3 oboje
    pub ekran: u8,
    pub animacije: bool,
    pub cestice: bool,
    pub otkucaj: bool,
    pub broj_slika: bool,
    pub vibracija: bool,
    /// traka koja kaze sta koje dugme na daljinskom ili dzojstiku radi
    pub uputstva: bool,
    /// nova pitanja cita glas napravljen na racunaru, iz verzije 1.1.0
    pub ai_glas: bool,
    /// ima li tih snimaka u ovoj instalaciji; ne upisuje se
    pub ima_ai_glas: bool,
    /// igra se na telefonu; ne upisuje se
    pub telefon: bool,
    /// pocetne vrednosti su nov, krupan izgled umesto onog iz 2002; ne upisuje se
    pub nov_izgled: bool,
    /// da li je igra u TV rezimu (prikazuje opciju za tastaturu); ne upisuje se
    pub tv_rezim: bool,
    /// najveci izbor kvaliteta koji ova instalacija ima; ne upisuje se
    pub grafika_do: u8,
    /// jacina muzike pre nego sto je korisnik promeni: u originalu je nije bilo
    pub muzika_na_pocetku: u8,
}
impl Default for Opcije {
    fn default() -> Self {
        Opcije {
            prikaz: Nacin::Original,
            ceo_ekran: true,
            crt: 1,
            grafika: 2,
            jacine: [10, 10, 4],
            preskoci: false,
            obrnute_strelice: false,
            spice: true,
            sistemska_tastatura: false,
            krupno: false,
            polozaj: 0,
            vsync: true,
            granica: 0,
            rub: 0,
            filter: 0,
            boje: [0; 3],
            ekran: 0,
            animacije: true,
            cestice: true,
            otkucaj: true,
            broj_slika: false,
            vibracija: true,
            uputstva: true,
            ai_glas: true,
            ima_ai_glas: false,
            telefon: false,
            nov_izgled: false,
            tv_rezim: false,
            grafika_do: 2,
            muzika_na_pocetku: 4,
        }
    }
}
impl Opcije {
    pub fn za(grafika_do: u8, muzika: u8) -> Opcije {
        Opcije { grafika_do, muzika_na_pocetku: muzika, jacine: [10, 10, muzika], ..Opcije::default() }
    }
    /// Sve na pocetno, a ono sto zavisi od uredjaja ostaje.
    pub fn pocetne(&self) -> Opcije {
        Opcije { ima_ai_glas: self.ima_ai_glas, tv_rezim: self.tv_rezim, telefon: self.telefon, ..Opcije::za(self.grafika_do, self.muzika_na_pocetku) }.sa_novim_izgledom(self.nov_izgled)
    }
    pub fn sa_novim_izgledom(mut self, da: bool) -> Opcije {
        self.nov_izgled = da;
        if da {
            (self.prikaz, self.krupno, self.sistemska_tastatura) = (Nacin::Siroko, true, self.telefon && !self.tv_rezim);
        }
        self
    }
    pub fn boje(&self) -> Boje {
        Boje::za(self.filter, self.boje[0], self.boje[1], self.boje[2])
    }
    pub fn slika_u_sekundi(&self) -> u32 {
        GRANICE[self.granica as usize]
    }
}
pub const GRANICE: [u32; 5] = [0, 30, 60, 120, 144];
/// Stalni brojevi redova: po njima se prepoznaju i precice na tastaturi.
const NAZIVI: [&str; 24] = [
    "Izgled slike",
    "Ceo ekran",
    "Slika starog televizora",
    "Kvalitet slika",
    "Jačina glasa",
    "Jačina efekata",
    "Jačina muzike",
    "Dugme Preskoči",
    "Obrnute strelice",
    "Uvodne špice",
    "Tastatura",
    "Veličina prikaza",
    "Položaj ekrana",
    "Vertikalna sinhronizacija",
    "Najviše slika u sekundi",
    "Prazna ivica ekrana",
    "Filter",
    "Osvetljenost",
    "Kontrast",
    "Zasićenost boja",
    "Efekat preko slike",
    "Animacije i prelazi",
    "Konfete i iskre",
    "Otkucaji pred kraj vremena",
];
/// jos dva reda, u kartici Igra
const VIBRACIJA: usize = 24;
const BROJ_SLIKA: usize = 25;
const UPUTSTVA: usize = 26;
pub const AI_GLAS: usize = 27;
pub const KARTICE: [&str; 4] = ["Slika", "Efekti", "Zvuk", "Igra"];
const PRIKAZI: [&str; 3] = ["Original 4:3", "Razvučeno", "Široko"];
const CRT: [&str; VRSTA as usize] = ["Isključeno", "Blago", "Trinitron", "Stari televizor", "Studijski monitor", "Loša antena", "VHS kaseta"];
const Y0: f32 = 98.0;
const VX: f32 = 290.0;
const VW: f32 = 186.0;
/// klizac: 10 podeoka
const KX: f32 = 300.0;
const KW: f32 = 164.0;
const POCETNA: (f32, f32, f32, f32) = (46., 318., 170., 29.);
const ZATVORI: (f32, f32, f32, f32) = (380., 318., 96., 29.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Promena {
    Nista,
    /// broj reda koji je promenjen
    Red(usize),
    Sve,
    Zatvori,
    /// druga kartica: nista se ne pamti
    Kartica,
}
/// `red` je mesto u otvorenoj kartici; posle poslednjeg su "Vrati pocetno" i "Zatvori", a None su same kartice.
#[derive(Default)]
pub struct Tabla {
    pub red: Option<usize>,
    pub kartica: usize,
    vuce: Option<usize>,
}
fn u((a, b, w, h): (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}
fn mesto_kartice(i: usize) -> (f32, f32, f32, f32) {
    (46.0 + 108.7 * i as f32, 62.0, 104.0, 28.0)
}
fn korak(n: usize) -> f32 {
    (214.0 / n as f32).min(30.0)
}
/// Koji redovi postoje u kartici na ovom uredjaju.
pub fn redovi(o: &Opcije, kartica: usize) -> Vec<usize> {
    let svi: &[usize] = match kartica {
        0 => &[12, 0, 11, 1, 3, 13, 14, 15],
        1 => &[2, 16, 17, 18, 19, 20, 21, 22],
        2 => &[4, 5, 6, AI_GLAS, 23],
        _ => &[7, 8, 9, 10, UPUTSTVA, VIBRACIJA, BROJ_SLIKA],
    };
    svi.iter()
        .copied()
        .filter(|r| match r {
            1 => !o.tv_rezim,
            11 => o.prikaz == Nacin::Siroko,
            12 => o.telefon && !o.tv_rezim,
            10 => o.tv_rezim || o.telefon,
            &AI_GLAS => o.ima_ai_glas,
            _ => true,
        })
        .collect()
}
/// Kartica i sredina dugmeta datog reda, za testove.
#[doc(hidden)]
pub fn mesto_reda(o: &Opcije, red: usize) -> Option<(usize, f32)> {
    (0..KARTICE.len()).find_map(|k| {
        let r = redovi(o, k);
        r.iter().position(|x| *x == red).map(|i| (k, Y0 + korak(r.len()) * (i as f32 + 0.5)))
    })
}
#[doc(hidden)]
pub fn sredina_kartice(i: usize) -> (f32, f32) {
    let p = mesto_kartice(i);
    (p.0 + p.2 / 2.0, p.1 + p.3 / 2.0)
}
fn klizac(red: usize) -> bool {
    matches!(red, 4..=6 | 17..=19)
}
impl Opcije {
    pub fn citaj(&mut self, kljuc: &str, v: &str) {
        let da = v == "1";
        let jacina = |j: &mut u8| {
            if let Ok(n) = v.parse::<u8>() {
                *j = n.min(10);
            }
        };
        let broj = |n: &mut u8, najvise: usize| *n = v.parse().unwrap_or(*n).min(najvise as u8);
        let boja = |b: &mut i8| *b = v.parse().unwrap_or(*b).clamp(-5, 5);
        match kljuc {
            "prikaz" => self.prikaz = Nacin::iz(v).unwrap_or_default(),
            "ceo_ekran" => self.ceo_ekran = da,
            "crt" => self.crt = v.parse().unwrap_or(1).min(VRSTA - 1),
            "grafika" => self.grafika = v.parse().unwrap_or(2).min(2),
            "glas" => jacina(&mut self.jacine[0]),
            "efekti" => jacina(&mut self.jacine[1]),
            "muzika" => jacina(&mut self.jacine[2]),
            "preskoci" => self.preskoci = da,
            "obrnute_strelice" => self.obrnute_strelice = da,
            "spice" => self.spice = da,
            "sistemska_tastatura" => self.sistemska_tastatura = da,
            "krupno" => self.krupno = da,
            "polozaj" => broj(&mut self.polozaj, 3),
            "vsync" => self.vsync = da,
            "granica" => broj(&mut self.granica, GRANICE.len() - 1),
            "rub" => broj(&mut self.rub, 6),
            "filter" => broj(&mut self.filter, FILTERI.len() - 1),
            "osvetljenost" => boja(&mut self.boje[0]),
            "kontrast" => boja(&mut self.boje[1]),
            "zasicenost" => boja(&mut self.boje[2]),
            "ekran" => broj(&mut self.ekran, 3),
            "animacije" => self.animacije = da,
            "cestice" => self.cestice = da,
            "otkucaj" => self.otkucaj = da,
            "broj_slika" => self.broj_slika = da,
            "vibracija" => self.vibracija = da,
            "uputstva" => self.uputstva = da,
            "ai_glas" => self.ai_glas = da,
            _ => {}
        }
    }
    pub fn pisi(&self) -> String {
        let [g, e, m] = self.jacine;
        let [o, k, z] = self.boje;
        let b = |v: bool| (v as u8).to_string();
        [
            ("prikaz", self.prikaz.ime().to_string()),
            ("ceo_ekran", b(self.ceo_ekran)),
            ("crt", self.crt.to_string()),
            ("grafika", self.grafika.to_string()),
            ("glas", g.to_string()),
            ("efekti", e.to_string()),
            ("muzika", m.to_string()),
            ("preskoci", b(self.preskoci)),
            ("obrnute_strelice", b(self.obrnute_strelice)),
            ("spice", b(self.spice)),
            ("sistemska_tastatura", b(self.sistemska_tastatura)),
            ("krupno", b(self.krupno)),
            ("polozaj", self.polozaj.to_string()),
            ("vsync", b(self.vsync)),
            ("granica", self.granica.to_string()),
            ("rub", self.rub.to_string()),
            ("filter", self.filter.to_string()),
            ("osvetljenost", o.to_string()),
            ("kontrast", k.to_string()),
            ("zasicenost", z.to_string()),
            ("ekran", self.ekran.to_string()),
            ("animacije", b(self.animacije)),
            ("cestice", b(self.cestice)),
            ("otkucaj", b(self.otkucaj)),
            ("broj_slika", b(self.broj_slika)),
            ("vibracija", b(self.vibracija)),
            ("uputstva", b(self.uputstva)),
            ("ai_glas", b(self.ai_glas)),
        ]
        .iter()
        .map(|(k, v)| format!("{k} {v}\n"))
        .collect()
    }
    pub fn pomeri(&mut self, red: usize, smer: i32) -> Promena {
        let krug = |v: &mut u8, n: usize| *v = (*v as i32 + smer).rem_euclid(n as i32) as u8;
        match red {
            0 => self.prikaz = if smer > 0 { self.prikaz.sledeci() } else { self.prikaz.sledeci().sledeci() },
            1 => self.ceo_ekran ^= true,
            2 => krug(&mut self.crt, VRSTA as usize),
            3 => {
                self.grafika = self.grafika.min(self.grafika_do);
                krug(&mut self.grafika, self.grafika_do as usize + 1);
            }
            4..=6 | 17..=19 => {
                let n = (self.na_klizacu(red) as i32 + smer).clamp(0, 10) as u8;
                if !self.postavi_klizac(red, n) {
                    return Promena::Nista;
                }
            }
            7 => self.preskoci ^= true,
            8 => self.obrnute_strelice ^= true,
            9 => self.spice ^= true,
            10 if self.tv_rezim || self.telefon => self.sistemska_tastatura ^= true,
            11 => self.krupno ^= true,
            12 if self.telefon => krug(&mut self.polozaj, 4),
            13 => self.vsync ^= true,
            14 => krug(&mut self.granica, GRANICE.len()),
            15 => krug(&mut self.rub, 7),
            16 => krug(&mut self.filter, FILTERI.len()),
            20 => krug(&mut self.ekran, 4),
            21 => self.animacije ^= true,
            22 => self.cestice ^= true,
            23 => self.otkucaj ^= true,
            VIBRACIJA => self.vibracija ^= true,
            UPUTSTVA => self.uputstva ^= true,
            BROJ_SLIKA => self.broj_slika ^= true,
            AI_GLAS => self.ai_glas ^= true,
            _ => return Promena::Nista,
        }
        Promena::Red(red)
    }
    /// Od 0 do 10; boje su u sredini kad se nista ne menja.
    fn na_klizacu(&self, red: usize) -> u8 {
        if red < 7 { self.jacine[red - 4] } else { (self.boje[red - 17] + 5) as u8 }
    }
    fn postavi_klizac(&mut self, red: usize, n: u8) -> bool {
        let pre = self.na_klizacu(red);
        if red < 7 {
            self.jacine[red - 4] = n;
        } else {
            self.boje[red - 17] = n as i8 - 5;
        }
        pre != n
    }
    fn klizac(&mut self, red: usize, x: f32) -> Promena {
        let n = ((x - KX) / KW * 10.0).round().clamp(0.0, 10.0) as u8;
        // za nove boje se sve slike prave iznova, pa se to radi tek kad se klizac pusti
        if self.postavi_klizac(red, n) && red < 7 { Promena::Red(red) } else { Promena::Nista }
    }
}
impl Tabla {
    fn red_na(&self, o: &Opcije, x: f32, y: f32) -> Option<usize> {
        let n = redovi(o, self.kartica).len();
        let r = (y - Y0) / korak(n);
        ((40.0..484.0).contains(&x) && (0.0..n as f32).contains(&r)).then_some(r as usize)
    }
    pub fn klikabilno(&self, o: &Opcije, x: f32, y: f32) -> bool {
        u(POCETNA, x, y) || u(ZATVORI, x, y) || (0..KARTICE.len()).any(|i| u(mesto_kartice(i), x, y)) || self.red_na(o, x, y).is_some()
    }
    pub fn mis(&mut self, o: &mut Opcije, x: f32, y: f32) -> Promena {
        if let Some(r) = self.vuce {
            return o.klizac(r, x);
        }
        let n = redovi(o, self.kartica).len();
        self.red = if u(POCETNA, x, y) { Some(n) } else if u(ZATVORI, x, y) { Some(n + 1) } else { self.red_na(o, x, y) };
        Promena::Nista
    }
    pub fn klik(&mut self, o: &mut Opcije, x: f32, y: f32) -> Promena {
        if u(ZATVORI, x, y) {
            return Promena::Zatvori;
        }
        if u(POCETNA, x, y) {
            *o = o.pocetne();
            return Promena::Sve;
        }
        if let Some(i) = (0..KARTICE.len()).find(|i| u(mesto_kartice(*i), x, y)) {
            (self.kartica, self.red) = (i, None);
            return Promena::Kartica;
        }
        match self.red_na(o, x, y).map(|i| redovi(o, self.kartica)[i]) {
            Some(r) if klizac(r) => {
                if x < KX - 12.0 {
                    return Promena::Nista;
                }
                self.vuce = Some(r);
                o.klizac(r, x)
            }
            None => Promena::Nista,
            Some(r) => o.pomeri(r, 1),
        }
    }
    pub fn pusti(&mut self) -> Promena {
        self.vuce.take().filter(|r| *r > 6).map_or(Promena::Nista, Promena::Red)
    }
    pub fn taster(&mut self, o: &mut Opcije, t: Taster) -> Promena {
        let r = self.red;
        let redovi = redovi(o, self.kartica);
        let n = redovi.len();
        let smer = match t {
            Taster::Izlaz => return Promena::Zatvori,
            Taster::Dole => {
                self.red = r.map_or(Some(0), |r| (r < n + 1).then_some(r + 1));
                return Promena::Nista;
            }
            Taster::Gore => {
                self.red = r.map_or(Some(n + 1), |r| r.checked_sub(1));
                return Promena::Nista;
            }
            Taster::Levo => -1,
            Taster::Desno | Taster::Potvrda | Taster::Razmak => 1,
            _ => return Promena::Nista,
        };
        let potvrda = matches!(t, Taster::Potvrda | Taster::Razmak);
        match r {
            None => {
                self.kartica = (self.kartica as i32 + smer).rem_euclid(KARTICE.len() as i32) as usize;
                Promena::Kartica
            }
            Some(r) if r < n => o.pomeri(redovi[r], smer),
            Some(r) if r == n && potvrda => {
                *o = o.pocetne();
                Promena::Sve
            }
            Some(r) if r == n + 1 && potvrda => Promena::Zatvori,
            Some(r) => {
                self.red = Some(if r == n { n + 1 } else { n });
                Promena::Nista
            }
        }
    }
    pub fn scena(&self, o: &Opcije, v: &mut Vec<Crtez>, px: f32, py: f32) {
        let mut l = vec![Crtez::Slika("MINI_PRAZNA".into(), 0.0, 0.0, 518.0, 390.0, CELA)];
        naslov(&mut l, "Podešavanja", (100.0, 21.0, 318.0, 36.0), 28.0);
        for (i, t) in KARTICE.iter().enumerate() {
            let p = mesto_kartice(i);
            dugme(&mut l, p, t, if i == self.kartica { "NAR" } else { "PLA" });
            if i == self.kartica && self.red.is_none() {
                Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" }.okvir(&mut l, [255, 200, 0], (p.0 - 2.5, p.1 - 2.5, p.2 + 5.0, p.3 + 5.0), 2.5);
            }
        }
        let redovi = redovi(o, self.kartica);
        let (k, n) = (korak(redovi.len()), redovi.len());
        let vh = (k - 2.5).min(26.0);
        for (i, r) in redovi.into_iter().enumerate() {
            let y = Y0 + k * i as f32;
            let ime = match r {
                VIBRACIJA => "Vibracija džojstika",
                UPUTSTVA => if o.tv_rezim { "Uputstva za daljinski" } else { "Uputstva za džojstik" },
                AI_GLAS => "AI glas za nova pitanja",
                BROJ_SLIKA => "Prikaži broj slika u sekundi",
                r => NAZIVI[r],
            };
            natpis(&mut l, ime, 48.0, y + vh / 2.0 - 12.0, 18.5, if self.red == Some(i) { CRV } else { LJUB });
            let da = |d: bool| if d { "Da" } else { "Ne" };
            let rub = format!("{} %", o.rub);
            let granica = o.slika_u_sekundi().to_string();
            let t = match r {
                0 => PRIKAZI[o.prikaz as usize],
                1 => da(o.ceo_ekran),
                2 => CRT[o.crt as usize],
                3 => ["Original 2002", "Izoštreno", "AI uvećano"][o.grafika.min(o.grafika_do) as usize],
                7 => da(o.preskoci),
                8 => da(o.obrnute_strelice),
                9 => da(o.spice),
                10 => if o.sistemska_tastatura { "Android" } else { "Ugrađena u igru" },
                11 => if o.krupno { "Krupno" } else { "Obično" },
                12 => ["Automatski", "Položeno", "Uspravno", "Kao telefon"][o.polozaj as usize],
                13 => da(o.vsync),
                14 => if o.granica == 0 { "Bez granice" } else { &granica },
                15 => if o.rub == 0 { "Ne" } else { &rub },
                16 => FILTERI[o.filter as usize],
                20 => ["Isključeno", "Linije ekrana", "Tamne ivice", "Linije i ivice"][o.ekran as usize],
                21 => da(o.animacije),
                22 => da(o.cestice),
                23 => da(o.otkucaj),
                VIBRACIJA => da(o.vibracija),
                UPUTSTVA => da(o.uputstva),
                BROJ_SLIKA => da(o.broj_slika),
                AI_GLAS => da(o.ai_glas),
                _ => {
                    let j = o.na_klizacu(r) as f32 / 10.0;
                    // klizac: uze i kliker na njemu
                    l.push(Crtez::Slika("MP_LH0".into(), KX - 6.0, y + vh / 2.0 - 12.5, KW + 12.0, 24.0, CELA));
                    let b = if r < 7 && j == 0.0 { "KLIK_T" } else { ["KLIK_Y", "KLIK_R", "KLIK_B"][(r > 6) as usize * (1 + (r == 19) as usize)] };
                    l.push(Crtez::Slika(b.into(), KX + KW * j - 11.5, y + vh / 2.0 - 11.5, 23.0, 23.0, CELA));
                    continue;
                }
            };
            let boja = if self.red == Some(i) { "ZUT" } else if t == "Ne" || t == "Isključeno" { "SIV" } else { "ZEL" };
            dugme(&mut l, (VX, y, VW, vh), t, boja);
        }
        let uredjaj = if o.tv_rezim { "televizor" } else if o.telefon { "telefon" } else { "računar" };
        ploca::sredina(&mut l, concat!("verzija ", env!("CARGO_PKG_VERSION")), (220.0, 316.0, 156.0, 17.0), 14.0, LJUB);
        ploca::sredina(&mut l, uredjaj, (220.0, 331.0, 156.0, 17.0), 14.0, LJUB);
        dugme(&mut l, POCETNA, "Vrati početno", if self.red == Some(n) { "ZUT" } else { "SIV" });
        dugme(&mut l, ZATVORI, "Zatvori", if self.red == Some(n + 1) { "ZUT" } else { "PLA" });
        for mut c in l {
            c.pomeri(px, py);
            v.push(c);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn upis_i_citanje_su_isti() {
        let o = Opcije {
            prikaz: Nacin::Siroko,
            ceo_ekran: false,
            crt: 2,
            grafika: 0,
            spice: false,
            jacine: [3, 0, 10],
            preskoci: true,
            obrnute_strelice: true,
            sistemska_tastatura: true,
            krupno: true,
            polozaj: 2,
            vsync: false,
            granica: 3,
            rub: 4,
            filter: 5,
            boje: [-5, 5, 2],
            ekran: 3,
            animacije: false,
            cestice: false,
            otkucaj: false,
            broj_slika: true,
            vibracija: false,
            uputstva: false,
            ..Opcije::default()
        };
        let mut n = Opcije::default();
        o.pisi().lines().for_each(|l| n.citaj(l.split_once(' ').unwrap().0, l.split_once(' ').unwrap().1));
        assert_eq!(n, o);
        for (k, v) in [("glas", "99"), ("crt", "9"), ("muzika", "x"), ("prikaz", "?")] {
            n.citaj(k, v);
        }
        assert_eq!((n.jacine, n.crt, n.prikaz), ([10, 0, 10], VRSTA - 1, Nacin::Original));
    }
    #[test]
    fn tastatura_samo_gde_treba() {
        let mut o = Opcije::default();
        assert!(!redovi(&o, 3).contains(&10));
        assert_eq!(o.pomeri(10, 1), Promena::Nista);
        o.tv_rezim = true;
        assert!(redovi(&o, 3).contains(&10) && !redovi(&o, 0).contains(&1));
        let mut t = Tabla { red: None, kartica: 2, vuce: None };
        assert_eq!(t.taster(&mut o, Taster::Desno), Promena::Kartica);
        (0..4).for_each(|_| _ = t.taster(&mut o, Taster::Dole));
        assert_eq!(t.taster(&mut o, Taster::Potvrda), Promena::Red(10));
        assert!(o.sistemska_tastatura);
        assert_eq!(t.klik(&mut o, POCETNA.0 + 10.0, POCETNA.1 + 10.0), Promena::Sve);
        assert!(!o.sistemska_tastatura && o.tv_rezim);
        // sa kartica nagore je dugme Zatvori
        t.red = None;
        t.taster(&mut o, Taster::Gore);
        assert_eq!(t.taster(&mut o, Taster::Potvrda), Promena::Zatvori);
    }
    #[test]
    fn svaki_red_se_menja_i_staje() {
        for (tv, telefon) in [(false, false), (false, true), (true, true)] {
            let mut o = Opcije { tv_rezim: tv, telefon, prikaz: Nacin::Siroko, ..Opcije::default() };
            for k in 0..KARTICE.len() {
                let n = redovi(&o, k).len();
                assert!((3..=8).contains(&n) && (k != 0 || !telefon || tv || redovi(&o, 0)[0] == 12), "{k}: {n}");
                for r in redovi(&o, k) {
                    let pre = o.clone();
                    assert_eq!(o.pomeri(r, -1), Promena::Red(r), "red {r}");
                    assert_ne!(o, pre, "red {r}");
                    o = pre;
                }
            }
        }
    }
    #[test]
    fn klizac_se_vuce_i_van_reda() {
        let (mut t, mut o) = (Tabla { kartica: 2, ..Tabla::default() }, Opcije::default());
        let y = mesto_reda(&o, 6).unwrap().1;
        assert_eq!(t.klik(&mut o, KX + KW, y), Promena::Red(6));
        assert_eq!(o.jacine[2], 10);
        assert_eq!(t.mis(&mut o, KX - 80.0, y + 200.0), Promena::Red(6));
        assert_eq!(o.jacine[2], 0);
        assert_eq!(t.pusti(), Promena::Nista);
        assert_eq!(t.mis(&mut o, KX + KW, y), Promena::Nista);
        assert_eq!(o.jacine[2], 0);
        // boje se primenjuju tek kad se klizac pusti
        t.kartica = 1;
        let y = mesto_reda(&o, 18).unwrap().1;
        assert_eq!(t.klik(&mut o, KX + KW, y), Promena::Nista);
        assert_eq!((o.boje[1], t.pusti()), (5, Promena::Red(18)));
    }
}
