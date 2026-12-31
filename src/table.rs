//! Igre sa sopstvenom tablom: parovi, niz klikera, kombinacija, trazeni broj, rec, razlike, sudoku, ukrstenica, mine, skrivena slika i pogadjanje reci.
use crate::igra::{Crtez, Taster};
use crate::ploca::*;
use crate::pravila::Slucaj;
use crate::zadatak::{zvuk, Ishod, Zadatak, SIRINA, VISINA};

pub const KLIKERI: [&str; 6] = ["KLIK_R", "KLIK_B", "KLIK_G", "KLIK_Y", "KLIK_M", "KLIK_T"];
const PUNO: Polje = (0.0, 0.0, SIRINA, VISINA);
const IVICA: Rgb = [90, 60, 130];
const PAPIR: Rgb = [255, 253, 244];

/// Polje sa ivicom.
fn kutija(o: &mut Vec<Crtez>, m: &Mesto, p: Polje, b: Rgb, ivica: Rgb, d: f32) {
    m.boja(o, ivica, p);
    m.boja(o, b, (p.0 + d, p.1 + d, p.2 - 2.0 * d, p.3 - 2.0 * d));
}

// ------------------------------------------------------------ Parovi

pub struct Parovi {
    k: Vec<usize>,
    otvoren: Vec<bool>,
    prvi: Option<usize>,
    /// dve razlicite, jos malo se vide
    zatvori: Option<(usize, usize, f32)>,
    kursor: Option<usize>,
    potezi: u32,
    zvuk: u8,
}
/// Koliko raznih slika ima; svaka igra ih izvuce dvanaest. Javna verzija ima samo tih dvanaest.
pub static SPIL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(12);
impl Parovi {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let mut sl: Vec<usize> = (0..SPIL.load(std::sync::atomic::Ordering::Relaxed)).collect();
        r.promesaj(&mut sl);
        let n = if zadatak { 6 } else { 12 };
        let mut k: Vec<usize> = (0..2 * n).map(|i| sl[i / 2]).collect();
        r.promesaj(&mut k);
        Parovi { otvoren: vec![false; 2 * n], k, prvi: None, zatvori: None, kursor: None, potezi: 0, zvuk: 0 }
    }
    fn polje(&self, i: usize) -> Polje {
        let n = self.k.len();
        let kol = if n > 12 { 6 } else { 4 };
        let (w, h) = (if n > 12 { 78.0 } else { 96.0 }, if n > 12 { 66.0 } else { 84.0 });
        let (dx, dy) = (w + 6.0, h + 6.0);
        let x0 = (SIRINA - dx * kol as f32 + 6.0) / 2.0;
        let y0 = (VISINA - dy * (n / kol) as f32 + 6.0) / 2.0;
        (x0 + dx * (i % kol) as f32, y0 + dy * (i / kol) as f32, w, h)
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.k.len()).find(|i| !self.otvoren[*i] && u(self.polje(*i), x, y)).filter(|_| self.zatvori.is_none())
    }
}
impl Zadatak for Parovi {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj kartu"), (K::Ok, "otvori kartu")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        let Some(i) = self.nadji(x, y) else { return Ishod::Nista };
        self.otvoren[i] = true;
        self.zvuk = zvuk::PLOCICA;
        let Some(a) = self.prvi.take() else {
            self.prvi = Some(i);
            return Ishod::Izbor;
        };
        self.potezi += 1;
        if self.k[a] != self.k[i] {
            self.zatvori = Some((a, i, 0.9));
        } else {
            self.zvuk = zvuk::TACNO;
            if self.reseno() {
                return Ishod::Reseno;
            }
        }
        Ishod::Potez
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.nadji(x, y).is_some()
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.zatvori.is_some() || self.reseno() {
            return Ishod::Nista;
        }
        let n = self.k.len();
        let kol = if n > 12 { 6 } else { 4 };
        let red = n / kol;
        let k = self.kursor.unwrap_or_else(|| (0..n).find(|i| !self.otvoren[*i]).unwrap_or(0));
        let (x, y) = (k % kol, k / kol);
        match t {
            Taster::Levo => self.kursor = Some(y * kol + (x + kol - 1) % kol),
            Taster::Desno => self.kursor = Some(y * kol + (x + 1) % kol),
            Taster::Gore => self.kursor = Some(((y + red - 1) % red) * kol + x),
            Taster::Dole => self.kursor = Some(((y + 1) % red) * kol + x),
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some(k);
                let p = self.polje(k);
                return self.klik(p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
            }
            _ => return Ishod::Nista,
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if let Some((a, b, t)) = &mut self.zatvori {
            *t -= dt;
            if *t <= 0.0 {
                (self.otvoren[*a], self.otvoren[*b]) = (false, false);
                self.zatvori = None;
            }
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        self.zatvori.is_none() && self.prvi.is_none() && self.otvoren.iter().all(|x| *x)
    }
    fn rezultat(&self) -> u32 {
        self.potezi
    }
    fn nastavi(&mut self) {
        if let Some(a) = self.prvi.take() {
            self.otvoren[a] = false;
        }
        if let Some((a, b, _)) = self.zatvori.take() {
            (self.otvoren[a], self.otvoren[b]) = (false, false);
        }
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_Z", PUNO);
        for (i, k) in self.k.iter().enumerate() {
            let p = self.polje(i);
            let ime = if self.otvoren[i] { format!("PAR_{:02}", k + 1) } else { "KARTA".into() };
            m.slika(o, &ime, p);
            if self.kursor == Some(i) {
                m.okvir(o, [255, 200, 0], p, 3.0);
            }
        }
    }
}

// ------------------------------------------------------------ Ponovi niz klikera

pub struct Ponovi {
    niz: Vec<usize>,
    r: Slucaj,
    /// koliko klikera u ovom krugu
    duzina: usize,
    cilj: usize,
    unet: usize,
    najduzi: u32,
    /// vreme od pocetka prikazivanja; None dok igrac ponavlja
    prikaz: Option<f32>,
    svetli: Option<(usize, f32)>,
    kursor: Option<usize>,
    kraj: Option<bool>,
    zadatak: bool,
    zvuk: u8,
}
const KORAK_NIZA: f32 = 0.62;
impl Ponovi {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let niz = (0..40).map(|_| r.br(6)).collect();
        let duzina = if zadatak { 4 + r.br(3) } else { 3 };
        Ponovi { niz, r, duzina, cilj: if zadatak { duzina } else { 40 }, unet: 0, najduzi: 0, prikaz: Some(-0.7), svetli: None, kursor: None, kraj: None, zadatak, zvuk: 0 }
    }
    fn polje(i: usize) -> Polje {
        (98.0 + 116.0 * (i % 3) as f32, 58.0 + 114.0 * (i / 3) as f32, 98.0, 98.0)
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        (self.prikaz.is_none() && self.kraj.is_none()).then(|| (0..6).find(|i| u(Self::polje(*i), x, y))).flatten()
    }
    fn unesi(&mut self, i: usize) -> Ishod {
        self.svetli = Some((i, 0.3));
        if self.niz[self.unet] != i {
            self.zvuk = zvuk::NETACNO;
            self.kraj = Some(false);
            // van igre vise igraca kraj je kraj: rezultat je najduzi ponovljen niz
            return if self.zadatak { Ishod::Propalo } else { Ishod::Reseno };
        }
        self.zvuk = zvuk::TON + i as u8;
        self.unet += 1;
        if self.unet == self.duzina {
            self.najduzi = self.duzina as u32;
            if self.duzina == self.cilj {
                self.kraj = Some(true);
                return Ishod::Reseno;
            }
            self.duzina += 1;
            (self.unet, self.prikaz) = (0, Some(-1.1));
        }
        Ishod::Potez
    }
}
impl Zadatak for Ponovi {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        if self.prikaz.is_some() { vec![(K::Nista, "Gledaj i zapamti redosled")] } else { vec![(K::Strelice, "biraj kliker"), (K::Ok, "pritisni ga")] }
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        self.nadji(x, y).map_or(Ishod::Nista, |i| self.unesi(i))
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.nadji(x, y).is_some()
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.prikaz.is_some() || self.kraj.is_some() {
            return Ishod::Nista;
        }
        let k = self.kursor.unwrap_or(0);
        let (x, y) = (k % 3, k / 3);
        match t {
            Taster::Slovo(c @ '1'..='6') => return self.unesi(c as usize - '1' as usize),
            Taster::Levo => self.kursor = Some(y * 3 + (x + 2) % 3),
            Taster::Desno => self.kursor = Some(y * 3 + (x + 1) % 3),
            Taster::Gore | Taster::Dole => self.kursor = Some((1 - y) * 3 + x),
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some(k);
                return self.unesi(k);
            }
            _ => return Ishod::Nista,
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if let Some((_, t)) = &mut self.svetli {
            *t -= dt;
            if *t <= 0.0 {
                self.svetli = None;
            }
        }
        let Some(t) = &mut self.prikaz else { return Ishod::Nista };
        let pre = (*t / KORAK_NIZA).floor() as i32;
        *t += dt;
        let sad = (*t / KORAK_NIZA).floor() as i32;
        if sad == pre || sad < 0 {
            return Ishod::Nista;
        }
        if sad as usize >= self.duzina {
            self.prikaz = None;
            return Ishod::Nista;
        }
        let i = self.niz[sad as usize];
        self.svetli = Some((i, 0.42));
        self.zvuk = zvuk::TON + i as u8;
        Ishod::Izbor
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        match (self.prikaz, self.kraj) {
            (_, Some(false)) => "To nije bio taj kliker.".into(),
            (Some(_), _) => "Gledaj i pamti...".into(),
            _ => format!("Ponovi! {} od {}", self.unet, self.duzina),
        }
    }
    fn reseno(&self) -> bool {
        self.kraj == Some(true) || !self.zadatak && self.kraj.is_some()
    }
    /// Duzina najduzeg niza koji je ponovljen ceo.
    fn rezultat(&self) -> u32 {
        self.najduzi
    }
    fn nastavi(&mut self) {
        // sledeci igrac gleda nov niz iste duzine, inace bi samo prepisao vidjeno
        self.niz = (0..40).map(|_| self.r.br(6)).collect();
        (self.kraj, self.unet, self.prikaz, self.svetli) = (None, 0, Some(-0.7), None);
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_P", PUNO);
        m.tekst(o, &if self.zadatak { format!("Ponovi niz od {} klikera", self.duzina) } else { format!("Dužina niza: {}", self.duzina) }, (20.0, 12.0, 485.0, 32.0), 27.0, LJUB);
        for (i, ime) in KLIKERI.iter().enumerate() {
            let p = Self::polje(i);
            let svetli = self.svetli.is_some_and(|s| s.0 == i);
            if svetli {
                m.slika(o, "SJAJ", (p.0 - 26.0, p.1 - 26.0, p.2 + 52.0, p.3 + 52.0));
            }
            let d = if svetli { 5.0 } else { 0.0 };
            m.slika(o, ime, (p.0 - d, p.1 - d, p.2 + 2.0 * d, p.3 + 2.0 * d));
            if self.prikaz.is_none() && self.kraj.is_none() && self.kursor == Some(i) {
                m.okvir(o, [255, 210, 0], (p.0 - 4.0, p.1 - 4.0, p.2 + 8.0, p.3 + 8.0), 3.0);
            }
        }
    }
}

// ------------------------------------------------------------ Skrivena kombinacija

pub struct Kombinacija {
    tajna: [usize; 4],
    redovi: Vec<([usize; 4], usize, usize)>,
    unos: Vec<usize>,
    kursor: Option<usize>,
    kraj: Option<bool>,
    zadatak: bool,
    otkriveno: bool,
    potezi: u32,
    zvuk: u8,
}
const POKUSAJA: usize = 8;
pub fn oceni(t: &[usize; 4], p: &[usize; 4]) -> (usize, usize) {
    let tu = (0..4).filter(|i| t[*i] == p[*i]).count();
    let svi: usize = (0..6).map(|b| t.iter().filter(|x| **x == b).count().min(p.iter().filter(|x| **x == b).count())).sum();
    (tu, svi - tu)
}
impl Kombinacija {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        Kombinacija { tajna: std::array::from_fn(|_| r.br(6)), redovi: vec![], unos: vec![], kursor: None, kraj: None, zadatak, otkriveno: false, potezi: 0, zvuk: 0 }
    }
    fn izbor(i: usize) -> Polje {
        (330.0 + 58.0 * (i % 3) as f32, 62.0 + 58.0 * (i / 3) as f32, 48.0, 48.0)
    }
    const BRISI: Polje = (324.0, 188.0, 84.0, 34.0);
    const PROVERI: Polje = (416.0, 188.0, 90.0, 34.0);
    fn mesto(red: usize, i: usize) -> Polje {
        (30.0 + 38.0 * i as f32, 10.0 + 35.5 * red as f32, 31.0, 31.0)
    }
    fn radi(&self) -> bool {
        self.kraj.is_none()
    }
    fn stavi(&mut self, i: usize) -> Ishod {
        if self.unos.len() == 4 {
            return Ishod::Nista;
        }
        self.unos.push(i);
        self.zvuk = zvuk::KUGLICA;
        Ishod::Izbor
    }
    fn skini(&mut self) -> Ishod {
        self.zvuk = zvuk::PLOCICA;
        if self.unos.pop().is_some() { Ishod::Izbor } else { Ishod::Nista }
    }
    fn proveri(&mut self) -> Ishod {
        let Ok(p) = <[usize; 4]>::try_from(self.unos.clone()) else { return Ishod::Nista };
        let (a, b) = oceni(&self.tajna, &p);
        self.redovi.push((p, a, b));
        self.unos.clear();
        self.potezi += 1;
        if a == 4 {
            (self.kraj, self.zvuk) = (Some(true), zvuk::TACNO);
            return Ishod::Reseno;
        }
        if self.redovi.len() == POKUSAJA {
            (self.kraj, self.zvuk) = (Some(false), zvuk::NETACNO);
            return Ishod::Propalo;
        }
        self.zvuk = zvuk::SPUSTI;
        Ishod::Potez
    }
}
impl Zadatak for Kombinacija {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj boju ili dugme"), (K::Ok, match self.kursor { Some(6) => "obriši poslednji", Some(7) => "proveri kombinaciju", _ => "stavi kliker" })]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        if let Some(i) = (0..6).find(|i| u(Self::izbor(*i), x, y)) {
            return self.stavi(i);
        }
        if u(Self::BRISI, x, y) {
            return self.skini();
        }
        if u(Self::PROVERI, x, y) { self.proveri() } else { Ishod::Nista }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.radi() && ((0..6).any(|i| self.unos.len() < 4 && u(Self::izbor(i), x, y)) || !self.unos.is_empty() && u(Self::BRISI, x, y) || self.unos.len() == 4 && u(Self::PROVERI, x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        let polja: Vec<(usize, Polje)> = (0..6).map(|i| (i, Self::izbor(i))).chain([(6, Self::BRISI), (7, Self::PROVERI)]).collect();
        match t {
            Taster::Slovo(c @ '1'..='6') => self.stavi(c as usize - '1' as usize),
            Taster::Brisi => self.skini(),
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.kursor = pomeri_fokus(&polja, self.kursor, dx, dy);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => match self.kursor {
                Some(i @ 0..6) => {
                    let r = self.stavi(i);
                    if self.unos.len() == 4 {
                        self.kursor = Some(7);
                    }
                    r
                }
                Some(6) => self.skini(),
                Some(7) => {
                    let r = self.proveri();
                    if self.radi() {
                        self.kursor = Some(0);
                    }
                    r
                }
                _ => self.proveri(),
            },
            _ => Ishod::Nista,
        }
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        match self.kraj {
            Some(false) if !self.zadatak => "Nema više pokušaja. Ovo je bila kombinacija.".into(),
            _ => String::new(),
        }
    }
    fn reseno(&self) -> bool {
        self.kraj == Some(true)
    }
    fn rezultat(&self) -> u32 {
        self.potezi
    }
    fn nastavi(&mut self) {
        // sledeci vidi poslednjih sest pokusaja i ima mesta za jos dva
        let n = self.redovi.len().saturating_sub(POKUSAJA - 2);
        self.redovi.drain(..n);
        self.kraj = None;
        self.unos.clear();
    }
    fn otkrij(&mut self) {
        (self.otkriveno, self.kraj) = (true, self.kraj.or(Some(false)));
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_U", PUNO);
        for red in 0..POKUSAJA {
            let na_redu = red == self.redovi.len() && self.radi();
            kutija(o, m, (24.0, 7.0 + 35.5 * red as f32, 256.0, 36.0), if na_redu { [255, 244, 170] } else { [226, 214, 160] }, [150, 120, 60], 1.5);
            for i in 0..4 {
                let p = Self::mesto(red, i);
                match self.redovi.get(red).map(|r| r.0[i]).or(self.unos.get(i).copied().filter(|_| na_redu)) {
                    Some(b) => m.slika(o, KLIKERI[b], p),
                    None => m.slika(o, "RUPA", (p.0 + 5.0, p.1 + 5.0, 21.0, 21.0)),
                }
            }
            if let Some((_, a, b)) = self.redovi.get(red) {
                for i in 0..a + b {
                    m.slika(o, if i < *a { "TACKA" } else { "TACKA_B" }, (192.0 + 20.0 * i as f32, 16.0 + 35.5 * red as f32, 17.0, 17.0));
                }
            }
        }
        if self.kraj == Some(false) && (!self.zadatak || self.otkriveno) || self.kraj == Some(true) {
            m.tekst(o, "Tražena kombinacija", (300.0, 60.0, 215.0, 30.0), 23.0, CRV);
            for (i, b) in self.tajna.iter().enumerate() {
                m.slika(o, KLIKERI[*b], (312.0 + 48.0 * i as f32, 100.0, 44.0, 44.0));
            }
        } else {
            m.tekst(o, "Izaberi klikere", (300.0, 24.0, 215.0, 28.0), 23.0, LJUB);
            for (i, ime) in KLIKERI.iter().enumerate() {
                m.slika(o, ime, Self::izbor(i));
            }
            m.dugme(o, Self::BRISI, "Obriši", 20.0, if self.unos.is_empty() { "SIV" } else { "NAR" });
            m.dugme(o, Self::PROVERI, "Proveri", 20.0, if self.unos.len() == 4 { "ZEL" } else { "SIV" });
            if let Some(k) = self.kursor {
                let p = if k < 6 { Self::izbor(k) } else if k == 6 { Self::BRISI } else { Self::PROVERI };
                m.okvir(o, [255, 210, 0], (p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0), 3.0);
            }
        }
        m.slika(o, "TACKA", (302.0, 236.0, 15.0, 15.0));
        m.pasus(o, "prava boja na pravom mestu", 322.0, 234.0, 190.0, 16.0, LJUB);
        m.slika(o, "TACKA_B", (302.0, 260.0, 15.0, 15.0));
        m.pasus(o, "prava boja na pogrešnom mestu", 322.0, 258.0, 190.0, 16.0, LJUB);
    }
}

// ------------------------------------------------------------ Dobij zadati broj

pub struct Broj {
    cilj: i64,
    poceo: Vec<i64>,
    v: Vec<Option<i64>>,
    pre: Vec<(Vec<Option<i64>>, String)>,
    /// zapis poslednjih racuna
    racun: Vec<String>,
    a: Option<usize>,
    znak: Option<usize>,
    kursor: Option<usize>,
    t: f32,
    resenje: String,
    otkriveno: bool,
    zvuk: u8,
}
const ZNACI: [&str; 4] = ["+", "–", "×", "÷"];
fn racunaj(a: i64, z: usize, b: i64) -> Option<i64> {
    match z {
        0 => Some(a + b),
        1 => (a > b).then_some(a - b),
        2 => Some(a * b),
        _ => (b > 0 && a % b == 0).then(|| a / b),
    }
}
impl Broj {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let n = if zadatak { 5 } else { 6 };
        loop {
            let mut v: Vec<i64> = (0..n - 2).map(|_| 1 + r.br(9) as i64).collect();
            v.push([10, 15, 20][r.br(3)]);
            v.push([25, 50, 75, 100][r.br(4)]);
            // cilj nastaje pravim racunom od bar cetiri broja, pa resenje sigurno postoji
            let mut c: Vec<(i64, String)> = v.iter().map(|x| (*x, x.to_string())).collect();
            r.promesaj(&mut c);
            let (mut s, mut koraka) = (vec![], 0);
            while c.len() > 1 && koraka < n - 1 {
                let (i, j, z) = (r.br(c.len()), r.br(c.len()), [0, 1, 2, 2, 3, 0][r.br(6)]);
                if i == j {
                    continue;
                }
                let Some(x) = racunaj(c[i].0, z, c[j].0).filter(|x| *x < 1500) else {
                    if r.br(12) == 0 { break } else { continue }
                };
                s.push(format!("{} {} {} = {x}", c[i].0, ZNACI[z], c[j].0));
                c[i] = (x, String::new());
                c.remove(j);
                koraka += 1;
                let k = if i > j { i - 1 } else { i };
                if koraka >= 3 && (100..1000).contains(&c[k].0) && !v.contains(&c[k].0) {
                    // racuni koji ne ucestvuju u cilju nisu smetnja: i sa njima je resenje ispravno
                    return Broj { cilj: c[k].0, v: v.iter().copied().map(Some).collect(), poceo: v, pre: vec![], racun: vec![], a: None, znak: None, kursor: None, t: 0.0, resenje: s.join(",  "), otkriveno: false, zvuk: 0 };
                }
            }
        }
    }
    fn polje(&self, i: usize) -> Polje {
        let n = self.v.len() as f32;
        ((SIRINA - n * 76.0 + 8.0) / 2.0 + 76.0 * i as f32, 104.0, 68.0, 50.0)
    }
    fn znak_polje(i: usize) -> Polje {
        (86.0 + 62.0 * i as f32, 168.0, 54.0, 44.0)
    }
    const VRATI: Polje = (344.0, 170.0, 100.0, 40.0);
    fn gotovo(&self) -> bool {
        self.v.contains(&Some(self.cilj))
    }
}
impl Zadatak for Broj {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj broj ili znak"), (K::Ok, "uzmi")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        self.zvuk = zvuk::PLOCICA;
        if u(Self::VRATI, x, y) {
            if self.a.take().is_none() {
                if let Some((v, _)) = self.pre.pop() {
                    self.v = v;
                    self.racun.pop();
                }
            }
            self.znak = None;
            return Ishod::Izbor;
        }
        if let Some(z) = (0..4).find(|z| u(Self::znak_polje(*z), x, y)) {
            self.znak = Some(z);
            return Ishod::Izbor;
        }
        let i = (0..self.v.len()).find(|i| u(self.polje(*i), x, y)).unwrap();
        let (Some(a), Some(z)) = (self.a, self.znak) else {
            self.a = if self.a == Some(i) { None } else { Some(i) };
            return Ishod::Izbor;
        };
        if a == i {
            (self.a, self.znak) = (None, None);
            return Ishod::Izbor;
        }
        let (x, y) = (self.v[a].unwrap(), self.v[i].unwrap());
        let Some(c) = racunaj(x, z, y).filter(|c| *c < 100_000) else {
            self.zvuk = zvuk::NETACNO;
            self.znak = None;
            return Ishod::NeMoze;
        };
        self.pre.push((self.v.clone(), String::new()));
        self.racun.push(format!("{x} {} {y} = {c}", ZNACI[z]));
        self.v[a] = None;
        self.v[i] = Some(c);
        (self.a, self.znak) = (Some(i), None);
        self.zvuk = zvuk::SPUSTI;
        if c == self.cilj {
            self.zvuk = zvuk::TACNO;
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        !self.gotovo()
            && !self.otkriveno
            && ((0..self.v.len()).any(|i| self.v[i].is_some() && u(self.polje(i), x, y)) || self.a.is_some() && (0..4).any(|z| u(Self::znak_polje(z), x, y)) || (self.a.is_some() || !self.pre.is_empty()) && u(Self::VRATI, x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.gotovo() || self.otkriveno {
            return Ishod::Nista;
        }
        let n = self.v.len();
        let mut polja: Vec<(usize, Polje)> = (0..n).filter(|i| self.v[*i].is_some()).map(|i| (i, self.polje(i))).collect();
        if self.a.is_some() {
            polja.extend((0..4).map(|z| (n + z, Self::znak_polje(z))));
        }
        if self.a.is_some() || !self.pre.is_empty() {
            polja.push((n + 4, Self::VRATI));
        }
        match t {
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.kursor = pomeri_fokus(&polja, self.kursor, dx, dy);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => {
                let Some(id) = self.kursor.filter(|k| polja.iter().any(|(i, _)| i == k)).or_else(|| polja.first().map(|x| x.0)) else { return Ishod::Nista };
                self.kursor = Some(id);
                let p = polja.iter().find(|(i, _)| *i == id).unwrap().1;
                let r = self.klik(p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
                // posle izbora prvog broja skoci na znak, posle znaka na slobodan drugi broj
                if id < n && self.a.is_some() && self.znak.is_none() {
                    self.kursor = Some(n);
                } else if id >= n && id < n + 4 && self.znak.is_some() {
                    self.kursor = (0..n).find(|i| self.v[*i].is_some() && Some(*i) != self.a);
                } else if self.kursor.is_some_and(|k| k < n && self.v[k].is_none()) {
                    self.kursor = (0..n).find(|i| self.v[*i].is_some());
                }
                r
            }
            _ => Ishod::Nista,
        }
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if !self.gotovo() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        match (self.a, self.znak) {
            _ if self.zvuk == zvuk::NETACNO => "Dozvoljeni su samo celi pozitivni brojevi.".into(),
            (None, _) => "Izaberi prvi broj.".into(),
            (_, None) => "Izaberi računsku radnju.".into(),
            _ => "Izaberi drugi broj.".into(),
        }
    }
    fn reseno(&self) -> bool {
        self.gotovo()
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn nastavi(&mut self) {
        (self.a, self.znak) = (None, None);
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
        self.v = self.poceo.iter().copied().map(Some).collect();
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_U", PUNO);
        m.tekst(o, "Dobij broj", (20.0, 16.0, 200.0, 60.0), 34.0, LJUB);
        kutija(o, m, (220.0, 14.0, 150.0, 66.0), [30, 20, 40], [255, 174, 64], 3.0);
        m.tekst(o, &self.cilj.to_string(), (224.0, 14.0, 142.0, 66.0), 54.0, [255, 90, 60]);
        for (i, x) in self.v.iter().enumerate() {
            let p = self.polje(i);
            match x {
                Some(x) => m.dugme(o, p, &x.to_string(), 32.0, if *x == self.cilj { "ZEL" } else if self.a == Some(i) { "ZUT" } else { "PLA" }),
                None => m.dugme(o, p, "", 10.0, "SIV"),
            }
        }
        for (z, t) in ZNACI.iter().enumerate() {
            m.dugme(o, Self::znak_polje(z), t, 34.0, if self.znak == Some(z) { "ZUT" } else if self.a.is_some() { "NAR" } else { "SIV" });
        }
        m.dugme(o, Self::VRATI, "Vrati", 23.0, if self.pre.is_empty() && self.a.is_none() { "SIV" } else { "CRV" });
        if let Some(k) = self.kursor.filter(|_| !self.gotovo() && !self.otkriveno) {
            let n = self.v.len();
            let p = if k < n { self.polje(k) } else if k < n + 4 { Self::znak_polje(k - n) } else { Self::VRATI };
            m.okvir(o, [255, 210, 0], (p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0), 3.0);
        }
        kutija(o, m, (30.0, 226.0, 465.0, 60.0), PAPIR, IVICA, 1.5);
        let t = if self.otkriveno { format!("Jedno rešenje: {}", self.resenje) } else { self.racun.join(",   ") };
        let (x, y, w, h) = m.polje((40.0, 230.0, 445.0, 52.0));
        pasus_u(o, &t, (x, y, w, h), 21.0 * m.k, LJUB);
    }
}

// ------------------------------------------------------------ Rec od izmesanih slova i pogadjanje reci

/// Slova srpske latinice: lj, nj i dz su po jedno slovo.
pub fn slova_reci(t: &str) -> Vec<String> {
    let c: Vec<char> = t.to_uppercase().chars().collect();
    let (mut o, mut i) = (vec![], 0);
    while i < c.len() {
        let dva = i + 1 < c.len() && matches!((c[i], c[i + 1]), ('L' | 'N', 'J') | ('D', 'Ž'));
        o.push(c[i..i + 1 + dva as usize].iter().collect());
        i += 1 + dva as usize;
    }
    o
}
fn recnik() -> Vec<(Vec<String>, &'static str)> {
    include_str!("podaci/reci.txt").lines().filter_map(|l| l.split_once('|')).map(|(r, o)| (slova_reci(r), o)).collect()
}
pub struct Rec {
    svi: Vec<(Vec<String>, &'static str)>,
    red: Vec<usize>,
    r: Slucaj,
    krug: usize,
    /// izmesana slova i redosled kojim su stavljena
    slova: Vec<String>,
    unos: Vec<usize>,
    kursor: Option<usize>,
    t: f32,
    pauza: f32,
    kraj: bool,
    zadatak: bool,
    otkriveno: bool,
    zvuk: u8,
}
const RECI: usize = 5;
impl Rec {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let svi: Vec<_> = recnik().into_iter().filter(|x| x.0.len() <= 9).collect();
        let mut red: Vec<usize> = (0..svi.len()).collect();
        r.promesaj(&mut red);
        red.truncate(if zadatak { 1 } else { RECI });
        let mut s = Rec { svi, red, r, krug: 0, slova: vec![], unos: vec![], kursor: None, t: 0.0, pauza: 0.0, kraj: false, zadatak, otkriveno: false, zvuk: 0 };
        s.postavi();
        s
    }
    fn rec(&self) -> &(Vec<String>, &'static str) {
        &self.svi[self.red[self.krug]]
    }
    fn postavi(&mut self) {
        self.slova = self.rec().0.clone();
        while self.slova == self.rec().0 {
            self.r.promesaj(&mut self.slova);
        }
        self.unos.clear();
    }
    fn red_polja(n: usize, y: f32) -> impl Fn(usize) -> Polje {
        let w = (480.0 / n as f32 - 6.0).min(52.0);
        move |i| ((SIRINA - n as f32 * (w + 6.0) + 6.0) / 2.0 + i as f32 * (w + 6.0), y, w, 52.0)
    }
    const MESAJ: Polje = (270.0, 244.0, 110.0, 36.0);
    const BRISI: Polje = (145.0, 244.0, 110.0, 36.0);
    fn radi(&self) -> bool {
        !self.kraj && self.pauza <= 0.0
    }
    fn stavi(&mut self, i: usize) -> Ishod {
        self.unos.push(i);
        self.zvuk = zvuk::PLOCICA;
        if self.unos.len() < self.slova.len() {
            return Ishod::Izbor;
        }
        if !self.unos.iter().map(|i| &self.slova[*i]).eq(self.rec().0.iter()) {
            self.zvuk = zvuk::NETACNO;
            return Ishod::NeMoze;
        }
        self.zvuk = zvuk::TACNO;
        if self.krug + 1 == self.red.len() {
            self.kraj = true;
            return Ishod::Reseno;
        }
        self.pauza = 1.0;
        Ishod::Potez
    }
    fn skini(&mut self) -> Ishod {
        self.zvuk = zvuk::PLOCICA;
        if self.unos.pop().is_some() { Ishod::Izbor } else { Ishod::Nista }
    }
}
impl Zadatak for Rec {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj slovo"), (K::Ok, "premesti slovo")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        let n = self.slova.len();
        if let Some(i) = (0..n).find(|i| u(Self::red_polja(n, 176.0)(*i), x, y)) {
            return self.stavi(i);
        }
        if let Some(i) = (0..self.unos.len()).find(|i| u(Self::red_polja(n, 104.0)(*i), x, y)) {
            self.unos.remove(i);
            self.zvuk = zvuk::PLOCICA;
            return Ishod::Izbor;
        }
        if u(Self::BRISI, x, y) {
            return self.skini();
        }
        self.unos.clear();
        self.r.promesaj(&mut self.slova);
        self.zvuk = zvuk::PLOCICA;
        Ishod::Izbor
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        let n = self.slova.len();
        self.radi()
            && ((0..n).any(|i| !self.unos.contains(&i) && u(Self::red_polja(n, 176.0)(i), x, y))
                || (0..self.unos.len()).any(|i| u(Self::red_polja(n, 104.0)(i), x, y))
                || !self.unos.is_empty() && u(Self::BRISI, x, y)
                || u(Self::MESAJ, x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        let n = self.slova.len();
        let mut polja: Vec<(usize, Polje)> = (0..n).filter(|i| !self.unos.contains(i)).map(|i| (i, Self::red_polja(n, 176.0)(i))).collect();
        polja.extend((0..self.unos.len()).map(|i| (100 + i, Self::red_polja(n, 104.0)(i))));
        if !self.unos.is_empty() {
            polja.push((200, Self::BRISI));
        }
        polja.push((201, Self::MESAJ));
        match t {
            Taster::Brisi => self.skini(),
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.kursor = pomeri_fokus(&polja, self.kursor, dx, dy);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => {
                let Some(id) = self.kursor.filter(|k| polja.iter().any(|(i, _)| i == k)).or_else(|| polja.first().map(|x| x.0)) else { return Ishod::Nista };
                self.kursor = Some(id);
                let p = polja.iter().find(|(i, _)| *i == id).unwrap().1;
                let r = self.klik(p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
                if id < n {
                    self.kursor = (0..n).find(|i| !self.unos.contains(i)).or(Some(200));
                }
                r
            }
            Taster::Slovo(c) => {
                // kad otkucano slovo pocinje i dvoslov (N i NJ), prednost ima ono koje je tacno na tom mestu
                let c = c.to_uppercase().next().unwrap();
                let k: Vec<usize> = (0..self.slova.len()).filter(|i| !self.unos.contains(i) && self.slova[*i].starts_with(c)).collect();
                let pravo = self.rec().0.get(self.unos.len()).cloned();
                match k.iter().find(|i| Some(&self.slova[**i]) == pravo.as_ref()).or(k.first()) {
                    Some(i) => self.stavi(*i),
                    None => Ishod::Nista,
                }
            }
            _ => Ishod::Nista,
        }
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if self.pauza > 0.0 {
            self.pauza -= dt;
            if self.pauza <= 0.0 {
                self.krug += 1;
                self.postavi();
            }
        } else if !self.kraj {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        if self.unos.len() == self.slova.len() && self.radi() {
            "To nije ta reč.".into()
        } else if self.zadatak {
            String::new()
        } else {
            format!("Reč {} od {}", self.krug + 1, self.red.len())
        }
    }
    fn reseno(&self) -> bool {
        self.kraj && !self.otkriveno
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn nastavi(&mut self) {
        self.unos.clear();
    }
    fn otkrij(&mut self) {
        (self.otkriveno, self.kraj) = (true, true);
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_Z", PUNO);
        m.tekst(o, "Složi reč od svih slova", (20.0, 12.0, 485.0, 30.0), 25.0, LJUB);
        m.tekst(o, &format!("Trag: {}", self.rec().1), (20.0, 54.0, 485.0, 34.0), 27.0, CRV);
        let n = self.slova.len();
        let puna = self.unos.len() == n;
        for i in 0..n {
            let (p, q) = (Self::red_polja(n, 104.0)(i), Self::red_polja(n, 176.0)(i));
            let t = if self.otkriveno { Some(&self.rec().0[i]) } else { self.unos.get(i).map(|k| &self.slova[*k]) };
            kutija(o, m, p, if t.is_none() { [200, 240, 225] } else if puna && self.radi() { [255, 190, 190] } else if puna { [190, 255, 190] } else { PAPIR }, IVICA, 2.0);
            if let Some(t) = t {
                m.tekst(o, t, (p.0 + 3.0, p.1, p.2 - 6.0, p.3), 38.0, LJUB);
            }
            if !self.unos.contains(&i) && !self.otkriveno {
                kutija(o, m, q, [255, 214, 90], [150, 90, 20], 2.0);
                m.tekst(o, &self.slova[i], (q.0 + 3.0, q.1, q.2 - 6.0, q.3), 38.0, TAMNO);
            }
        }
        m.dugme(o, Self::BRISI, "Obriši", 21.0, if self.unos.is_empty() { "SIV" } else { "NAR" });
        m.dugme(o, Self::MESAJ, "Promešaj", 21.0, "PLA");
        if let Some(k) = self.kursor.filter(|_| self.radi()) {
            let p = if k < n && !self.unos.contains(&k) {
                Some(Self::red_polja(n, 176.0)(k))
            } else if k >= 100 && k < 100 + self.unos.len() {
                Some(Self::red_polja(n, 104.0)(k - 100))
            } else if k == 200 {
                Some(Self::BRISI)
            } else if k == 201 {
                Some(Self::MESAJ)
            } else {
                None
            };
            if let Some(p) = p {
                m.okvir(o, [255, 210, 0], (p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0), 3.0);
            }
        }
    }
}

pub struct Pogodi {
    svi: Vec<(Vec<String>, &'static str)>,
    red: Vec<usize>,
    krug: usize,
    birana: Vec<usize>,
    kursor: Option<usize>,
    zivota: usize,
    bodovi: u32,
    pauza: f32,
    kraj: Option<bool>,
    zadatak: bool,
    otkriveno: bool,
    zvuk: u8,
}
const AZBUKA: [&str; 30] = ["A", "B", "C", "Č", "Ć", "D", "DŽ", "Đ", "E", "F", "G", "H", "I", "J", "K", "L", "LJ", "M", "N", "NJ", "O", "P", "R", "S", "Š", "T", "U", "V", "Z", "Ž"];
const ZIVOTA: usize = 7;
impl Pogodi {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let svi = recnik();
        let mut red: Vec<usize> = (0..svi.len()).collect();
        r.promesaj(&mut red);
        red.truncate(if zadatak { 1 } else { RECI });
        Pogodi { svi, red, krug: 0, birana: vec![], kursor: None, zivota: ZIVOTA, bodovi: 0, pauza: 0.0, kraj: None, zadatak, otkriveno: false, zvuk: 0 }
    }
    fn rec(&self) -> &(Vec<String>, &'static str) {
        &self.svi[self.red[self.krug]]
    }
    fn polje(i: usize) -> Polje {
        (30.0 + 46.8 * (i % 10) as f32, 172.0 + 40.0 * (i / 10) as f32, 42.0, 35.0)
    }
    fn radi(&self) -> bool {
        self.kraj.is_none() && self.pauza <= 0.0
    }
    fn pogadjaj(&mut self, i: usize) -> Ishod {
        if !self.radi() || self.birana.contains(&i) {
            return Ishod::Nista;
        }
        self.birana.push(i);
        let ima = self.rec().0.iter().any(|s| s == AZBUKA[i]);
        self.zvuk = if ima { zvuk::KUGLICA } else { zvuk::NETACNO };
        if !ima {
            self.zivota -= 1;
        }
        let cela = self.rec().0.iter().all(|s| self.birana.iter().any(|b| AZBUKA[*b] == s));
        if !cela && self.zivota > 0 {
            return if ima { Ishod::Potez } else { Ishod::NeMoze };
        }
        self.bodovi += self.zivota as u32;
        if cela {
            self.zvuk = zvuk::TACNO;
        }
        if self.krug + 1 == self.red.len() {
            self.kraj = Some(cela);
            return if cela || !self.zadatak { Ishod::Reseno } else { Ishod::Propalo };
        }
        self.pauza = 1.8;
        if cela { Ishod::Potez } else { Ishod::NeMoze }
    }
}
impl Zadatak for Pogodi {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj slovo"), (K::Ok, "pogađaj")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        (0..30).find(|i| u(Self::polje(*i), x, y)).map_or(Ishod::Nista, |i| self.pogadjaj(i))
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.radi() && (0..30).any(|i| !self.birana.contains(&i) && u(Self::polje(i), x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        let k = self.kursor.unwrap_or(0);
        let (x, y) = (k % 10, k / 10);
        match t {
            Taster::Slovo(c) => {
                let c = c.to_uppercase().to_string();
                AZBUKA.iter().position(|a| *a == c).map_or(Ishod::Nista, |i| self.pogadjaj(i))
            }
            Taster::Levo => {
                self.kursor = Some(y * 10 + (x + 9) % 10);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Desno => {
                self.kursor = Some(y * 10 + (x + 1) % 10);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Gore => {
                self.kursor = Some(((y + 2) % 3) * 10 + x);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Dole => {
                self.kursor = Some(((y + 1) % 3) * 10 + x);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some(k);
                self.pogadjaj(k)
            }
            _ => Ishod::Nista,
        }
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if self.pauza > 0.0 {
            self.pauza -= dt;
            if self.pauza <= 0.0 {
                self.krug += 1;
                self.zivota = ZIVOTA;
                self.birana.clear();
            }
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        if self.zadatak { String::new() } else { format!("Reč {} od {}", self.krug + 1, self.red.len()) }
    }
    fn reseno(&self) -> bool {
        self.kraj.is_some_and(|k| k || !self.zadatak)
    }
    fn rezultat(&self) -> u32 {
        self.bodovi
    }
    fn nastavi(&mut self) {
        // sledeci igrac ima bar tri promasaja
        self.zivota = self.zivota.max(3);
        self.kraj = None;
    }
    fn otkrij(&mut self) {
        (self.otkriveno, self.kraj) = (true, Some(false));
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_P", PUNO);
        for i in 0..ZIVOTA {
            m.slika(o, if i < self.zivota { "KLIK_R" } else { "RUPA" }, (150.0 + 32.0 * i as f32, 10.0, 28.0, 28.0));
        }
        m.tekst(o, &format!("Trag: {}", self.rec().1), (20.0, 44.0, 485.0, 30.0), 24.0, CRV);
        let s = &self.rec().0;
        let w = (480.0 / s.len() as f32).min(48.0);
        for (i, t) in s.iter().enumerate() {
            let p = ((SIRINA - w * s.len() as f32) / 2.0 + w * i as f32 + 2.0, 88.0, w - 4.0, 56.0);
            kutija(o, m, p, PAPIR, IVICA, 2.0);
            let ima = self.birana.iter().any(|b| AZBUKA[*b] == t);
            let vidi = ima || self.otkriveno || !self.zadatak && self.zivota == 0;
            if vidi {
                m.tekst(o, t, p, 40.0, if ima { LJUB } else { CRV });
            }
        }
        for (i, t) in AZBUKA.iter().enumerate() {
            let b = if !self.birana.contains(&i) { "PLA" } else if s.iter().any(|x| x == t) { "ZEL" } else { "SIV" };
            let p = Self::polje(i);
            m.dugme(o, p, t, 23.0, if self.radi() && self.kursor == Some(i) { "ZUT" } else { b });
        }
    }
}

// ------------------------------------------------------------ Nadji razlike

const STVARI: [&str; 16] = ["KLIK_R", "KLIK_B", "KLIK_G", "KLIK_Y", "KLIK_M", "LIK_M1", "LIK_Z1", "LIK_M2", "LIK_Z2", "CAMAC", "SAH_BN", "SAH_CN", "SAH_BR", "SAH_CQ", "BROD", "SAH_BB"];
pub struct Razlike {
    /// slika, x, y, velicina; leva i desna strana
    a: Vec<(usize, f32, f32, f32)>,
    b: Vec<Option<(usize, f32, f32, f32)>>,
    razlike: Vec<usize>,
    nadjeno: Vec<usize>,
    kursor: Option<(f32, f32)>,
    t: f32,
    otkriveno: bool,
    zvuk: u8,
}
impl Razlike {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        let mut a: Vec<(usize, f32, f32, f32)> = vec![];
        let mut proba = 0;
        while a.len() < 24 && proba < 4000 {
            proba += 1;
            let v = 26.0 + r.br(18) as f32;
            let p = (r.br(STVARI.len()), 6.0 + r.br(((236.0 - v) * 4.0) as usize) as f32 / 4.0, 6.0 + r.br(((252.0 - v) * 4.0) as usize) as f32 / 4.0, v);
            if a.iter().all(|q| (p.1 + v / 2.0 - q.1 - q.3 / 2.0).hypot(p.2 + v / 2.0 - q.2 - q.3 / 2.0) > (v + q.3) * 0.55) {
                a.push(p);
            }
        }
        let mut k: Vec<usize> = (0..a.len()).collect();
        r.promesaj(&mut k);
        k.truncate(if zadatak { 3 } else { 5 });
        let mut b: Vec<_> = a.iter().copied().map(Some).collect();
        for (n, i) in k.iter().enumerate() {
            let s = a[*i];
            b[*i] = match n % 3 {
                0 => None,
                1 => Some(((s.0 + 1 + r.br(STVARI.len() - 1)) % STVARI.len(), s.1, s.2, s.3)),
                // smanjena, ali oko istog sredista
                _ => Some((s.0, s.1 + s.3 * 0.17, s.2 + s.3 * 0.17, s.3 * 0.66)),
            };
        }
        Razlike { a, b, razlike: k, nadjeno: vec![], kursor: None, t: 0.0, otkriveno: false, zvuk: 0 }
    }
    const LEVA: Polje = (12.0, 24.0, 246.0, 262.0);
    const DESNA: Polje = (267.0, 24.0, 246.0, 262.0);
    fn nadji(&self, x: f32, y: f32) -> Option<Option<usize>> {
        let s = [Self::LEVA, Self::DESNA].into_iter().find(|s| u(*s, x, y))?;
        let (x, y) = (x - s.0, y - s.1);
        Some(self.razlike.iter().copied().find(|i| {
            let q = self.a[*i];
            !self.nadjeno.contains(i) && u((q.1 - 4.0, q.2 - 4.0, q.3 + 8.0, q.3 + 8.0), x, y)
        }))
    }
}
impl Zadatak for Razlike {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "pomeraj pokazivač"), (K::Ok, "ovde je razlika")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if self.reseno() || self.otkriveno {
            return Ishod::Nista;
        }
        match self.nadji(x, y) {
            Some(Some(i)) => {
                self.nadjeno.push(i);
                self.zvuk = zvuk::TACNO;
                if self.reseno() { Ishod::Reseno } else { Ishod::Potez }
            }
            Some(None) => {
                self.t += 5.0;
                self.zvuk = zvuk::NETACNO;
                Ishod::NeMoze
            }
            None => Ishod::Nista,
        }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        // pokazivac ne sme da oda gde je razlika
        !self.reseno() && !self.otkriveno && self.nadji(x, y).is_some()
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.reseno() || self.otkriveno {
            return Ishod::Nista;
        }
        let (mut x, mut y) = self.kursor.unwrap_or((Self::LEVA.2 / 2.0, Self::LEVA.3 / 2.0));
        let korak = 14.0;
        match t {
            Taster::Levo => x = (x - korak).max(8.0),
            Taster::Desno => x = (x + korak).min(Self::LEVA.2 - 8.0),
            Taster::Gore => y = (y - korak).max(8.0),
            Taster::Dole => y = (y + korak).min(Self::LEVA.3 - 8.0),
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some((x, y));
                return self.klik(Self::LEVA.0 + x, Self::LEVA.1 + y);
            }
            _ => return Ishod::Nista,
        }
        self.kursor = Some((x, y));
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if !self.reseno() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        let t = format!("Nađeno {} od {}", self.nadjeno.len(), self.razlike.len());
        if self.zvuk == zvuk::NETACNO { format!("{t}. Promašaj nosi 5 sekundi!") } else { t }
    }
    fn reseno(&self) -> bool {
        self.nadjeno.len() == self.razlike.len()
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_L", PUNO);
        m.tekst(o, &format!("Nađi razlike: {} od {}", self.nadjeno.len(), self.razlike.len()), (20.0, 3.0, 485.0, 20.0), 18.0, LJUB);
        for (j, s) in [Self::LEVA, Self::DESNA].into_iter().enumerate() {
            kutija(o, m, s, [236, 246, 214], IVICA, 2.0);
            for i in 0..self.a.len() {
                if let Some((k, x, y, v)) = if j == 0 { Some(self.a[i]) } else { self.b[i] } {
                    let h = if STVARI[k] == "CAMAC" { v * 0.44 } else { v };
                    m.slika(o, STVARI[k], (s.0 + x, s.1 + y + (v - h) / 2.0, v, h));
                }
                let nadjena = self.nadjeno.contains(&i);
                if nadjena || self.otkriveno && self.razlike.contains(&i) {
                    let q = self.a[i];
                    m.okvir(o, if nadjena { [20, 170, 70] } else { [230, 30, 60] }, (s.0 + q.1 - 4.0, s.1 + q.2 - 4.0, q.3 + 8.0, q.3 + 8.0), 3.0);
                }
            }
            if let Some((cx, cy)) = self.kursor.filter(|_| !self.reseno() && !self.otkriveno) {
                m.okvir(o, [255, 200, 0], (s.0 + cx - 12.0, s.1 + cy - 12.0, 24.0, 24.0), 2.5);
                m.boja(o, [230, 30, 60], (s.0 + cx - 2.0, s.1 + cy - 2.0, 4.0, 4.0));
            }
        }
    }
}

// ------------------------------------------------------------ Sudoku

pub struct Sudoku {
    /// 9 (kvadrati 3x3) ili 6 (3 sirine, 2 visine)
    n: usize,
    resenje: Vec<u8>,
    dato: Vec<bool>,
    v: Vec<u8>,
    izabrano: Option<usize>,
    /// izbor cifre daljinskim (0..n su cifre 1..=n, n je Obrisi)
    bira_cifru: Option<usize>,
    t: f32,
    otkriveno: bool,
    zvuk: u8,
}
fn sudoku_moze(v: &[u8], n: usize, i: usize, c: u8) -> bool {
    let (x, y, bw, bh) = (i % n, i / n, 3, n / 3);
    (0..n).all(|k| v[y * n + k] != c && v[k * n + x] != c && v[(y / bh * bh + k / bw) * n + x / bw * bw + k % bw] != c)
}
/// Broj resenja, najvise do `naj`; popunjava polje sa najmanje mogucnosti.
fn sudoku_resi(v: &mut Vec<u8>, n: usize, naj: usize, r: &mut Option<Slucaj>) -> usize {
    let mut naji: Option<(usize, Vec<u8>)> = None;
    for i in 0..n * n {
        if v[i] == 0 {
            let m: Vec<u8> = (1..=n as u8).filter(|c| sudoku_moze(v, n, i, *c)).collect();
            if naji.as_ref().is_none_or(|x| m.len() < x.1.len()) {
                naji = Some((i, m));
            }
        }
    }
    let Some((i, mut m)) = naji else { return 1 };
    if let Some(r) = r {
        r.promesaj(&mut m);
    }
    let mut broj = 0;
    for c in m {
        v[i] = c;
        broj += sudoku_resi(v, n, naj - broj, r);
        if broj >= naj {
            if r.is_none() {
                v[i] = 0;
            }
            return broj;
        }
        v[i] = 0;
    }
    broj
}
impl Sudoku {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let n = if zadatak { 6 } else { 9 };
        let mut res = vec![0; n * n];
        let mut r = Some(Slucaj::new(seme));
        sudoku_resi(&mut res, n, 1, &mut r);
        let mut r = r.unwrap();
        let mut k: Vec<usize> = (0..n * n).collect();
        r.promesaj(&mut k);
        let mut v = res.clone();
        let ostavi = if n == 9 { 34 } else { 14 };
        for i in k {
            if v.iter().filter(|x| **x > 0).count() <= ostavi {
                break;
            }
            let c = std::mem::take(&mut v[i]);
            if sudoku_resi(&mut v.clone(), n, 2, &mut None) != 1 {
                v[i] = c;
            }
        }
        Sudoku { n, resenje: res, dato: v.iter().map(|x| *x > 0).collect(), v, izabrano: None, bira_cifru: None, t: 0.0, otkriveno: false, zvuk: 0 }
    }
    fn polje(&self, i: usize) -> Polje {
        let k = (276.0 / self.n as f32).floor();
        (18.0 + k * (i % self.n) as f32, 12.0 + k * (i / self.n) as f32, k, k)
    }
    fn cifra(&self, c: usize) -> Polje {
        (330.0 + 58.0 * (c % 3) as f32, 74.0 + 50.0 * (c / 3) as f32, 50.0, 42.0)
    }
    const BRISI: Polje = (338.0, 230.0, 150.0, 38.0);
    fn upisi(&mut self, c: u8) -> Ishod {
        let Some(i) = self.izabrano.filter(|i| !self.dato[*i]) else { return Ishod::Nista };
        self.v[i] = c;
        self.zvuk = zvuk::PLOCICA;
        if self.reseno() {
            self.zvuk = zvuk::TACNO;
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn sukob(&self, i: usize) -> bool {
        let c = self.v[i];
        let mut v = self.v.clone();
        v[i] = 0;
        c > 0 && !sudoku_moze(&v, self.n, i, c)
    }
}
impl Zadatak for Sudoku {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        if self.bira_cifru.is_some() { vec![(K::Strelice, "biraj broj"), (K::Ok, "upiši ga")] } else { vec![(K::Strelice, "biraj polje"), (K::Ok, "upiši broj")] }
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        if let Some(i) = (0..self.v.len()).find(|i| u(self.polje(*i), x, y)) {
            self.izabrano = Some(i);
            self.zvuk = 0;
            return Ishod::Izbor;
        }
        match (0..self.n).find(|c| u(self.cifra(*c), x, y)) {
            Some(c) => self.upisi(c as u8 + 1),
            None => self.upisi(0),
        }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        !self.reseno()
            && !self.otkriveno
            && ((0..self.v.len()).any(|i| !self.dato[i] && u(self.polje(i), x, y)) || self.izabrano.is_some() && ((0..self.n).any(|c| u(self.cifra(c), x, y)) || u(Self::BRISI, x, y)))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.reseno() || self.otkriveno {
            return Ishod::Nista;
        }
        if let Some(c) = self.bira_cifru {
            let mut polja: Vec<(usize, Polje)> = (0..self.n).map(|i| (i, self.cifra(i))).collect();
            polja.push((self.n, Self::BRISI));
            return match t {
                Taster::Slovo(ch) if ch.is_ascii_digit() && (ch as u8 - b'0') as usize <= self.n => {
                    self.bira_cifru = None;
                    self.upisi(ch as u8 - b'0')
                }
                Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                    let (dx, dy) = match t {
                        Taster::Levo => (-1.0, 0.0),
                        Taster::Desno => (1.0, 0.0),
                        Taster::Gore => (0.0, -1.0),
                        _ => (0.0, 1.0),
                    };
                    self.bira_cifru = pomeri_fokus(&polja, Some(c), dx, dy);
                    self.zvuk = 0;
                    Ishod::Izbor
                }
                Taster::Potvrda | Taster::Razmak => {
                    self.bira_cifru = None;
                    self.upisi(if c < self.n { c as u8 + 1 } else { 0 })
                }
                Taster::Brisi => {
                    self.bira_cifru = None;
                    self.upisi(0)
                }
                _ => Ishod::Nista,
            };
        }
        let (dx, dy) = match t {
            Taster::Slovo(c) if c.is_ascii_digit() && (c as u8 - b'0') as usize <= self.n => return self.upisi(c as u8 - b'0'),
            Taster::Brisi | Taster::Razmak => return self.upisi(0),
            Taster::Potvrda => {
                if self.izabrano.is_none() {
                    self.izabrano = (0..self.v.len()).find(|i| !self.dato[*i]);
                }
                if let Some(i) = self.izabrano {
                    let v = self.v[i];
                    self.bira_cifru = Some(if v > 0 { v as usize - 1 } else { 0 });
                    self.zvuk = 0;
                    return Ishod::Izbor;
                }
                return Ishod::Nista;
            }
            Taster::Levo => (self.n - 1, 0),
            Taster::Desno => (1, 0),
            Taster::Gore => (0, self.n - 1),
            Taster::Dole => (0, 1),
            _ => return Ishod::Nista,
        };
        // strelice idu na sledece prazno polje u tom pravcu
        let mut i = self.izabrano.unwrap_or(0);
        for _ in 0..self.n {
            i = (i / self.n + dy) % self.n * self.n + (i % self.n + dx) % self.n;
            if !self.dato[i] {
                self.izabrano = Some(i);
                break;
            }
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if !self.reseno() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        self.v == self.resenje
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn nastavi(&mut self) {
        self.izabrano = None;
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
        self.izabrano = None;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_P", PUNO);
        let k = self.polje(0).2;
        let w = k * self.n as f32;
        m.boja(o, [60, 30, 90], (15.0, 9.0, w + 6.0, w + 6.0));
        let izabrana = self.izabrano.map(|i| self.v[i]).filter(|c| *c > 0);
        for i in 0..self.v.len() {
            let (p, bh) = (self.polje(i), self.n / 3);
            let (x, y) = (i % self.n, i / self.n);
            let c = if self.otkriveno { self.resenje[i] } else { self.v[i] };
            let kvadrat = (x / 3 + y / bh) % 2 == 0;
            let b = if self.izabrano == Some(i) {
                [255, 224, 90]
            } else if izabrana == Some(c) {
                [196, 236, 255]
            } else if kvadrat {
                PAPIR
            } else {
                [238, 230, 248]
            };
            let (d, e) = (if x % 3 == 0 { 1.5 } else { 0.5 }, if y % bh == 0 { 1.5 } else { 0.5 });
            m.boja(o, b, (p.0 + d, p.1 + e, k - d - 0.5, k - e - 0.5));
            if c > 0 {
                let b = if self.dato[i] { [40, 20, 60] } else if if self.otkriveno { self.v[i] != c } else { self.sukob(i) } { [225, 20, 50] } else { [20, 90, 220] };
                m.tekst(o, &c.to_string(), p, k * 0.86, b);
            }
        }
        m.tekst(o, "Sudoku", (322.0, 14.0, 180.0, 44.0), 38.0, CRV);
        for c in 0..self.n {
            let b = if self.bira_cifru == Some(c) { "ZUT" } else if self.izabrano.is_some() { "PLA" } else { "SIV" };
            m.dugme(o, self.cifra(c), &(c + 1).to_string(), 29.0, b);
        }
        let b = if self.bira_cifru == Some(self.n) { "ZUT" } else if self.izabrano.is_some() { "NAR" } else { "SIV" };
        m.dugme(o, Self::BRISI, "Obriši", 23.0, b);
    }
}

// ------------------------------------------------------------ Ukrstenica

pub struct Opis {
    x: usize,
    y: usize,
    vodoravno: bool,
    rec: Vec<char>,
    opis: &'static str,
}
pub fn ukrstenice() -> Vec<(usize, usize, Vec<Opis>)> {
    include_str!("podaci/ukrstenice.txt")
        .split("\n\n")
        .filter_map(|t| {
            let mut l = t.trim().lines();
            let (sx, sy) = l.next()?.split_once(' ')?;
            let r = l
                .filter_map(|l| {
                    let mut d = l.splitn(5, ' ');
                    Some(Opis { x: d.next()?.parse().ok()?, y: d.next()?.parse().ok()?, vodoravno: d.next()? == "V", rec: d.next()?.chars().collect(), opis: d.next()? })
                })
                .collect();
            Some((sx.parse().ok()?, sy.parse().ok()?, r))
        })
        .collect()
}
pub struct Ukrstenica {
    sx: usize,
    sy: usize,
    r: Vec<Opis>,
    /// tacno i upisano slovo; None je crno polje
    p: Vec<Option<(char, Option<char>)>>,
    koja: usize,
    mesto: usize,
    t: f32,
    otkriveno: bool,
    zvuk: u8,
}
impl Ukrstenica {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let mut v = ukrstenice();
        let (sx, sy, mut r) = v.swap_remove((seme % 100_003) as usize % v.len());
        if zadatak {
            // za jedan zadatak dovoljna je prva rec i one koje je ukrstaju
            let polja = |a: &Opis| (0..a.rec.len()).map(|i| (a.x + i * a.vodoravno as usize, a.y + i * !a.vodoravno as usize)).collect::<Vec<_>>();
            let k = (0..r.len()).max_by_key(|i| polja(&r[*i]).iter().filter(|p| r.iter().enumerate().any(|(j, b)| j != *i && polja(b).contains(p))).count()).unwrap();
            let glavna = polja(&r[k]);
            r.retain(|a| polja(a).iter().any(|p| glavna.contains(p)));
        }
        let mut p = vec![None; sx * sy];
        for a in &r {
            for (i, c) in a.rec.iter().enumerate() {
                p[(a.y + i * !a.vodoravno as usize) * sx + a.x + i * a.vodoravno as usize] = Some((*c, None));
            }
        }
        Ukrstenica { sx, sy, r, p, koja: 0, mesto: 0, t: 0.0, otkriveno: false, zvuk: 0 }
    }
    fn celija(&self, r: usize, i: usize) -> usize {
        let a = &self.r[r];
        (a.y + i * !a.vodoravno as usize) * self.sx + a.x + i * a.vodoravno as usize
    }
    fn polje(&self, c: usize) -> Polje {
        let k = (330.0 / self.sx as f32).min(276.0 / self.sy as f32).min(34.0).floor();
        let (x0, y0) = (12.0 + (336.0 - k * self.sx as f32) / 2.0, (VISINA - k * self.sy as f32) / 2.0);
        (x0 + k * (c % self.sx) as f32, y0 + k * (c / self.sx) as f32, k, k)
    }
    /// Reci kroz celiju: (rec, mesto u njoj).
    fn kroz(&self, c: usize) -> Vec<(usize, usize)> {
        (0..self.r.len()).flat_map(|r| (0..self.r[r].rec.len()).map(move |i| (r, i))).filter(|(r, i)| self.celija(*r, *i) == c).collect()
    }
    fn upisi(&mut self, s: Option<char>) {
        let c = self.celija(self.koja, self.mesto);
        self.p[c].as_mut().unwrap().1 = s;
    }
    const SLEDECA: Polje = (366.0, 246.0, 148.0, 36.0);
    fn sledeca(&mut self) {
        (self.koja, self.mesto) = ((self.koja + 1) % self.r.len(), 0);
    }
}
impl Zadatak for Ukrstenica {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "pomeraj se po reči"), (K::Ok, "sledeća reč")]
    }
    fn trazi_tekst(&self) -> bool {
        !self.reseno() && !self.otkriveno
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        self.zvuk = 0;
        if u(Self::SLEDECA, x, y) {
            self.sledeca();
            self.zvuk = zvuk::PLOCICA;
            return Ishod::Izbor;
        }
        let c = (0..self.p.len()).find(|c| u(self.polje(*c), x, y)).unwrap();
        let k = self.kroz(c);
        // ponovljen klik na isto polje menja pravac
        let isto = self.celija(self.koja, self.mesto) == c;
        let i = k.iter().position(|q| q.0 == self.koja).map_or(0, |i| if isto { (i + 1) % k.len() } else { i });
        (self.koja, self.mesto) = k[i];
        Ishod::Izbor
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        !self.reseno() && !self.otkriveno && (u(Self::SLEDECA, x, y) || (0..self.p.len()).any(|c| self.p[c].is_some() && u(self.polje(c), x, y)))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.reseno() || self.otkriveno {
            return Ishod::Nista;
        }
        self.zvuk = 0;
        let n = self.r[self.koja].rec.len();
        match t {
            Taster::Slovo(c) if c.is_alphabetic() => {
                self.upisi(c.to_uppercase().next());
                self.zvuk = zvuk::PLOCICA;
                if self.reseno() {
                    self.zvuk = zvuk::TACNO;
                    return Ishod::Reseno;
                }
                if self.mesto + 1 < n {
                    self.mesto += 1;
                }
                return Ishod::Potez;
            }
            Taster::Brisi => {
                if self.p[self.celija(self.koja, self.mesto)].unwrap().1.is_none() && self.mesto > 0 {
                    self.mesto -= 1;
                }
                self.upisi(None);
            }
            Taster::Potvrda | Taster::Razmak => self.sledeca(),
            Taster::Levo | Taster::Gore => self.mesto = self.mesto.saturating_sub(1),
            Taster::Desno | Taster::Dole => self.mesto = (self.mesto + 1).min(n - 1),
            _ => return Ishod::Nista,
        }
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if !self.reseno() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        // kvacice se priznaju i bez kvacice, kao i u kvizu
        let bez = |c: char| match c {
            'Č' | 'Ć' => 'C',
            'Š' => 'S',
            'Ž' => 'Z',
            'Đ' => 'D',
            c => c,
        };
        self.p.iter().flatten().all(|(a, b)| b.is_some_and(|b| b == *a || b == bez(*a)))
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_Z", PUNO);
        let a = &self.r[self.koja];
        let u_reci: Vec<usize> = (0..a.rec.len()).map(|i| self.celija(self.koja, i)).collect();
        for c in 0..self.p.len() {
            let Some((t, s)) = self.p[c] else { continue };
            let p = self.polje(c);
            m.boja(o, [40, 20, 60], (p.0 - 1.0, p.1 - 1.0, p.2 + 2.0, p.3 + 2.0));
            let b = if self.otkriveno || self.reseno() { PAPIR } else if u_reci[self.mesto] == c { [255, 210, 60] } else if u_reci.contains(&c) { [255, 244, 180] } else { PAPIR };
            m.boja(o, b, (p.0 + 0.5, p.1 + 0.5, p.2 - 1.0, p.3 - 1.0));
            if let Some(s) = if self.otkriveno || self.reseno() { Some(t) } else { s } {
                m.tekst(o, &s.to_string(), p, p.3 * 0.86, if self.otkriveno && self.p[c].unwrap().1 != Some(t) { CRV } else { LJUB });
            }
        }
        kutija(o, m, (360.0, 14.0, 156.0, 222.0), PAPIR, IVICA, 2.0);
        m.tekst(o, if a.vodoravno { "Vodoravno" } else { "Uspravno" }, (364.0, 20.0, 148.0, 26.0), 23.0, CRV);
        m.tekst(o, &format!("{} slova", a.rec.len()), (364.0, 48.0, 148.0, 20.0), 18.0, LJUB);
        m.pasus(o, a.opis, 370.0, 80.0, 138.0, 23.0, LJUB);
        m.dugme(o, Self::SLEDECA, "Sledeća reč", 20.0, "PLA");
    }
}

// ------------------------------------------------------------ Mine

pub struct Mine {
    n: usize,
    broj: usize,
    mina: Vec<bool>,
    otvoreno: Vec<bool>,
    zastava: Vec<bool>,
    r: Slucaj,
    pocelo: bool,
    zastavica: bool,
    kursor: Option<usize>,
    t: f32,
    puklo: Option<usize>,
    zadatak: bool,
    otkriveno: bool,
    zvuk: u8,
}
impl Mine {
    pub fn nova(seme: u64, zadatak: bool) -> Self {
        let (n, broj) = if zadatak { (7, 7) } else { (9, 11) };
        Mine { n, broj, mina: vec![false; n * n], otvoreno: vec![false; n * n], zastava: vec![false; n * n], r: Slucaj::new(seme), pocelo: false, zastavica: false, kursor: None, t: 0.0, puklo: None, zadatak, otkriveno: false, zvuk: 0 }
    }
    fn polje(&self, i: usize) -> Polje {
        let k = (270.0 / self.n as f32).floor();
        (18.0 + k * (i % self.n) as f32, 15.0 + k * (i / self.n) as f32, k, k)
    }
    fn susedi(&self, i: usize) -> Vec<usize> {
        let (x, y, n) = ((i % self.n) as i32, (i / self.n) as i32, self.n as i32);
        (-1..2).flat_map(|b| (-1..2).map(move |a| (x + a, y + b))).filter(|p| *p != (x, y) && p.0 >= 0 && p.1 >= 0 && p.0 < n && p.1 < n).map(|p| (p.1 * n + p.0) as usize).collect()
    }
    fn oko(&self, i: usize) -> usize {
        self.susedi(i).iter().filter(|j| self.mina[**j]).count()
    }
    const ZAST: Polje = (330.0, 196.0, 160.0, 42.0);
    fn otvori(&mut self, i: usize) {
        let mut q = vec![i];
        while let Some(i) = q.pop() {
            if !std::mem::replace(&mut self.otvoreno[i], true) && self.oko(i) == 0 {
                q.extend(self.susedi(i).into_iter().filter(|j| !self.otvoreno[*j] && !self.zastava[*j]));
            }
        }
    }
    fn radi(&self) -> bool {
        self.puklo.is_none() && !self.reseno() && !self.otkriveno
    }
}
impl Zadatak for Mine {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj polje"), (K::Ok, if self.kursor == Some(self.n * self.n) { "uključi ili isključi zastavicu" } else if self.zastavica { "stavi zastavicu" } else { "otvori polje" })]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        self.zvuk = zvuk::PLOCICA;
        if u(Self::ZAST, x, y) {
            self.zastavica = !self.zastavica;
            return Ishod::Izbor;
        }
        let i = (0..self.mina.len()).find(|i| u(self.polje(*i), x, y)).unwrap();
        if self.zastavica || self.zastava[i] {
            self.zastava[i] = !self.zastava[i];
            return Ishod::Izbor;
        }
        if !self.pocelo {
            // prvi klik je uvek siguran, zajedno sa okolinom
            self.pocelo = true;
            let blizu = self.susedi(i);
            let mut k: Vec<usize> = (0..self.mina.len()).filter(|j| *j != i && !blizu.contains(j)).collect();
            self.r.promesaj(&mut k);
            k[..self.broj].iter().for_each(|j| self.mina[*j] = true);
        }
        if self.mina[i] {
            self.puklo = Some(i);
            self.zvuk = zvuk::NETACNO;
            return Ishod::Propalo;
        }
        self.otvori(i);
        if self.reseno() {
            self.zvuk = zvuk::TACNO;
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.radi() && (u(Self::ZAST, x, y) || (0..self.mina.len()).any(|i| !self.otvoreno[i] && u(self.polje(i), x, y)))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if !self.radi() {
            return Ishod::Nista;
        }
        if t == Taster::Razmak {
            self.zastavica = !self.zastavica;
            self.zvuk = zvuk::PLOCICA;
            return Ishod::Izbor;
        }
        let n = self.n;
        let dugme = n * n;
        let k = self.kursor.unwrap_or(n * n / 2);
        match t {
            Taster::Levo => {
                self.kursor = Some(if k == dugme { (n / 2) * n + n - 1 } else if k % n == 0 { dugme } else { k - 1 });
            }
            Taster::Desno => {
                self.kursor = Some(if k == dugme { (n / 2) * n } else if k % n + 1 == n { dugme } else { k + 1 });
            }
            Taster::Gore if k < dugme => self.kursor = Some(((k / n + n - 1) % n) * n + k % n),
            Taster::Dole if k < dugme => self.kursor = Some(((k / n + 1) % n) * n + k % n),
            Taster::Potvrda => {
                self.kursor = Some(k);
                let p = if k == dugme { Self::ZAST } else { self.polje(k) };
                return self.klik(p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
            }
            _ => return Ishod::Nista,
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if self.radi() && (self.pocelo || self.zadatak) {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        if self.puklo.is_some() { "Bum! To je bila mina.".into() } else { format!("Mina ima {}, zastavica {}", self.broj, self.zastava.iter().filter(|x| **x).count()) }
    }
    fn reseno(&self) -> bool {
        self.pocelo && (0..self.mina.len()).all(|i| self.mina[i] != self.otvoreno[i])
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn nastavi(&mut self) {
        // aktivirana mina ostaje obelezena za sledeceg
        if let Some(i) = self.puklo.take() {
            self.zastava[i] = true;
        }
        self.zastavica = false;
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        const B: [Rgb; 8] = [[30, 70, 230], [10, 140, 50], [225, 30, 40], [90, 20, 150], [150, 60, 10], [0, 130, 140], [30, 30, 30], [100, 100, 100]];
        m.slika(o, "TABLA_L", PUNO);
        let k = self.polje(0).2;
        m.boja(o, [50, 40, 80], (15.0, 12.0, k * self.n as f32 + 6.0, k * self.n as f32 + 6.0));
        let sve = self.otkriveno || self.puklo.is_some() && !self.zadatak;
        for i in 0..self.mina.len() {
            let p = self.polje(i);
            let q = (p.0 + 0.7, p.1 + 0.7, k - 1.4, k - 1.4);
            if self.otvoreno[i] {
                m.boja(o, PAPIR, q);
                let n = self.oko(i);
                if n > 0 {
                    m.tekst(o, &n.to_string(), p, k * 0.84, B[n - 1]);
                }
            } else {
                m.boja(o, [255, 232, 150], q);
                m.boja(o, [255, 190, 60], (q.0 + 2.0, q.1 + 2.0, q.2 - 2.0, q.3 - 2.0));
                if self.puklo == Some(i) {
                    m.boja(o, [240, 40, 40], q);
                }
                if self.mina[i] && sve || self.puklo == Some(i) {
                    m.slika(o, "MINA", (p.0 + 2.0, p.1 + 2.0, k - 4.0, k - 4.0));
                } else if self.zastava[i] {
                    m.slika(o, "ZASTAVA", (p.0 + 3.0, p.1 + 3.0, k - 6.0, k - 6.0));
                }
            }
            if self.radi() && self.kursor == Some(i) {
                m.okvir(o, [255, 200, 0], p, 2.5);
            }
        }
        m.slika(o, "MINA", (368.0, 20.0, 84.0, 84.0));
        m.tekst(o, &format!("Mina: {}", self.broj), (310.0, 110.0, 200.0, 34.0), 31.0, CRV);
        m.tekst(o, &format!("Zastavica: {}", self.zastava.iter().filter(|x| **x).count()), (310.0, 148.0, 200.0, 28.0), 23.0, LJUB);
        m.dugme(o, Self::ZAST, if self.zastavica { "Zastavica" } else { "Otvaranje" }, 24.0, if self.radi() && self.kursor == Some(self.n * self.n) { "ZUT" } else if self.zastavica { "CRV" } else { "ZEL" });
        m.pasus(o, "Dugme ili razmaknica menja šta radi klik.", 318.0, 246.0, 190.0, 17.0, LJUB);
    }
}

// ------------------------------------------------------------ Skrivena slika

pub struct Slika {
    ime: &'static str,
    cilj: Vec<bool>,
    /// 0 nepoznato, 1 puno, 2 obelezeno kao prazno
    v: Vec<u8>,
    kursor: Option<usize>,
    t: f32,
    otkriveno: bool,
    zvuk: u8,
}
const S: usize = 8;
pub fn slike() -> Vec<(&'static str, Vec<bool>)> {
    include_str!("podaci/slike.txt").split("\n\n").filter_map(|t| t.trim().split_once('\n')).map(|(i, t)| (i, t.bytes().filter(|c| *c != b'\n').map(|c| c == b'#').collect())).collect()
}
fn grupe(v: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut o = vec![0];
    for x in v {
        if x {
            *o.last_mut().unwrap() += 1;
        } else if *o.last().unwrap() > 0 {
            o.push(0);
        }
    }
    if o.len() > 1 && *o.last().unwrap() == 0 {
        o.pop();
    }
    o
}
fn linija(v: &[bool], uspravno: bool, i: usize) -> Vec<usize> {
    grupe((0..S).map(|j| if uspravno { v[j * S + i] } else { v[i * S + j] }))
}
impl Slika {
    pub fn nova(seme: u64, _zadatak: bool) -> Self {
        let mut s = slike();
        let (ime, cilj) = s.swap_remove((seme % 100_003) as usize % s.len());
        Slika { ime, v: vec![0; cilj.len()], kursor: None, cilj, t: 0.0, otkriveno: false, zvuk: 0 }
    }
    fn polje(i: usize) -> Polje {
        (136.0 + 27.0 * (i % S) as f32, 74.0 + 27.0 * (i / S) as f32, 27.0, 27.0)
    }
    fn puno(&self) -> Vec<bool> {
        self.v.iter().map(|x| *x == 1).collect()
    }
}
impl Zadatak for Slika {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj polje"), (K::Ok, "oboji polje")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !self.moze(x, y) {
            return Ishod::Nista;
        }
        let i = (0..S * S).find(|i| u(Self::polje(*i), x, y)).unwrap();
        self.v[i] = (self.v[i] + 1) % 3;
        self.zvuk = zvuk::PLOCICA;
        if self.reseno() {
            self.zvuk = zvuk::TACNO;
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        !self.reseno() && !self.otkriveno && (0..S * S).any(|i| u(Self::polje(i), x, y))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if self.reseno() || self.otkriveno {
            return Ishod::Nista;
        }
        let k = self.kursor.unwrap_or(0);
        let (x, y) = (k % S, k / S);
        match t {
            Taster::Levo => self.kursor = Some(y * S + (x + S - 1) % S),
            Taster::Desno => self.kursor = Some(y * S + (x + 1) % S),
            Taster::Gore => self.kursor = Some(((y + S - 1) % S) * S + x),
            Taster::Dole => self.kursor = Some(((y + 1) % S) * S + x),
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some(k);
                let p = Self::polje(k);
                return self.klik(p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
            }
            _ => return Ishod::Nista,
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if !self.reseno() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn reseno(&self) -> bool {
        // priznaje se svaka slika koja odgovara brojevima
        let p = self.puno();
        (0..S).all(|i| linija(&p, false, i) == linija(&self.cilj, false, i) && linija(&p, true, i) == linija(&self.cilj, true, i))
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_U", PUNO);
        let gotovo = self.reseno() || self.otkriveno;
        let p = if self.otkriveno { self.cilj.clone() } else { self.puno() };
        for i in 0..S {
            for uspravno in [true, false] {
                let g = linija(&self.cilj, uspravno, i);
                let dobro = linija(&p, uspravno, i) == g;
                let b = if dobro { [30, 160, 70] } else { LJUB };
                let q = Self::polje(if uspravno { i } else { i * S });
                for (j, x) in g.iter().rev().enumerate() {
                    let j = j as f32 + 1.0;
                    m.tekst(o, &x.to_string(), if uspravno { (q.0, q.1 - 17.0 * j, 27.0, 17.0) } else { (q.0 - 18.0 * j - 2.0, q.1, 18.0, 27.0) }, 19.0, b);
                }
            }
        }
        m.boja(o, [60, 30, 90], (133.0, 71.0, 222.0, 222.0));
        for i in 0..S * S {
            let q = Self::polje(i);
            m.boja(o, if p[i] { [230, 40, 90] } else { PAPIR }, (q.0 + 0.7, q.1 + 0.7, 25.6, 25.6));
            if !gotovo && self.v[i] == 2 {
                m.slika(o, "TACKA", (q.0 + 9.5, q.1 + 9.5, 8.0, 8.0));
            }
            if !gotovo && self.kursor == Some(i) {
                m.okvir(o, [255, 200, 0], q, 2.5);
            }
        }
        m.tekst(o, "Skrivena slika", (366.0, 60.0, 150.0, 30.0), 24.0, CRV);
        m.pasus(o, if gotovo { "" } else { "Brojevi kažu koliko crvenih polja stoji zajedno u tom redu ili koloni." }, 370.0, 100.0, 144.0, 18.5, LJUB);
        if gotovo {
            m.tekst(o, &format!("To je {}!", self.ime), (366.0, 110.0, 150.0, 30.0), 26.0, LJUB);
        } else {
            m.pasus(o, "Klik: puno polje, još jednom: sigurno prazno, pa opet nepoznato.", 370.0, 204.0, 144.0, 16.5, LJUB);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn sred(p: Polje) -> (f32, f32) {
        (p.0 + p.2 / 2.0, p.1 + p.3 / 2.0)
    }
    fn klik(z: &mut dyn Zadatak, p: Polje) -> Ishod {
        let (x, y) = sred(p);
        assert!(z.moze(x, y), "{p:?}");
        z.klik(x, y)
    }
    macro_rules! klik {
        ($g:ident, $p:expr) => {{
            let p = $p;
            klik(&mut $g, p)
        }};
    }
    #[test]
    fn parovi() {
        for z in [false, true] {
            let mut g = Parovi::nova(3, z);
            for i in 0..g.k.len() {
                if !g.otvoren[i] {
                    let j = (i + 1..g.k.len()).find(|j| g.k[*j] == g.k[i]).unwrap();
                    klik!(g, g.polje(i));
                    klik!(g, g.polje(j));
                }
            }
            assert!(g.reseno() && g.rezultat() == g.k.len() as u32 / 2);
        }
    }
    #[test]
    fn ponovi() {
        let mut g = Ponovi::nova(5, false);
        assert_eq!(g.rezultat(), 0);
        // promasaj u prvom krugu daje 0, ne 2
        let mut g0 = Ponovi::nova(5, false);
        while g0.prikaz.is_some() {
            g0.napred(0.05);
        }
        assert_eq!(klik!(g0, Ponovi::polje((g0.niz[0] + 1) % 6)), Ishod::Reseno);
        assert_eq!(g0.rezultat(), 0);
        for krug in 3..9 {
            while g.prikaz.is_some() {
                g.napred(0.05);
            }
            (0..krug).for_each(|i| _ = klik!(g, Ponovi::polje(g.niz[i])));
        }
        while g.prikaz.is_some() {
            g.napred(0.05);
        }
        let los = (g.niz[0] + 1) % 6;
        assert_eq!(klik!(g, Ponovi::polje(los)), Ishod::Reseno);
        assert_eq!(g.rezultat(), 8);
    }
    #[test]
    fn kombinacija() {
        assert_eq!(oceni(&[0, 1, 2, 3], &[0, 2, 1, 5]), (1, 2));
        assert_eq!(oceni(&[1, 1, 2, 3], &[1, 4, 1, 1]), (1, 1));
        assert_eq!(oceni(&[2, 2, 2, 2], &[2, 2, 2, 2]), (4, 0));
        let mut g = Kombinacija::nova(9, true);
        g.tajna = [0, 1, 2, 3];
        for i in 0..POKUSAJA {
            (0..4).for_each(|_| _ = klik!(g, Kombinacija::izbor(5)));
            assert_eq!(klik!(g, Kombinacija::PROVERI), if i + 1 == POKUSAJA { Ishod::Propalo } else { Ishod::Potez });
        }
        g.nastavi();
        (0..4).for_each(|i| _ = klik!(g, Kombinacija::izbor(i)));
        assert_eq!(klik!(g, Kombinacija::PROVERI), Ishod::Reseno);
    }
    /// Zapisano resenje mora zaista da daje trazeni broj, samo od datih brojeva.
    #[test]
    fn trazeni_broj_ima_resenje() {
        for seme in 0..300 {
            let g = Broj::nova(seme, seme % 2 == 0);
            let mut v = g.poceo.clone();
            for k in g.resenje.split(",  ") {
                let d: Vec<&str> = k.split(' ').collect();
                let z = ZNACI.iter().position(|z| *z == d[1]).unwrap();
                let (a, b, c): (i64, i64, i64) = (d[0].parse().unwrap(), d[2].parse().unwrap(), d[4].parse().unwrap());
                for x in [a, b] {
                    v.remove(v.iter().position(|y| *y == x).unwrap());
                }
                assert_eq!(racunaj(a, z, b), Some(c));
                v.push(c);
            }
            assert!(v.contains(&g.cilj) && (100..1000).contains(&g.cilj));
        }
        let mut g = Broj::nova(1, false);
        (g.v, g.cilj) = (vec![Some(6), Some(7), Some(100), Some(2)], 142);
        for p in [g.polje(0), Broj::znak_polje(2), g.polje(1), Broj::znak_polje(0)] {
            klik!(g, p);
        }
        assert_eq!(klik!(g, g.polje(2)), Ishod::Reseno);
    }
    #[test]
    fn reci() {
        assert_eq!(slova_reci("učiteljnica"), ["U", "Č", "I", "T", "E", "LJ", "N", "I", "C", "A"]);
        assert!(recnik().len() > 60 && recnik().iter().all(|r| r.0.iter().all(|s| AZBUKA.contains(&s.as_str()))));
        for z in [false, true] {
            let mut g = Rec::nova(4, z);
            while !g.reseno() {
                if g.radi() {
                    let c = g.rec().0[g.unos.len()].clone();
                    let i = (0..g.slova.len()).find(|i| !g.unos.contains(i) && g.slova[*i] == c).unwrap();
                    klik!(g, Rec::red_polja(g.slova.len(), 176.0)(i));
                }
                g.napred(0.1);
            }
            let mut g = Pogodi::nova(4, z);
            while !g.reseno() {
                if g.radi() {
                    let i = AZBUKA.iter().position(|a| g.rec().0.iter().any(|s| s == a) && !g.birana.iter().any(|b| AZBUKA[*b] == *a)).unwrap();
                    klik!(g, Pogodi::polje(i));
                }
                g.napred(0.1);
            }
            assert_eq!(g.rezultat(), if z { 7 } else { 35 });
        }
    }
    #[test]
    fn razlike() {
        for seme in 0..60 {
            let mut g = Razlike::nova(seme, seme % 2 == 0);
            assert!(g.a.len() >= 15);
            assert_eq!((0..g.a.len()).filter(|i| Some(g.a[*i]) != g.b[*i]).count(), g.razlike.len());
            for i in g.razlike.clone() {
                let q = g.a[i];
                klik!(g, (Razlike::DESNA.0 + q.1, Razlike::DESNA.1 + q.2, q.3, q.3));
            }
            assert!(g.reseno());
        }
        let mut g = Razlike::nova(1, true);
        g.otkrij();
        assert!(!g.moze(Razlike::LEVA.0 + 10.0, Razlike::LEVA.1 + 10.0));
    }
    #[test]
    fn sudoku_ima_tacno_jedno_resenje() {
        for seme in 0..12 {
            let mut g = Sudoku::nova(seme, seme % 2 == 0);
            assert_eq!(sudoku_resi(&mut g.v.clone(), g.n, 3, &mut None), 1);
            assert!((0..g.v.len()).all(|i| { let mut v = g.resenje.clone(); v[i] = 0; sudoku_moze(&v, g.n, i, g.resenje[i]) }));
            for i in 0..g.v.len() {
                if !g.dato[i] {
                    klik!(g, g.polje(i));
                    klik!(g, g.cifra(g.resenje[i] as usize - 1));
                }
            }
            assert!(g.reseno());
        }
        // otkriveno resenje ne sme da boji crveno polje koje je igrac tacno upisao
        let mut g = Sudoku::nova(0, true);
        let a = (0..g.v.len()).find(|i| !g.dato[*i]).unwrap();
        let b = (0..g.v.len()).find(|i| !g.dato[*i] && *i != a && *i / g.n == a / g.n).unwrap();
        g.v[a] = g.resenje[a];
        g.v[b] = g.resenje[a]; // sukob u istom redu
        g.otkrij();
        let mut o = vec![];
        g.scena(&mut o, &Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" });
        let pa = g.polje(a);
        assert!(o.iter().any(|c| matches!(c, Crtez::Tekst(t, x, _, _, [20, 90, 220], ..) if t == &g.resenje[a].to_string() && (*x - pa.0).abs() < 1.0)));
    }
    #[test]
    fn ukrstenice_se_slazu() {
        let v = ukrstenice();
        assert_eq!(v.len(), 20);
        for seme in 0..20 {
            for z in [false, true] {
                let mut g = Ukrstenica::nova(seme, z);
                assert!(g.r.len() >= 3);
                for r in 0..g.r.len() {
                    // sva slova iste celije moraju da budu ista u obe reci
                    assert!((0..g.r[r].rec.len()).all(|i| g.p[g.celija(r, i)].unwrap().0 == g.r[r].rec[i]), "ukrstenica {seme}");
                    (g.koja, g.mesto) = (r, 0);
                    for c in g.r[r].rec.clone() {
                        g.taster(Taster::Slovo(c.to_lowercase().next().unwrap()));
                    }
                }
                assert!(g.reseno());
            }
        }
    }
    #[test]
    fn mine() {
        for seme in 0..40 {
            let mut g = Mine::nova(seme, seme % 2 == 0);
            klik!(g, g.polje(20));
            assert_eq!(g.mina.iter().filter(|x| **x).count(), g.broj);
            assert!(g.otvoreno[20] && g.oko(20) == 0);
            let i = g.mina.iter().position(|x| *x).unwrap();
            assert_eq!(klik!(g, g.polje(i)), Ishod::Propalo);
            g.nastavi();
            for i in 0..g.mina.len() {
                if !g.mina[i] && !g.otvoreno[i] {
                    klik!(g, g.polje(i));
                }
            }
            assert!(g.reseno());
        }
    }
    /// Svaka skrivena slika mora da bude jedina koja odgovara brojevima.
    #[test]
    fn skrivene_slike_imaju_jedno_resenje() {
        for (ime, c) in slike() {
            assert_eq!(c.len(), S * S, "{ime}");
            let redovi: Vec<Vec<u32>> = (0..S).map(|y| (0..256u32).filter(|m| grupe((0..S).map(|x| m >> x & 1 == 1)) == linija(&c, false, y)).collect()).collect();
            let kolone: Vec<Vec<u32>> = (0..S).map(|x| (0..256u32).filter(|m| grupe((0..S).map(|y| m >> y & 1 == 1)) == linija(&c, true, x)).collect()).collect();
            fn broj(y: usize, r: &[Vec<u32>], k: &[Vec<u32>]) -> usize {
                if y == S {
                    return 1;
                }
                r[y].iter().map(|m| {
                    let d: Vec<Vec<u32>> = (0..S).map(|x| k[x].iter().copied().filter(|q| q >> y & 1 == m >> x & 1).collect()).collect();
                    if d.iter().any(|v| v.is_empty()) { 0 } else { broj(y + 1, r, &d) }
                }).sum()
            }
            assert_eq!(broj(0, &redovi, &kolone), 1, "{ime}");
        }
    }
}
