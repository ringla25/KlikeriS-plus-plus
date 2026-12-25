//! Pitanja iz kviza kao zadaci iza brojeva u igri vise igraca: upis odgovora, da/ne u nizu i slagalica.
use crate::igra::{Crtez, Katalog, Pismo, Taster};
use crate::ploca::*;
use crate::pravila::{proveri, Ocena, Pitanje, Slagalica, Slucaj, POCECI};
use crate::zadatak::{zvuk, Ishod, Zadatak, SIRINA, VISINA};

// ------------------------------------------------------------ pitanje sa upisom

pub struct Upit {
    p: Pitanje,
    unos: String,
    /// velicine slika sa ponudjenim odgovorima i sa resenjem
    ponudjeno: Option<Polje>,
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
const POTVRDI: Polje = (338.0, 256.0, 124.0, 31.0);
const POLJE_UNOSA: Polje = (288.0, 214.0, 224.0, 34.0);
const P5_UNOS: Polje = (150.0, 262.0, 190.0, 30.0);
const P5_POTVRDI: Polje = (350.0, 262.0, 110.0, 30.0);
impl Upit {
    pub fn nova(p: Pitanje, kat: &Katalog, vreme: f32) -> Self {
        let oz = |s: &str| format!("N{}_{s}{:02}_{:02}", p.nivo, p.kategorija, p.broj);
        let slika = |s: &str| {
            let (w, h) = *kat.mere.get(&oz(s))?;
            let k = (224.0 / w).min(196.0 / h).min(1.25);
            Some((288.0 + (224.0 - w * k) / 2.0, 10.0, w * k, h * k))
        };
        let (ponudjeno, resenje) = (if p.ponudjeni { slika("O") } else { None }, slika("R"));
        let cita = kat.zvuk.get(&oz("P")).map_or(0.0, |t| *t as f32);
        let v = vreme.round() as u32;
        Upit { unos: String::new(), ponudjeno, resenje, kraj: None, otkriveno: false, nije_broj: false, cita, t: 0.0, minuta: format!("{}:{:02}", v / 60, v % 60), zvuk: 0, p }
    }
    fn oznaka(&self, s: &str) -> String {
        format!("N{}_{s}{:02}_{:02}", self.p.nivo, self.p.kategorija, self.p.broj)
    }
    fn dugme(&self) -> Polje {
        if self.p.nivo == 5 { P5_POTVRDI } else { POTVRDI }
    }
    fn potvrdi(&mut self) -> Ishod {
        if self.unos.trim().is_empty() {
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
    fn trazi_tekst(&self) -> bool {
        self.kraj.is_none()
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if self.moze(x, y) { self.potvrdi() } else { Ishod::Nista }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.kraj.is_none() && !self.unos.trim().is_empty() && u(self.dugme(), x, y)
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.kraj.is_some() {
            return Ishod::Nista;
        }
        self.zvuk = 0;
        self.nije_broj = false;
        let staje = self.unos.chars().count() < 20;
        match t {
            Taster::Potvrda => return self.potvrdi(),
            Taster::Brisi => _ = self.unos.pop(),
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
    fn nastavi(&mut self) {
        self.kraj = None;
        self.unos.clear();
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
        self.kraj = Some(false);
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        let peti = self.p.nivo == 5;
        let vidi = self.otkriveno || self.reseno();
        if peti {
            // gornja ivica slike nosi ostatak natpisa "bodovi x2", koji ovde ne vazi
            m.boja(o, [255, 174, 64], (0.0, 0.0, SIRINA, VISINA));
            // novi zadaci su samo slova, pa ispod njih stoji originalna tabla, isecena na istu meru
            m.deo(o, "OKRUZ_POCSTA5", (22.0, 0.0, 481.0, 257.0), [29.0 / 518.0, (97.0 + 0.07 * 269.0) / 390.0, 487.0 / 518.0, (97.0 + 0.99 * 269.0) / 390.0]);
            m.deo(o, &format!("N5_P{:02}", self.p.kategorija), (22.0, 0.0, 481.0, 257.0), [0.0, 0.07, 1.0, 0.99]);
            m.slika(o, "MP_VREME", (21.0, 194.0, 162.0, 58.0));
            m.tekst(o, &self.minuta, (30.0, 199.0, 142.0, 46.0), 34.0, [255, 240, 60]);
        } else {
            m.boja(o, if self.p.nivo == 1 { [177, 255, 234] } else { [255, 174, 59] }, (0.0, 0.0, SIRINA, VISINA));
            m.boja(o, [60, 30, 90], (10.0, 8.0, 268.0, 214.0));
            m.slika(o, &self.oznaka("S"), (11.0, 9.0, 266.0, 212.0));
            m.slika(o, &self.oznaka("P"), (12.0, 230.0, 264.0, 61.0));
            if let (true, Some(p)) = (vidi, self.resenje) {
                m.slika(o, &self.oznaka("R"), p);
            } else if let Some(p) = self.ponudjeno {
                m.slika(o, &self.oznaka("O"), p);
            }
        }
        let (p, d) = if peti { (P5_UNOS, P5_POTVRDI) } else { (POLJE_UNOSA, POTVRDI) };
        m.boja(o, [90, 30, 160], (p.0 - 2.0, p.1 - 2.0, p.2 + 4.0, p.3 + 4.0));
        m.boja(o, if self.kraj == Some(true) { [190, 255, 190] } else if self.kraj.is_some() && !self.otkriveno { [255, 200, 200] } else { [255, 212, 254] }, p);
        let kursor = if self.kraj.is_none() && self.t % 1.0 < 0.55 { "|" } else { "" };
        let t = if self.otkriveno { self.p.odgovor.split(';').next().unwrap_or("").to_string() } else { format!("{}{kursor}", self.unos) };
        let (x, y, _, h) = m.polje(p);
        // odgovori u bazi su bez kvacica, pa se pisu obicnim slovima kao u kvizu
        o.push(Crtez::Tekst(t, x + 6.0 * m.k, y + h * 0.06, h * 0.64, if self.otkriveno { CRV } else { [0, 0, 0] }, Pismo::Obicno, 0.0));
        m.dugme(o, d, "Potvrdi", 21.0, if self.kraj.is_none() && !self.unos.trim().is_empty() { "ZEL" } else { "SIV" });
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
const DA: Polje = (92.0, 176.0, 150.0, 54.0);
const NE: Polje = (283.0, 176.0, 150.0, 54.0);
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
        m.boja(o, [120, 10, 90], (0.0, 0.0, SIRINA, VISINA));
        m.boja(o, [255, 230, 60], (30.0, 12.0, 465.0, 148.0));
        m.boja(o, [68, 242, 162], (33.0, 15.0, 459.0, 142.0));
        // posle greske se vidi tvrdnja na kojoj je pogreseno
        let i = if self.radi() { self.odg.len() } else { self.odg.len().max(1) - 1 };
        let (a, b, tacno) = self.t[i.min(self.t.len() - 1)];
        m.slika(o, &format!("N3_{a:02}_{b:02}_{}", tacno as u8), (52.0, 23.0, 420.0, 126.0));
        let b = |da: bool, z: &'static str| if self.radi() || (self.otkriveno || self.reseno()) && tacno == da { z } else { "SIV" };
        m.dugme(o, DA, "DA", 36.0, b(true, "ZEL"));
        m.dugme(o, NE, "NE", 36.0, b(false, "CRV"));
        let n = self.t.len();
        let k = (470.0 / n as f32).min(34.0);
        for i in 0..n {
            let p = ((SIRINA - k * n as f32) / 2.0 + k * i as f32, 246.0, k - 3.0, k - 3.0);
            match self.odg.get(i) {
                Some(true) => m.slika(o, "KLIK_G", p),
                Some(false) => m.slika(o, "KRSTIC", p),
                None => {
                    m.slika(o, "KLIK_T", p);
                    m.tekst(o, &(i + 1).to_string(), p, k * 0.6, LJUB);
                }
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
const PLOC: f32 = 68.0;
impl Slozi {
    pub fn nova(seme: u64, slika: usize) -> Self {
        Slozi { s: Slagalica::nova(Slucaj::new(seme).br(POCECI.len())), slika, zvuk: 0, obrnuto: false }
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
        let (a, b) = ((x - 232.0) / PLOC, (y - 14.0) / PLOC);
        ((0.0..4.0).contains(&a) && (0.0..4.0).contains(&b)).then_some(b as usize * 4 + a as usize)
    }
}
impl Zadatak for Slozi {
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
        m.slika(o, "TABLA_L", (0.0, 0.0, SIRINA, VISINA));
        m.tekst(o, "Složi ovu sliku", (12.0, 24.0, 206.0, 30.0), 25.0, LJUB);
        m.boja(o, [60, 30, 90], (32.0, 68.0, 166.0, 166.0));
        m.slika(o, &format!("N2_POK{}", self.slika), (35.0, 71.0, 160.0, 160.0));
        m.boja(o, [60, 30, 90], (229.0, 11.0, 4.0 * PLOC + 6.0, 4.0 * PLOC + 6.0));
        for (i, c) in self.s.0.iter().enumerate() {
            let ime = if *c == 0 { "N2_P0_00".into() } else { format!("N2_P{}_{c:02}", self.slika) };
            m.slika(o, &ime, (232.0 + PLOC * (i % 4) as f32, 14.0 + PLOC * (i / 4) as f32, PLOC, PLOC));
        }
    }
}
