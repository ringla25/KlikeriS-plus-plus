//! Pitanja iz kviza kao zadaci iza brojeva u igri vise igraca: upis odgovora, da/ne u nizu i slagalica.
use crate::igra::{slika_tvrdnje, Crtez, Katalog, Pismo, Taster};
use crate::ploca::*;
use crate::ponuda;
use crate::pravila::{proveri, Ocena, Pitanje, Slagalica, Slucaj};
use crate::zadatak::{zvuk, Ishod, Zadatak};

/// Originalna tabla, bez zutog ruba: preko njega ide okvir u boji igraca.
fn podloga(o: &mut Vec<Crtez>, m: &Mesto, ime: &str) {
    let (x, y, w, h) = (8.0, 7.0, 501.0, 375.0);
    let mut deo = |y: f32, w: f32, h: f32| m.deo(o, ime, (x, y, w, h), [x / 518.0, y / 390.0, (x + w) / 518.0, (y + h) / 390.0]);
    // donji desni ugao okvira je zaobljen, pa se i podloga tu suzava u trakama
    const UGAO: [f32; 14] = [507., 506., 504., 502., 501., 499., 497., 495., 492., 489., 483., 474., 459., 440.];
    let dno = y + h - 4.5 * UGAO.len() as f32;
    deo(y, w, dno - y);
    UGAO.iter().enumerate().for_each(|(i, d)| deo(dno + 4.5 * i as f32, d - x, 4.5));
}

// ------------------------------------------------------------ pitanje sa upisom

pub struct Upit {
    p: Pitanje,
    unos: String,
    /// velicine slika sa ponudjenim odgovorima i sa resenjem
    ponudjeno: Option<Polje>,
    /// odgovori medju kojima se bira
    izbor: Option<[&'static str; 4]>,
    bili: [bool; 4],
    nad: Option<usize>,
    resenje: Option<Polje>,
    kraj: Option<bool>,
    otkriveno: bool,
    nije_broj: bool,
    /// koliko sekundi citanje traje, i vreme od pocetka (za treptanje kursora)
    cita: f32,
    t: f32,
    minuta: String,
    zvuk: u8,
}
/// Polje za unos i dugme stoje u traci ispod table, kao u kvizu.
const POTVRDI: Polje = (282.0, 407.0, 84.0, 30.0);
const POLJE_UNOSA: Polje = (98.0, 408.0, 178.0, 28.0);
impl Upit {
    pub fn nova(p: Pitanje, kat: &Katalog, vreme: f32) -> Self {
        let oz = |s: &str| format!("N{}_{s}{:02}_{:02}", p.nivo, p.kategorija, p.broj);
        let slika = |s: &str| {
            let (w, h) = *kat.mere.get(&oz(s))?;
            Some((329.0, 46.0, w, h))
        };
        let (ponudjeno, resenje) = (if p.ponudjeni { slika("O") } else { None }, slika("R"));
        let cita = kat.zvuk.get(&oz("P")).map_or(0.0, |t| *t as f32);
        let v = vreme.round() as u32;
        Upit { unos: String::new(), izbor: ponuda::za(&p), bili: [false; 4], nad: None, ponudjeno, resenje, kraj: None, otkriveno: false, nije_broj: false, cita, t: 0.0, minuta: format!("{}:{:02}", v / 60, v % 60), zvuk: 0, p }
    }
    fn oznaka(&self, s: &str) -> String {
        format!("N{}_{s}{:02}_{:02}", self.p.nivo, self.p.kategorija, self.p.broj)
    }
    fn potvrdi(&mut self) -> Ishod {
        let bio = ponuda::izabran(&self.unos).is_some_and(|i| self.izbor.is_some() && self.bili[i]);
        if self.unos.trim().is_empty() || bio {
            return Ishod::Nista;
        }
        match proveri(&self.p, &self.unos) {
            Ocena::NijeBroj => {
                self.unos.clear();
                self.nije_broj = true;
                self.zvuk = zvuk::NETACNO;
                Ishod::NeMoze
            }
            o => {
                let da = o == Ocena::Tacno;
                self.kraj = Some(da);
                self.zvuk = if da { zvuk::TACNO } else { zvuk::NETACNO };
                if da { Ishod::Reseno } else { Ishod::Propalo }
            }
        }
    }
}
impl Zadatak for Upit {
    fn tacno_je(&self) -> Option<String> {
        (self.p.nivo == 5).then(|| self.p.odgovor.split(';').next().unwrap_or("").to_string())
    }
    fn puna(&self) -> bool {
        true
    }
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        if self.izbor.is_some() { vec![(K::GoreDole, "biraj odgovor"), (K::Ok, "potvrdi")] } else { vec![(K::Strelice, "biraj slovo"), (K::Ok, "ukucaj ga")] }
    }
    fn trazi_tekst(&self) -> bool {
        self.kraj.is_none() && self.izbor.is_none()
    }
    fn mis(&mut self, x: f32, y: f32) {
        self.nad = ponuda::na(x, y);
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        if let Some(i) = ponuda::na(x, y).filter(|_| self.izbor.is_some()) {
            self.unos = ponuda::slovo(i);
        }
        self.potvrdi()
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.kraj.is_none() && if self.izbor.is_some() { ponuda::na(x, y).is_some_and(|i| !self.bili[i]) } else { !self.unos.trim().is_empty() && u(POTVRDI, x, y) }
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.kraj.is_some() {
            return Ishod::Nista;
        }
        self.zvuk = 0;
        self.nije_broj = false;
        if let Some(i) = ponuda::taster(&self.unos, t).filter(|_| self.izbor.is_some()) {
            self.unos = ponuda::slovo(i);
            self.zvuk = 11;
            return Ishod::Izbor;
        }
        let staje = self.unos.chars().count() < 20;
        match t {
            Taster::Potvrda => return self.potvrdi(),
            Taster::Brisi => _ = self.unos.pop(),
            // kad se bira, slovo menja izbor umesto da se dopisuje
            Taster::Slovo(c) if self.izbor.is_some() => match ponuda::izabran(&c.to_string()) {
                Some(i) => self.unos = ponuda::slovo(i),
                None => return Ishod::Nista,
            },
            Taster::Razmak if self.izbor.is_some() => return self.potvrdi(),
            Taster::Razmak if staje => self.unos.push(' '),
            Taster::Slovo(c) if staje && !c.is_control() => self.unos.push(c),
            _ => return Ishod::Nista,
        }
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        self.t += dt;
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn govor(&self) -> Option<(String, f32)> {
        (self.cita > 0.0).then(|| (self.oznaka("P"), self.cita))
    }
    fn poruka(&self) -> String {
        if self.nije_broj { "Traži se broj!".into() } else { String::new() }
    }
    fn reseno(&self) -> bool {
        self.kraj == Some(true)
    }
    fn rezultat(&self) -> u32 {
        0
    }
    fn istek(&mut self) {
        // sto je samo oznaceno, nije ni potvrdjeno
        self.unos.clear();
    }
    fn nastavi(&mut self) {
        self.kraj = None;
        if let Some(i) = ponuda::izabran(&self.unos).filter(|_| self.izbor.is_some()) {
            self.bili[i] = true;
        }
        self.unos.clear();
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
        self.kraj = Some(false);
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        let vidi = self.otkriveno || self.reseno();
        if self.p.nivo == 5 {
            podloga(o, m, "OKRUZ_POCSTA5");
            // natpis "bodovi x2" ovde ne vazi, pa preko njega pise koliko ima vremena
            [(346.0, 44.0, 124.0, 63.5), (332.0, 55.0, 157.0, 46.0), (338.0, 100.0, 144.0, 4.0)].into_iter().for_each(|p| m.boja(o, [130, 255, 180], p));
            m.tekst(o, "Razmisli dobro!", (328.0, 46.0, 162.0, 26.0), 19.0, TAMNO);
            m.tekst(o, &format!("Vreme: {}", self.minuta), (328.0, 70.0, 162.0, 30.0), 25.0, CRV);
            m.slika(o, &format!("N5_P{:02}", self.p.kategorija), (29.0, 97.0, 458.0, 269.0));
            m.slika(o, "MP_VREME", (31.0, 292.0, 142.0, 56.0));
            m.tekst(o, &self.minuta, (40.0, 297.0, 124.0, 44.0), 32.0, [255, 240, 60]);
        } else {
            podloga(o, m, &format!("OKRUZ_POSPIT{}", self.p.nivo));
            m.slika(o, &self.oznaka("S"), (55.0, 43.0, 267.0, 213.0));
            m.slika(o, &self.oznaka("P"), (60.0, 274.0, 260.0, 60.0));
            if let Some(t) = &self.izbor {
                let tacan = if vidi { ponuda::izabran(&self.p.slovo) } else { None };
                ponuda::crtaj(o, m, t, &ponuda::Izgled { izbor: ponuda::izabran(&self.unos), nad: self.nad, tacan, radi: self.kraj.is_none(), bili: self.bili });
            } else if let (true, Some(p)) = (vidi, self.resenje) {
                m.slika(o, &self.oznaka("R"), p);
            } else if let Some(p) = self.ponudjeno {
                m.slika(o, &self.oznaka("O"), p);
            }
        }
        if self.izbor.is_some() || self.kraj.is_some() {
            return;
        }
        let p = POLJE_UNOSA;
        m.boja(o, [90, 30, 160], (p.0 - 2.0, p.1 - 2.0, p.2 + 4.0, p.3 + 4.0));
        m.boja(o, [255, 212, 254], p);
        if self.nije_broj && self.unos.is_empty() {
            m.tekst(o, "Traži se broj!", p, 19.0, CRV);
        } else {
            let kursor = if self.t % 1.0 < 0.55 { "|" } else { "" };
            let v = 18.0f32.min(18.0 * 13.0 / self.unos.chars().count().max(1) as f32);
            let (x, y, _, h) = m.polje(p);
            o.push(Crtez::Tekst(format!("{}{kursor}", self.unos), x + 6.0 * m.k, y + h / 2.0 - v * 0.62 * m.k, v * m.k, [0, 0, 0], Pismo::Obicno, 0.0));
        }
        m.dugme(o, POTVRDI, "Potvrdi", 18.0, if !self.unos.trim().is_empty() { "ZEL" } else { "SIV" });
    }
}

// ------------------------------------------------------------ da ili ne

/// Niz brzih tvrdnji. Svaka tacna nosi svoj deo, a posle greske sledeci igrac nastavlja od prve jos nepostavljene.
pub struct DaNe {
    t: Vec<(u8, u8, bool)>,
    odg: Vec<bool>,
    greska: bool,
    otkriveno: bool,
    zvuk: u8,
}
const DA: Polje = (396.0, 82.0, 94.0, 45.0);
const NE: Polje = (396.0, 131.0, 94.0, 45.0);
/// Lanac od deset polja sa originalne table.
const LANAC: [(f32, f32); 10] = [(28., 179.), (48., 250.), (99., 206.), (129., 263.), (190., 224.), (247., 262.), (300., 223.), (360., 256.), (405., 208.), (459., 247.)];
pub const U_NIZU: usize = 10;
impl DaNe {
    pub fn nova(t: Vec<(u8, u8, bool)>) -> Self {
        DaNe { t, odg: vec![], greska: false, otkriveno: false, zvuk: 0 }
    }
    fn radi(&self) -> bool {
        !self.greska && !self.otkriveno && self.odg.len() < self.t.len()
    }
    fn odgovori(&mut self, da: bool) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        let dobro = self.t[self.odg.len()].2 == da;
        self.odg.push(dobro);
        self.zvuk = if dobro { zvuk::TACNO } else { zvuk::NETACNO };
        self.greska = !dobro;
        if !dobro {
            Ishod::Propalo
        } else if self.odg.len() == self.t.len() {
            Ishod::Reseno
        } else {
            Ishod::Potez
        }
    }
}
impl Zadatak for DaNe {
    fn puna(&self) -> bool {
        true
    }
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Levo, "DA, tačno je"), (K::Desno, "NE, nije tačno")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if u(DA, x, y) {
            self.odgovori(true)
        } else if u(NE, x, y) {
            self.odgovori(false)
        } else {
            Ishod::Nista
        }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.radi() && (u(DA, x, y) || u(NE, x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        match t {
            Taster::Levo | Taster::Slovo('d' | 'D' | 'y' | 'Y') => self.odgovori(true),
            Taster::Desno | Taster::Slovo('n' | 'N' | 'x' | 'X') => self.odgovori(false),
            _ => Ishod::Nista,
        }
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        !self.greska && self.odg.len() == self.t.len()
    }
    fn rezultat(&self) -> u32 {
        self.odg.iter().filter(|x| **x).count() as u32
    }
    fn delovi(&self) -> Option<(&[bool], usize)> {
        Some((&self.odg, self.t.len()))
    }
    fn istek(&mut self) {
        // neodgovorena tvrdnja je potrosena
        if self.radi() {
            self.odg.push(false);
            self.greska = true;
        }
    }
    fn nastavi(&mut self) {
        self.greska = false;
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        podloga(o, m, "OKRUZ_POCSTA3");
        // posle greske se vidi tvrdnja na kojoj je pogreseno
        let i = if self.radi() { self.odg.len() } else { self.odg.len().max(1) - 1 };
        let t = self.t[i.min(self.t.len() - 1)];
        let tacno = t.2;
        m.slika(o, &slika_tvrdnje(t), (122.0, 80.0, 250.0, 75.0));
        let b = |da: bool, z: &'static str| if self.radi() || (self.otkriveno || self.reseno()) && tacno == da { z } else { "SIV" };
        m.dugme(o, DA, "DA", 27.0, b(true, "ZEL"));
        m.dugme(o, NE, "NE", 27.0, b(false, "CRV"));
        // u kvizu na lancu pisu bodovi, a ovde svaka tvrdnja nosi svoj deo klikera
        for (i, (x, y)) in LANAC.iter().enumerate() {
            m.boja(o, [250, 246, 43], (x + 3.0, y + 1.0, 28.0, 20.0));
            let p = (x + 3.0, y - 3.0, 28.0, 28.0);
            match self.odg.get(i) {
                Some(true) => m.slika(o, "KLIK_G", p),
                Some(false) => m.slika(o, "KRSTIC", p),
                None if i < self.t.len() => m.tekst(o, "?", p, 24.0, if i == self.odg.len() && self.radi() { CRV } else { [214, 170, 0] }),
                None => {}
            }
        }
    }
}

// ------------------------------------------------------------ slagalica sa slikom

pub struct Slozi {
    s: Slagalica,
    slika: usize,
    zvuk: u8,
    /// strelica gura plocicu suprotno, kako je izabrano u podesavanjima
    pub obrnuto: bool,
}
const PLOC: f32 = 55.0;
impl Slozi {
    pub fn nova(seme: u64, slika: usize) -> Self {
        Slozi { s: Slagalica::slucajna(&mut Slucaj::new(seme)), slika, zvuk: 0, obrnuto: false }
    }
    fn pomeri(&mut self, i: usize) -> Ishod {
        if self.s.slozena() {
            return Ishod::Nista;
        }
        if !self.s.pomeri(i) {
            self.zvuk = 8;
            return Ishod::NeMoze;
        }
        self.zvuk = 5;
        if self.s.slozena() { Ishod::Reseno } else { Ishod::Potez }
    }
    fn polje(x: f32, y: f32) -> Option<usize> {
        let (a, b) = ((x - 228.0) / PLOC, (y - 81.0) / PLOC);
        ((0.0..4.0).contains(&a) && (0.0..4.0).contains(&b)).then_some(b as usize * 4 + a as usize)
    }
}
impl Zadatak for Slozi {
    fn puna(&self) -> bool {
        true
    }
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "guraj pločicu na prazno mesto")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        Self::polje(x, y).map_or(Ishod::Nista, |i| self.pomeri(i))
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        !self.s.slozena() && Self::polje(x, y).is_some_and(|i| self.s.clone().pomeri(i))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        let (dx, dy) = match t {
            Taster::Levo | Taster::Slovo('a' | 'A') => (-1, 0),
            Taster::Desno | Taster::Slovo('d' | 'D') => (1, 0),
            Taster::Gore | Taster::Slovo('w' | 'W') => (0, -1),
            Taster::Dole | Taster::Slovo('s' | 'S') => (0, 1),
            _ => return Ishod::Nista,
        };
        let z = if self.obrnuto { -1 } else { 1 };
        let p = self.s.prazno() as i32;
        let (x, y) = (p % 4 - dx * z, p / 4 - dy * z);
        if (0..4).contains(&x) && (0..4).contains(&y) { self.pomeri((y * 4 + x) as usize) } else { Ishod::Nista }
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        self.s.slozena()
    }
    fn rezultat(&self) -> u32 {
        0
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        podloga(o, m, "OKRUZ_POCSTA2");
        // u kvizu slagalica duplira bodove, a ovde nosi klikere
        [(45.0, 194.0, 162.0, 132.0), (60.0, 326.0, 130.0, 20.0), (106.0, 345.0, 34.0, 24.0)].into_iter().for_each(|p| m.boja(o, [254, 44, 98], p));
        for (i, r) in ["Složi sliku", "pre nego što", "se klikeri", "istope!"].iter().enumerate() {
            m.tekst(o, r, (45.0, 210.0 + 34.0 * i as f32, 160.0, 34.0), 29.0, [255, 246, 120]);
        }
        m.slika(o, &format!("N2_POK{}", self.slika), (59.0, 51.0, 120.0, 120.0));
        for (i, c) in self.s.0.iter().enumerate() {
            let ime = if *c == 0 { "N2_P0_00".into() } else { format!("N2_P{}_{c:02}", self.slika) };
            m.slika(o, &ime, (228.0 + PLOC * (i % 4) as f32, 81.0 + PLOC * (i / 4) as f32, PLOC, PLOC));
        }
    }
}
