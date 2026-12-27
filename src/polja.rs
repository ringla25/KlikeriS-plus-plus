//! Zajednicki deo igara cija se tabla sastoji od polja: klik, dodir, strelice i okvir oko izabranog polja.
use crate::igra::{Crtez, Taster};
use crate::komande::{Komande, K};
use crate::ploca::*;
use crate::zadatak::{Ishod, Zadatak, SIRINA, VISINA};

pub const PUNO: Polje = (0.0, 0.0, SIRINA, VISINA);
pub const FOKUS: Rgb = [255, 210, 0];
pub const IVICA: Rgb = [90, 60, 130];
pub const PAPIR: Rgb = [255, 253, 244];

pub trait NaPoljima {
    /// Sve sto trenutno sme da se klikne.
    fn polja(&self) -> Vec<(usize, Polje)>;
    fn pritisni(&mut self, i: usize, zvuk: &mut u8) -> Ishod;
    fn slovo(&self, _c: char) -> Option<usize> {
        None
    }
    fn brisi(&self) -> Option<usize> {
        None
    }
    /// Igre u kojima strelice odmah nesto rade, a ne samo biraju polje.
    fn smer(&mut self, _dx: i32, _dy: i32, _zvuk: &mut u8) -> Option<Ishod> {
        None
    }
    fn napred(&mut self, _dt: f32, _zvuk: &mut u8) -> Ishod {
        Ishod::Nista
    }
    fn komande(&self) -> Komande {
        vec![(K::Strelice, "biraj"), (K::Ok, "potvrdi")]
    }
    fn poruka(&self) -> String {
        String::new()
    }
    fn reseno(&self) -> bool;
    fn rezultat(&self) -> u32;
    fn nastavi(&mut self) {}
    fn otkrij(&mut self) {}
    fn crtaj(&self, o: &mut Vec<Crtez>, m: &Mesto);
    fn cilj(&self, _o: &mut Vec<Crtez>, _m: &Mesto) -> bool {
        false
    }
}
pub struct Tabla<T> {
    pub i: T,
    kursor: Option<usize>,
    zvuk: u8,
}
impl<T: NaPoljima> Tabla<T> {
    pub fn nova(i: T) -> Self {
        Tabla { i, kursor: None, zvuk: 0 }
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        self.i.polja().iter().find(|(_, p)| u(*p, x, y)).map(|x| x.0)
    }
    fn pritisni(&mut self, i: usize) -> Ishod {
        self.zvuk = 0;
        self.i.pritisni(i, &mut self.zvuk)
    }
}
impl<T: NaPoljima> Zadatak for Tabla<T> {
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        let Some(i) = self.nadji(x, y) else { return Ishod::Nista };
        self.kursor = None;
        self.pritisni(i)
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.nadji(x, y).is_some()
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        self.zvuk = 0;
        let (dx, dy) = match t {
            Taster::Levo => (-1, 0),
            Taster::Desno => (1, 0),
            Taster::Gore => (0, -1),
            Taster::Dole => (0, 1),
            Taster::Potvrda | Taster::Razmak => {
                let p = self.i.polja();
                let Some(k) = self.kursor.filter(|k| p.iter().any(|x| x.0 == *k)).or(p.first().map(|x| x.0)) else { return Ishod::Nista };
                self.kursor = Some(k);
                return self.pritisni(k);
            }
            Taster::Slovo(c) => return self.i.slovo(c).map_or(Ishod::Nista, |i| self.pritisni(i)),
            Taster::Brisi => return self.i.brisi().map_or(Ishod::Nista, |i| self.pritisni(i)),
            _ => return Ishod::Nista,
        };
        if let Some(i) = self.i.smer(dx, dy, &mut self.zvuk) {
            return i;
        }
        self.kursor = pomeri_fokus(&self.i.polja(), self.kursor, dx as f32, dy as f32);
        Ishod::Izbor
    }
    fn komande(&self) -> Komande {
        self.i.komande()
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        let mut z = 0;
        let i = self.i.napred(dt, &mut z);
        if i != Ishod::Nista {
            self.zvuk = z;
        }
        i
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        self.i.poruka()
    }
    fn reseno(&self) -> bool {
        self.i.reseno()
    }
    fn rezultat(&self) -> u32 {
        self.i.rezultat()
    }
    fn nastavi(&mut self) {
        self.i.nastavi()
    }
    fn otkrij(&mut self) {
        self.i.otkrij()
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        self.i.crtaj(o, m);
        if let Some((_, p)) = self.kursor.and_then(|k| self.i.polja().into_iter().find(|x| x.0 == k)) {
            m.okvir(o, IVICA, (p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0), 1.0);
            m.okvir(o, FOKUS, (p.0 - 2.0, p.1 - 2.0, p.2 + 4.0, p.3 + 4.0), 3.5);
        }
    }
    fn cilj(&self, o: &mut Vec<Crtez>, m: &Mesto) -> bool {
        self.i.cilj(o, m)
    }
}
pub fn kutija(o: &mut Vec<Crtez>, m: &Mesto, p: Polje, b: Rgb, ivica: Rgb, d: f32) {
    m.boja(o, ivica, p);
    m.boja(o, b, (p.0 + d, p.1 + d, p.2 - 2.0 * d, p.3 - 2.0 * d));
}
/// Zavrsni natpis preko table.
pub fn kraj(o: &mut Vec<Crtez>, m: &Mesto, naslov: &str, t: &str) {
    kutija(o, m, (120.0, 100.0, 285.0, 92.0), [255, 252, 240], [60, 30, 90], 3.0);
    m.tekst(o, naslov, (125.0, 108.0, 275.0, 36.0), 30.0, CRV);
    m.tekst(o, t, (125.0, 148.0, 275.0, 32.0), 25.0, LJUB);
}
/// Traka vremena; `d` je preostali deo.
pub fn sat(o: &mut Vec<Crtez>, m: &Mesto, (x, y, w, h): Polje, d: f32) {
    m.boja(o, [120, 100, 150], (x, y, w, h));
    m.boja(o, if d > 0.3 { [40, 190, 90] } else { [235, 50, 60] }, (x + 1.0, y + 1.0, (w - 2.0) * d.clamp(0.0, 1.0), h - 2.0));
}
