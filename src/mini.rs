//! Mini igre iz igre "Imas li kefalo" istog izdavaca: pravila, klikovi i crtanje.
//! Koordinate polja su na njenoj tabli od 525x300, a `scena` ih svodi na sredisnji panel Klikera (518x390).
use crate::igra::{Crtez, Taster};

pub const BROJ: usize = 12;
/// Oznake slika u originalu (MI01_..., MI20_...).
pub const OZNAKA: [u8; BROJ] = [1, 2, 3, 5, 6, 7, 11, 12, 13, 14, 15, 20];
/// Najmanji moguci broj poteza (izracunat pretragom u testovima); 0 gde se ne zna.
pub const NAJMANJE: [u32; BROJ] = [31, 63, 127, 28, 0, 0, 38, 58, 24, 42, 46, 8];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Vrsta {
    /// broj koturova
    Kula(usize),
    /// broj polja u redu, velicina plocice, gornji levi ugao
    Klizanje(usize, f32, f32, f32),
    /// duzina reda (tri udubljenja iznad), x i y reda, prvo polje sa udubljenjem
    Rov(usize, f32, f32, usize),
    Kuglice,
    KugliceBrojevi,
    Viktorija,
    Cev,
}
use Vrsta::*;
const VRSTE: [Vrsta; BROJ] = [
    Kula(5),
    Kula(6),
    Kula(7),
    Klizanje(3, 50.0, 185.0, 84.0),
    Klizanje(4, 45.0, 170.0, 67.0),
    Klizanje(5, 40.0, 166.0, 55.0),
    Rov(8, 100.0, 152.0, 2),
    Rov(10, 62.0, 150.0, 3),
    Kuglice,
    KugliceBrojevi,
    Viktorija,
    Cev,
];
/// Gornji levi uglovi tri kule i velicina njihove slike.
const KULE: [([(f32, f32); 3], f32, f32); 3] = [
    ([(24., 135.), (190., 95.), (356., 135.)], 152., 135.),
    ([(26., 111.), (192., 73.), (358., 111.)], 142., 160.),
    ([(22., 104.), (188., 66.), (354., 104.)], 148., 170.),
];
#[rustfmt::skip]
const RUPE: [(f32, f32); 17] = [
    (137., 141.), (165., 113.), (165., 169.), (193., 85.), (193., 141.), (193., 197.), (221., 113.), (221., 169.),
    (249., 141.),
    (276., 113.), (276., 169.), (304., 85.), (304., 141.), (304., 197.), (332., 113.), (332., 169.), (360., 141.),
];
const CEV: [(f32, f32); 10] = [(108., 166.), (135., 159.), (162., 152.), (189., 145.), (216., 138.), (243., 131.), (270., 124.), (297., 117.), (324., 110.), (351., 103.)];
const OTVORI: [usize; 3] = [0, 2, 5];
/// Gde na panelu stoji tabla i koliko je smanjena.
const X0: f32 = 32.0;
const Y0: f32 = 58.0;
const K: f32 = 0.84;
const IKONA: (f32, f32) = (90.0, 78.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ishod {
    Nista,
    Potez,
    NeMoze,
    Izbor,
    Reseno,
    Zatvori,
}
#[derive(Clone, Default)]
pub struct Mini {
    /// None dok se bira igra
    pub igra: Option<usize>,
    pub s: Vec<u8>,
    pub izabrano: Option<usize>,
    pub potezi: u32,
    pub reseno: bool,
    nad: Option<usize>,
    pub rekordi: [u32; BROJ],
}

fn ikona(i: usize) -> (f32, f32) {
    (43.0 + 113.0 * (i % 4) as f32, 56.0 + 97.0 * (i / 4) as f32)
}
fn u(x: f32, y: f32, o: (f32, f32), w: f32, h: f32) -> bool {
    x >= o.0 && x < o.0 + w && y >= o.1 && y < o.1 + h
}

impl Mini {
    pub fn otvori(&mut self, i: usize) {
        self.igra = Some(i);
        self.s = match VRSTE[i] {
            Kula(n) => vec![0; n],
            Klizanje(3, ..) => vec![0, 8, 7, 6, 5, 4, 3, 2, 1],
            Klizanje(4, ..) => vec![1, 3, 7, 4, 8, 12, 2, 6, 5, 15, 10, 11, 13, 9, 14, 0],
            Klizanje(..) => vec![2, 1, 4, 7, 6, 3, 5, 8, 9, 11, 10, 12, 0, 14, 16, 13, 15, 18, 19, 21, 20, 17, 22, 23, 24],
            Rov(n, ..) => (0..n as u8 + 3).map(|k| if k == 0 || k as usize >= n { 0 } else if k as usize == n - 1 { 1 } else { k + 1 }).collect(),
            // zute su 1, crvene ili zelene 2
            Kuglice => vec![1, 1, 1, 1, 0, 2, 2, 2, 2],
            KugliceBrojevi => vec![14, 13, 12, 11, 0, 21, 22, 23, 24],
            Viktorija => (0..17).map(|k| [1, 0, 2][(k >= 8) as usize + (k > 8) as usize]).collect(),
            Cev => vec![3, 9, 7, 4, 0, 6, 1, 8, 5, 2],
        };
        (self.izabrano, self.potezi, self.reseno, self.nad) = (None, 0, false, None);
    }
    pub fn slozeno(&self) -> bool {
        let Some(i) = self.igra else { return false };
        match VRSTE[i] {
            Kula(_) => self.s.iter().all(|k| *k == 2),
            Klizanje(n, ..) => self.s.iter().enumerate().all(|(k, v)| *v as usize == (k + 1) % (n * n)),
            Rov(..) => self.s[0] == 1,
            Kuglice => self.s == [2, 2, 2, 2, 0, 1, 1, 1, 1],
            KugliceBrojevi => self.s == [24, 23, 22, 21, 0, 11, 12, 13, 14],
            Viktorija => (0..17).all(|k| self.s[k] == [2, 0, 1][(k >= 8) as usize + (k > 8) as usize]),
            Cev => self.s.iter().enumerate().all(|(k, v)| k == *v as usize),
        }
    }
    /// Polje sa table: gornji levi ugao i velicina.
    fn polje(v: Vrsta, k: usize) -> Option<(f32, f32, f32, f32)> {
        match v {
            Kula(n) => {
                let (m, w, h) = KULE[n - 5];
                m.get(k).map(|p| (p.0, p.1, w, h))
            }
            Klizanje(n, d, x, y) => (k < n * n).then_some((x + d * (k % n) as f32, y + d * (k / n) as f32, d, d)),
            Rov(n, x, _, _) if k < n => Some((x + 40.0 * k as f32, Self::rov_y(v), 40.0, 40.0)),
            Rov(n, x, _, p) if k < n + 3 => Some((x - 1.0 + 40.0 * (p + 2 * (k - n)) as f32, Self::rov_y(v) - 40.0, 40.0, 40.0)),
            Rov(..) => None,
            Kuglice | KugliceBrojevi => (k < 9).then_some((91.0 + 40.0 * k as f32 - (k == 4) as u8 as f32 + (v == KugliceBrojevi) as u8 as f32, if v == Kuglice { 137.0 } else { 135.0 }, 24.0, 24.0)),
            Viktorija => RUPE.get(k).map(|p| (p.0 - (k == 8) as u8 as f32, p.1, 24.0, 24.0)),
            Cev => CEV.get(k).map(|p| (p.0, p.1, 24.0, 24.0)),
        }
    }
    fn rov_y(v: Vrsta) -> f32 {
        if let Rov(_, _, y, _) = v { y } else { 0.0 }
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        let v = VRSTE[self.igra?];
        let (x, y) = ((x - X0) / K, (y - Y0) / K);
        // kuglice su male, pa se priznaje i klik malo pored
        let r = if matches!(v, Kuglice | KugliceBrojevi | Viktorija | Cev) { 2.0 } else { 0.0 };
        (0..25).find(|k| Self::polje(v, *k).is_some_and(|p| u(x, y, (p.0 - r, p.1 - r), p.2 + 2.0 * r, p.3 + 2.0 * r)))
    }
    /// Polja na koja plocica ili kuglica sa polja `k` sme da se pomeri.
    fn susedi(v: Vrsta, a: usize, b: usize) -> bool {
        match v {
            Klizanje(n, ..) => (a / n).abs_diff(b / n) + (a % n).abs_diff(b % n) == 1,
            Rov(n, _, _, p) => {
                let (a, b) = (a.min(b), a.max(b));
                if b < n { b - a == 1 } else { a < n && a == p + 2 * (b - n) }
            }
            Kuglice | KugliceBrojevi => (1..=2).contains(&a.abs_diff(b)),
            Viktorija => {
                let (d, e) = (RUPE[a].0 - RUPE[b].0, RUPE[a].1 - RUPE[b].1);
                // preko sredine razmak nije tacno 28, pa se zaokruzuje
                let (d, e) = ((d.abs() / 28.0).round(), (e.abs() / 28.0).round());
                let pravac = d == e && (d == 1.0 || d == 2.0);
                pravac && (d == 1.0 || (0..17).any(|m| (RUPE[m].0 * 2.0 - RUPE[a].0 - RUPE[b].0).abs() < 5.0 && RUPE[m].1 * 2.0 == RUPE[a].1 + RUPE[b].1))
            }
            _ => false,
        }
    }
    /// Klik na polje `k`; vraca sta se desilo.
    pub fn potez(&mut self, k: usize) -> Ishod {
        let Some(i) = self.igra else { return Ishod::Nista };
        if self.reseno {
            return Ishod::Nista;
        }
        let v = VRSTE[i];
        let uradjeno = match v {
            Kula(_) => {
                let vrh = |p: usize, s: &[u8]| s.iter().position(|x| *x as usize == p);
                match self.izabrano.take() {
                    None if vrh(k, &self.s).is_some() => {
                        self.izabrano = Some(k);
                        return Ishod::Izbor;
                    }
                    None => false,
                    Some(p) if p == k => return Ishod::Izbor,
                    Some(p) => {
                        let d = vrh(p, &self.s).unwrap();
                        let moze = vrh(k, &self.s).is_none_or(|z| z > d);
                        if moze {
                            self.s[d] = k as u8;
                        }
                        moze
                    }
                }
            }
            Cev => {
                let moze = OTVORI.contains(&k);
                if moze {
                    let x = self.s.remove(k);
                    self.s.push(x);
                }
                moze
            }
            _ if self.s[k] == 0 => match self.izabrano.take() {
                Some(p) if Self::susedi(v, p, k) => {
                    self.s.swap(p, k);
                    true
                }
                _ => false,
            },
            _ => {
                let c: Vec<usize> = (0..self.s.len()).filter(|b| self.s[*b] == 0 && Self::susedi(v, k, *b)).collect();
                match c[..] {
                    [] => false,
                    [b] => {
                        self.s.swap(k, b);
                        self.izabrano = None;
                        true
                    }
                    // vise slobodnih polja: igrac bira na koje
                    _ => {
                        self.izabrano = Some(k);
                        return Ishod::Izbor;
                    }
                }
            }
        };
        if !uradjeno {
            return Ishod::NeMoze;
        }
        self.potezi += 1;
        if !self.slozeno() {
            return Ishod::Potez;
        }
        self.reseno = true;
        let r = &mut self.rekordi[i];
        if *r == 0 || self.potezi < *r {
            *r = self.potezi;
        }
        Ishod::Reseno
    }

    // ------------------------------------------------------------ mis i tastatura (koordinate panela 518x390)

    fn dugme(&self, x: f32, y: f32) -> Option<bool> {
        self.igra?;
        if u(x, y, (349.0, 317.0), 62.0, 30.0) {
            Some(true)
        } else {
            u(x, y, (416.0, 317.0), 56.0, 30.0).then_some(false)
        }
    }
    pub fn klik(&mut self, x: f32, y: f32) -> Ishod {
        if !u(x, y, (0.0, 0.0), 518.0, 390.0) {
            return Ishod::Zatvori;
        }
        match (self.igra, self.dugme(x, y)) {
            (None, _) => match (0..BROJ).find(|i| u(x, y, ikona(*i), IKONA.0, IKONA.1 + 12.0)) {
                Some(i) => {
                    self.otvori(i);
                    Ishod::Izbor
                }
                None => Ishod::Nista,
            },
            (Some(i), Some(true)) => {
                self.otvori(i);
                Ishod::Izbor
            }
            (_, Some(false)) => {
                self.igra = None;
                Ishod::Izbor
            }
            _ => self.nadji(x, y).map_or(Ishod::Nista, |k| self.potez(k)),
        }
    }
    /// true ako je mis dosao na novo polje
    pub fn mis(&mut self, x: f32, y: f32) -> bool {
        let n = if self.igra.is_none() { (0..BROJ).find(|i| u(x, y, ikona(*i), IKONA.0, IKONA.1 + 12.0)) } else { self.nadji(x, y) };
        let novo = n != self.nad && n.is_some() && self.igra.is_none();
        self.nad = n;
        novo
    }
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        self.dugme(x, y).is_some() || if self.igra.is_none() { self.nad.is_some() } else { !self.reseno && self.nadji(x, y).is_some() }
    }
    pub fn taster(&mut self, t: Taster) -> Ishod {
        let Some(i) = self.igra else {
            return if t == Taster::Izlaz { Ishod::Zatvori } else { Ishod::Nista };
        };
        if t == Taster::Izlaz {
            self.igra = None;
            return Ishod::Izbor;
        }
        let Klizanje(n, ..) = VRSTE[i] else { return Ishod::Nista };
        // strelica gura plocicu u prazno polje
        let p = self.s.iter().position(|x| *x == 0).unwrap();
        let k = match t {
            Taster::Levo if p % n + 1 < n => p + 1,
            Taster::Desno if p % n > 0 => p - 1,
            Taster::Gore if p / n + 1 < n => p + n,
            Taster::Dole if p / n > 0 => p - n,
            _ => return Ishod::Nista,
        };
        self.potez(k)
    }

    // ------------------------------------------------------------ slika

    /// Dodaje crteze cija je nula u gornjem levom uglu panela (`px`, `py`).
    pub fn scena(&self, o: &mut Vec<Crtez>, px: f32, py: f32) {
        const CELA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
        let Some(i) = self.igra else {
            o.push(Crtez::Slika("MINI_IZBOR".into(), px, py, 518.0, 390.0, CELA));
            for k in 0..BROJ {
                let (x, y) = ikona(k);
                if self.nad == Some(k) {
                    o.push(Crtez::Boja([255, 40, 90], px + x - 3.0, py + y - 3.0, IKONA.0 + 6.0, IKONA.1 + 6.0));
                }
                o.push(Crtez::Slika(format!("MI{:02}_IKONA", OZNAKA[k]), px + x, py + y, IKONA.0, IKONA.1, CELA));
                if self.rekordi[k] > 0 {
                    o.push(Crtez::Tekst(self.rekordi[k].to_string(), px + x + 4.0, py + y + 3.0, 13.0, [255, 240, 80], true, 0.0));
                }
            }
            return;
        };
        let (v, oz) = (VRSTE[i], OZNAKA[i]);
        o.push(Crtez::Slika(format!("MINI_{oz:02}"), px, py, 518.0, 390.0, CELA));
        let mut s = |ime: String, p: (f32, f32, f32, f32)| o.push(Crtez::Slika(format!("MI{oz:02}_{ime}"), px + X0 + K * p.0, py + Y0 + K * p.1, K * p.2, K * p.3, CELA));
        let broj = |p: usize| Self::polje(v, p).unwrap();
        for k in [1, 0, 2, 3, 4, 5, 6, 7, 8].into_iter().chain(9..25) {
            let Some(p) = Self::polje(v, k) else { continue };
            let sv = self.nad == Some(k) && !self.reseno;
            match v {
                Kula(n) => {
                    let na: String = (0..n).filter(|d| self.s[*d] as usize == k).map(|d| char::from(b'1' + d as u8)).collect();
                    s(format!("{na:0>n$}"), p);
                }
                Klizanje(..) => s(format!("P{:02}", self.s[k]), p),
                Rov(n, _, _, prvo) => {
                    let ime = match self.s[k] {
                        0 if k >= n => "P0G".into(),
                        0 if k == 0 => "P0L".into(),
                        0 if k == n - 1 => "P0D".into(),
                        0 => format!("P0S{}", if k >= prvo && k < prvo + 6 && (k - prvo) % 2 == 0 { 2 } else { 1 }),
                        b => format!("P{b}{}", if sv || self.izabrano == Some(k) { "L" } else { "" }),
                    };
                    s(ime, p)
                }
                Kuglice => s(format!("K{}{}0", ["C", "P", "Z"][(k >= 4) as usize + (k > 4) as usize], self.s[k]), p),
                KugliceBrojevi => s(format!("K{}{:02}", ["G", "R", "Y"][(k >= 4) as usize + (k > 4) as usize], self.s[k]), p),
                Viktorija => s(format!("V{}{}", ["R", "M", "B"][(k >= 8) as usize + (k > 8) as usize], self.s[k]), p),
                Cev => s(format!("{}{}", if OTVORI.contains(&k) { "A" } else { "B" }, self.s[k]), p),
            }
        }
        if let Some(k) = self.izabrano {
            let p = broj(k);
            let (d, y) = if matches!(v, Kula(_)) { (0.25, p.1 + p.3 + 4.0) } else { (0.1, p.1 + p.3 - 4.0) };
            o.push(Crtez::Boja([255, 0, 60], px + X0 + K * (p.0 + p.2 * d), py + Y0 + K * y, K * p.2 * (1.0 - 2.0 * d), 4.0));
        }
        let mut t = |t: String, y: f32, b: [u8; 3]| o.push(Crtez::Tekst(t, px + 300.0, py + y, 12.0, b, true, 0.0));
        t(format!("Potezi: {}", self.potezi), 29.0, [70, 10, 120]);
        let najm = if NAJMANJE[i] > 0 { format!("Najmanje: {}", NAJMANJE[i]) } else { String::new() };
        let rek = if self.rekordi[i] > 0 { format!("Rekord: {}   ", self.rekordi[i]) } else { String::new() };
        t(rek + &najm, 42.0, [190, 0, 60]);
        if self.reseno {
            o.push(Crtez::Slika("MINI_BRAVO".into(), px + 134.0, py + 150.0, 250.0, 80.0, CELA));
        }
    }
    /// Imena svih slika koje mini igre mogu da zatraze za trenutno stanje (za testove).
    pub fn slike(&self) -> Vec<String> {
        let mut o = vec![];
        self.scena(&mut o, 0.0, 0.0);
        o.into_iter().filter_map(|c| if let Crtez::Slika(i, ..) = c { Some(i) } else { None }).collect()
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use std::collections::{HashMap, HashSet, VecDeque};
    fn nova(i: usize) -> Mini {
        let mut m = Mini::default();
        m.otvori(i);
        m
    }
    /// Svi sledeci polozaji, dobijeni istim klikovima koje pravi igrac.
    fn dalje(m: &Mini) -> Vec<Mini> {
        let mut o = vec![];
        for a in 0..m.s.len().max(3) {
            if matches!(VRSTE[m.igra.unwrap()], Kula(_)) && a > 2 {
                break;
            }
            let mut x = m.clone();
            match x.potez(a) {
                Ishod::Potez | Ishod::Reseno => o.push(x),
                Ishod::Izbor => {
                    for b in (0..m.s.len().max(3)).filter(|b| *b != a) {
                        if matches!(VRSTE[m.igra.unwrap()], Kula(_)) && b > 2 {
                            break;
                        }
                        let mut y = x.clone();
                        if matches!(VRSTE[m.igra.unwrap()], Rov(..)) && m.s[b] != 0 {
                            continue;
                        }
                        if matches!(y.potez(b), Ishod::Potez | Ishod::Reseno) {
                            o.push(y);
                        }
                    }
                }
                _ => {}
            }
        }
        o
    }
    /// Kljuc polozaja: u rovu su sve plocice osim jedinice jednake.
    fn kljuc(m: &Mini) -> Vec<u8> {
        if matches!(VRSTE[m.igra.unwrap()], Rov(..)) { m.s.iter().map(|x| (*x).min(2)).collect() } else { m.s.clone() }
    }
    fn najkrace(i: usize) -> u32 {
        let m = nova(i);
        let mut vidjeno = HashSet::from([kljuc(&m)]);
        let mut red = VecDeque::from([m]);
        while let Some(m) = red.pop_front() {
            for x in dalje(&m) {
                if x.reseno {
                    return x.potezi;
                }
                if vidjeno.insert(kljuc(&x)) {
                    red.push_back(x);
                }
            }
        }
        panic!("igra {i} nema resenje")
    }
    #[test]
    fn najmanji_broj_poteza() {
        let r: Vec<(usize, u32)> = std::thread::scope(|s| [0, 1, 2, 3, 6, 7, 8, 9, 10].map(|i| s.spawn(move || (i, najkrace(i)))).map(|h| h.join().unwrap()).to_vec());
        println!("{r:?}");
        for (i, n) in r {
            assert_eq!(n, NAJMANJE[i], "igra {i}");
        }
    }
    /// Cev: pretraga sa oba kraja, jer polozaja ima preko tri miliona.
    #[test]
    fn cev_je_resiva() {
        let m = nova(11);
        let cilj: Vec<u8> = (0..10).collect();
        let napred = |s: &Vec<u8>, k: usize| {
            let mut s = s.clone();
            let x = s.remove(k);
            s.push(x);
            s
        };
        let nazad = |s: &Vec<u8>, k: usize| {
            let mut s = s.clone();
            let x = s.pop().unwrap();
            s.insert(k, x);
            s
        };
        let mut a = HashMap::from([(m.s.clone(), 0u32)]);
        let mut b = HashMap::from([(cilj.clone(), 0u32)]);
        let (mut fa, mut fb) = (vec![m.s.clone()], vec![cilj]);
        for d in 1..20 {
            let mut n = vec![];
            for s in &fa {
                for k in OTVORI {
                    let x = napred(s, k);
                    if let Some(e) = b.get(&x) {
                        assert_eq!(d + e, NAJMANJE[11]);
                        return;
                    }
                    if !a.contains_key(&x) {
                        a.insert(x.clone(), d);
                        n.push(x);
                    }
                }
            }
            fa = n;
            let mut n = vec![];
            for s in &fb {
                for k in OTVORI {
                    let x = nazad(s, k);
                    if let Some(e) = a.get(&x) {
                        assert_eq!(d + e, NAJMANJE[11]);
                        return;
                    }
                    if !b.contains_key(&x) {
                        b.insert(x.clone(), d);
                        n.push(x);
                    }
                }
            }
            fb = n;
        }
        panic!("nema resenja");
    }
    /// Parnost permutacije govori da li se klizaljka uopste moze sloziti.
    #[test]
    fn klizaljke_su_resive() {
        for i in 3..6 {
            let m = nova(i);
            let Klizanje(n, ..) = VRSTE[i] else { panic!() };
            let mut v = m.s.clone();
            v.sort();
            assert_eq!(v, (0..(n * n) as u8).collect::<Vec<_>>());
            let z: Vec<u8> = m.s.iter().copied().filter(|x| *x > 0).collect();
            let inv: usize = (0..z.len()).map(|a| z[a..].iter().filter(|b| **b < z[a]).count()).sum();
            let red = n - 1 - m.s.iter().position(|x| *x == 0).unwrap() / n;
            assert_eq!((inv + if n % 2 == 0 { red } else { 0 }) % 2, 0, "igra {i}");
        }
    }
    #[test]
    fn nasumicni_klikovi_i_slike() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/img");
        let mut r = crate::pravila::Slucaj::new(3);
        let mut ime = HashSet::new();
        for i in 0..BROJ {
            let mut m = nova(i);
            let mut a = m.s.clone();
            a.sort();
            for _ in 0..1500 {
                let (x, y) = (r.br(518) as f32, 58.0 + r.br(255) as f32);
                m.mis(x, y);
                m.klik(x, y);
                if r.br(4) == 0 {
                    m.taster([Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole][r.br(4)]);
                }
                ime.extend(m.slike());
            }
            if !matches!(VRSTE[i], Kula(_)) {
                let mut b = m.s.clone();
                b.sort();
                assert_eq!(a, b, "igra {i} je izgubila plocicu");
            }
        }
        ime.extend(Mini::default().slike());
        ime.insert("MINI_BRAVO".into());
        for i in ime {
            assert!(dir.join(format!("{i}.png")).exists(), "nema slike {i}");
        }
    }
}
