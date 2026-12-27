//! Sahovski problemi: mat u jednom ili dva potrebna poteza. Priznaje se svaki potez koji zaista vodi u mat, ne samo onaj iz baze.
use crate::igra::Crtez;
use crate::ploca::*;
use crate::pravila::Slucaj;
use crate::zadatak::{zvuk, Ishod, Zadatak, SIRINA, VISINA};

/// Polje 0 je a8, 63 je h1. Figure su slova kao u FEN zapisu, prazno je tacka.
#[derive(Clone, PartialEq, Debug)]
pub struct Polozaj {
    p: [u8; 64],
    beli: bool,
    /// rokade: KQkq
    rok: [bool; 4],
    ep: Option<usize>,
}
type Potez = (usize, usize);
fn beo(c: u8) -> bool {
    c.is_ascii_uppercase()
}
fn ime_polja(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    let (x, y) = (b.first()?.checked_sub(b'a')? as usize, b.get(1)?.checked_sub(b'1')? as usize);
    (x < 8 && y < 8).then_some((7 - y) * 8 + x)
}
const PRAVO: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const KOSO: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const KONJ: [(i32, i32); 8] = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];
fn idi(s: usize, (dx, dy): (i32, i32)) -> Option<usize> {
    let (x, y) = ((s % 8) as i32 + dx, (s / 8) as i32 + dy);
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as usize)
}
impl Polozaj {
    pub fn iz_fen(t: &str) -> Option<Polozaj> {
        let d: Vec<&str> = t.split_whitespace().collect();
        let mut p = [b'.'; 64];
        let mut i = 0;
        for c in d.first()?.bytes() {
            match c {
                b'/' => {}
                b'1'..=b'8' => i += (c - b'0') as usize,
                _ => {
                    *p.get_mut(i)? = c;
                    i += 1;
                }
            }
        }
        let r = d.get(2)?;
        Some(Polozaj { p, beli: *d.get(1)? == "w", rok: ['K', 'Q', 'k', 'q'].map(|c| r.contains(c)), ep: d.get(3).and_then(|e| ime_polja(e)) })
    }
    fn klizi(&self, s: usize, smer: &[(i32, i32)], daleko: bool, mut f: impl FnMut(usize, u8) -> bool) -> bool {
        for d in smer {
            let mut q = s;
            while let Some(n) = idi(q, *d) {
                if f(n, self.p[n]) {
                    return true;
                }
                if self.p[n] != b'.' || !daleko {
                    break;
                }
                q = n;
            }
        }
        false
    }
    fn napadnuto(&self, s: usize, od_belog: bool) -> bool {
        let je = |c: u8, v: &[u8]| c != b'.' && beo(c) == od_belog && v.contains(&c.to_ascii_lowercase());
        let dy = if od_belog { 1 } else { -1 };
        self.klizi(s, &PRAVO, true, |_, c| je(c, b"rq"))
            || self.klizi(s, &KOSO, true, |_, c| je(c, b"bq"))
            || self.klizi(s, &KONJ, false, |_, c| je(c, b"n"))
            || self.klizi(s, &PRAVO, false, |_, c| je(c, b"k"))
            || self.klizi(s, &KOSO, false, |_, c| je(c, b"k"))
            || [(1, dy), (-1, dy)].iter().filter_map(|d| idi(s, *d)).any(|q| je(self.p[q], b"p"))
    }
    fn sah(&self, beli: bool) -> bool {
        let k = if beli { b'K' } else { b'k' };
        self.p.iter().position(|c| *c == k).is_some_and(|s| self.napadnuto(s, !beli))
    }
    pub fn povuci(&self, (a, b): Potez) -> Polozaj {
        let mut n = self.clone();
        let c = n.p[a];
        n.p[a] = b'.';
        n.p[b] = c;
        n.ep = None;
        n.beli = !self.beli;
        match c.to_ascii_lowercase() {
            b'p' => {
                if Some(b) == self.ep {
                    n.p[a / 8 * 8 + b % 8] = b'.';
                }
                if a.abs_diff(b) == 16 {
                    n.ep = Some((a + b) / 2);
                }
                if b / 8 == 0 || b / 8 == 7 {
                    n.p[b] = if beo(c) { b'Q' } else { b'q' };
                }
            }
            b'k' => {
                let r = if beo(c) { 0 } else { 2 };
                (n.rok[r], n.rok[r + 1]) = (false, false);
                if a.abs_diff(b) == 2 {
                    let (od, na) = if b > a { (a + 3, a + 1) } else { (a - 4, a - 1) };
                    n.p[na] = n.p[od];
                    n.p[od] = b'.';
                }
            }
            _ => {}
        }
        for (i, s) in [63, 56, 7, 0].into_iter().enumerate() {
            if a == s || b == s {
                n.rok[i] = false;
            }
        }
        n
    }
    pub fn potezi(&self) -> Vec<Potez> {
        let mut v = vec![];
        for a in 0..64 {
            let c = self.p[a];
            if c == b'.' || beo(c) != self.beli {
                continue;
            }
            let mut dodaj = |b: usize, x: u8| {
                if x == b'.' || beo(x) != self.beli {
                    v.push((a, b));
                }
                false
            };
            match c.to_ascii_lowercase() {
                b'r' => _ = self.klizi(a, &PRAVO, true, dodaj),
                b'b' => _ = self.klizi(a, &KOSO, true, dodaj),
                b'q' => {
                    self.klizi(a, &PRAVO, true, &mut dodaj);
                    self.klizi(a, &KOSO, true, dodaj);
                }
                b'n' => _ = self.klizi(a, &KONJ, false, dodaj),
                b'k' => {
                    self.klizi(a, &PRAVO, false, &mut dodaj);
                    self.klizi(a, &KOSO, false, &mut dodaj);
                    let r = if self.beli { 0 } else { 2 };
                    let slobodno = |v: &[usize]| v.iter().all(|s| self.p[*s] == b'.');
                    let mirno = |v: &[usize]| v.iter().all(|s| !self.napadnuto(*s, !self.beli));
                    if self.rok[r] && slobodno(&[a + 1, a + 2]) && mirno(&[a, a + 1, a + 2]) {
                        v.push((a, a + 2));
                    }
                    if self.rok[r + 1] && slobodno(&[a - 1, a - 2, a - 3]) && mirno(&[a, a - 1, a - 2]) {
                        v.push((a, a - 2));
                    }
                }
                _ => {
                    let dy = if self.beli { -1 } else { 1 };
                    if let Some(b) = idi(a, (0, dy)).filter(|b| self.p[*b] == b'.') {
                        v.push((a, b));
                        if a / 8 == if self.beli { 6 } else { 1 } {
                            v.extend(idi(b, (0, dy)).filter(|b| self.p[*b] == b'.').map(|b| (a, b)));
                        }
                    }
                    for b in [(1, dy), (-1, dy)].iter().filter_map(|d| idi(a, *d)) {
                        if self.p[b] != b'.' && beo(self.p[b]) != self.beli || self.ep == Some(b) {
                            v.push((a, b));
                        }
                    }
                }
            }
        }
        v.retain(|m| !self.povuci(*m).sah(self.beli));
        v
    }
    pub fn mat(&self) -> bool {
        self.sah(self.beli) && self.potezi().is_empty()
    }
    /// Da li strana na potezu ima prinudni mat u najvise `n` svojih poteza.
    fn matira(&self, n: u32) -> bool {
        self.potezi().into_iter().any(|m| self.vodi_u_mat(m, n))
    }
    fn vodi_u_mat(&self, m: Potez, n: u32) -> bool {
        let p = self.povuci(m);
        if p.mat() {
            return true;
        }
        let o = p.potezi();
        n > 1 && !o.is_empty() && o.into_iter().all(|x| p.povuci(x).matira(n - 1))
    }
}

pub struct Problem {
    pub p: Polozaj,
    /// resenje iz baze: moj, protivnikov, moj...
    pub potezi: Vec<Potez>,
}
pub fn problemi() -> Vec<Problem> {
    include_str!("podaci/sah.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let (f, m) = l.split_once('|')?;
            let m: Vec<Potez> = m.split(' ').filter_map(|m| Some((ime_polja(m.get(..2)?)?, ime_polja(m.get(2..4)?)?))).collect();
            // u bazi prvi potez vuce protivnik, a zadatak pocinje posle njega
            Some(Problem { p: Polozaj::iz_fen(f)?.povuci(*m.first()?), potezi: m[1..].to_vec() })
        })
        .collect()
}

const KRUGOVA: u32 = 8;
const T: Polje = (18.0, 18.0, 264.0, 264.0);
const K: f32 = 33.0;
pub struct Sah {
    r: Slucaj,
    svi: Vec<Problem>,
    zadatak: bool,
    red: Vec<usize>,
    krug: u32,
    bodovi: u32,
    t: f32,
    p: Polozaj,
    ja_beli: bool,
    ostalo: u32,
    drzi: Option<usize>,
    /// kursor na tabli (0..64 u koordinatama ekrana) za daljinski
    kursor: Option<usize>,
    poslednji: Option<Potez>,
    /// protivnikov odgovor koji ceka da se povuce
    odgovor: Option<Potez>,
    pauza: f32,
    dobro: bool,
    kraj: bool,
    pokazi: Option<Potez>,
    zvuk: u8,
}
impl Sah {
    pub fn nova(seme: u64, zadatak: bool) -> Sah {
        let mut r = Slucaj::new(seme);
        let svi = problemi();
        let (mut a, mut b): (Vec<usize>, Vec<usize>) = (0..svi.len()).partition(|i| svi[*i].potezi.len() == 1);
        r.promesaj(&mut a);
        r.promesaj(&mut b);
        let red = if zadatak { vec![if r.br(3) == 0 { a[0] } else { b[0] }] } else { a[..3].iter().chain(&b[..5]).copied().collect() };
        let p = svi[red[0]].p.clone();
        let mut s = Sah { r, svi, zadatak, red, krug: 0, bodovi: 0, t: 0.0, ja_beli: p.beli, p, ostalo: 0, drzi: None, kursor: None, poslednji: None, odgovor: None, pauza: 0.0, dobro: false, kraj: false, pokazi: None, zvuk: 0 };
        s.postavi();
        s
    }
    fn problem(&self) -> &Problem {
        &self.svi[self.red[self.krug as usize]]
    }
    fn postavi(&mut self) {
        self.p = self.problem().p.clone();
        self.ja_beli = self.p.beli;
        self.ostalo = self.problem().potezi.len() as u32 / 2 + 1;
        (self.drzi, self.kursor, self.poslednji, self.odgovor, self.pokazi, self.dobro) = (None, None, None, None, None, false);
    }
    fn vreme(&self) -> f32 {
        if self.problem().potezi.len() == 1 { 60.0 } else { 120.0 }
    }
    fn polje(&self, x: f32, y: f32) -> Option<usize> {
        u((T.0 + 0.01, T.1 + 0.01, 263.9, 263.9), x, y).then(|| {
            let s = ((y - T.1) / K) as usize * 8 + ((x - T.0) / K) as usize;
            if self.ja_beli { s } else { 63 - s }
        })
    }
    fn mesto(&self, s: usize) -> Polje {
        let s = if self.ja_beli { s } else { 63 - s };
        (T.0 + K * (s % 8) as f32, T.1 + K * (s / 8) as f32, K, K)
    }
    fn na_potezu(&self) -> bool {
        !self.kraj && self.pauza <= 0.0 && self.odgovor.is_none()
    }
    fn moja(&self, s: usize) -> bool {
        self.p.p[s] != b'.' && beo(self.p.p[s]) == self.ja_beli
    }
    fn greska(&mut self) -> Ishod {
        self.zvuk = zvuk::NETACNO;
        if self.zadatak {
            self.kraj = true;
            return Ishod::Propalo;
        }
        self.pokazi = self.problem().potezi.first().copied();
        self.p = self.problem().p.clone();
        self.poslednji = None;
        self.pauza = 3.0;
        Ishod::NeMoze
    }
    fn igraj(&mut self, m: Potez) -> Ishod {
        let dobar = self.p.vodi_u_mat(m, self.ostalo);
        self.drzi = None;
        let iz_baze = self.problem().potezi.first() == Some(&m) && self.p == self.problem().p;
        self.p = self.p.povuci(m);
        self.poslednji = Some(m);
        if !dobar {
            return self.greska();
        }
        if self.p.mat() {
            self.zvuk = zvuk::TACNO;
            self.dobro = true;
            self.bodovi += 5 + (5.0 * (1.25 - 1.25 * self.t / self.vreme()).clamp(0.0, 1.0)).round() as u32;
            if self.zadatak {
                self.kraj = true;
                return Ishod::Reseno;
            }
            self.pauza = 1.4;
            return Ishod::Potez;
        }
        self.ostalo -= 1;
        let o = self.p.potezi();
        self.odgovor = if iz_baze { self.problem().potezi.get(1).copied() } else { None }.or(Some(o[self.r.br(o.len())]));
        self.pauza = 0.7;
        self.zvuk = zvuk::SPUSTI;
        Ishod::Potez
    }
}
impl Zadatak for Sah {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj figuru ili polje"), (K::Ok, "uzmi ili spusti")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        let Some(s) = self.polje(x, y).filter(|_| self.na_potezu()) else { return Ishod::Nista };
        if self.moja(s) {
            self.drzi = if self.drzi == Some(s) { None } else { Some(s) };
            self.zvuk = zvuk::DIGNI;
            return Ishod::Izbor;
        }
        match self.drzi {
            Some(a) if self.p.potezi().contains(&(a, s)) => self.igraj((a, s)),
            Some(_) => {
                self.drzi = None;
                self.zvuk = 0;
                Ishod::Izbor
            }
            None => Ishod::Nista,
        }
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.na_potezu() && self.polje(x, y).is_some_and(|s| self.moja(s) || self.drzi.is_some_and(|a| self.p.potezi().contains(&(a, s))))
    }
    fn taster(&mut self, t: crate::igra::Taster) -> Ishod {
        use crate::igra::Taster;
        if !self.na_potezu() {
            return Ishod::Nista;
        }
        let ekran = self.kursor.unwrap_or_else(|| {
            // pocni na prvoj figuri igraca
            let s = (0..64).find(|s| self.moja(*s)).unwrap_or(28);
            if self.ja_beli { s } else { 63 - s }
        });
        let (x, y) = (ekran % 8, ekran / 8);
        match t {
            Taster::Levo => self.kursor = Some(y * 8 + (x + 7) % 8),
            Taster::Desno => self.kursor = Some(y * 8 + (x + 1) % 8),
            Taster::Gore => self.kursor = Some(((y + 7) % 8) * 8 + x),
            Taster::Dole => self.kursor = Some(((y + 1) % 8) * 8 + x),
            Taster::Potvrda | Taster::Razmak => {
                self.kursor = Some(ekran);
                let s = if self.ja_beli { ekran } else { 63 - ekran };
                let p = self.mesto(s);
                return self.klik(p.0 + K / 2.0, p.1 + K / 2.0);
            }
            _ => return Ishod::Nista,
        }
        self.zvuk = 0;
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if self.kraj {
            return Ishod::Nista;
        }
        if self.pauza > 0.0 {
            self.pauza -= dt;
            if self.pauza > 0.0 {
                return Ishod::Nista;
            }
            if let Some(m) = self.odgovor.take() {
                self.p = self.p.povuci(m);
                self.poslednji = Some(m);
                self.zvuk = zvuk::SPUSTI;
                return Ishod::Izbor;
            }
            self.zvuk = 0;
            self.krug += 1;
            self.t = 0.0;
            if self.krug == KRUGOVA {
                self.krug -= 1;
                self.kraj = true;
                return Ishod::Reseno;
            }
            self.postavi();
            return Ishod::Nista;
        }
        self.t += dt;
        if !self.zadatak && self.t > self.vreme() {
            return self.greska();
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        if self.dobro {
            "Šah-mat!".into()
        } else if self.pokazi.is_some() {
            "Trebalo je početi označenim potezom.".into()
        } else if self.zadatak {
            String::new()
        } else {
            format!("Problem {} od {KRUGOVA}", self.krug + 1)
        }
    }
    fn reseno(&self) -> bool {
        self.kraj && (!self.zadatak || self.dobro)
    }
    fn rezultat(&self) -> u32 {
        self.bodovi
    }
    fn nastavi(&mut self) {
        self.kraj = false;
        self.pauza = 0.0;
        self.postavi();
    }
    fn otkrij(&mut self) {
        self.postavi();
        self.pokazi = self.problem().potezi.first().copied();
        self.kraj = true;
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_Z", (0.0, 0.0, SIRINA, VISINA));
        m.boja(o, [70, 40, 20], (T.0 - 5.0, T.1 - 5.0, T.2 + 10.0, T.3 + 10.0));
        let cilj: Vec<usize> = self.drzi.map_or(vec![], |a| self.p.potezi().iter().filter(|m| m.0 == a).map(|m| m.1).collect());
        for s in 0..64 {
            let p = self.mesto(s);
            let svetlo = (s % 8 + s / 8) % 2 == 0;
            let mut b: Rgb = if svetlo { [250, 226, 178] } else { [190, 122, 70] };
            if self.poslednji.is_some_and(|m| m.0 == s || m.1 == s) {
                b = if svetlo { [250, 238, 120] } else { [214, 178, 60] };
            }
            if self.pokazi.is_some_and(|m| m.0 == s || m.1 == s) {
                b = [110, 220, 130];
            }
            if self.drzi == Some(s) {
                b = [120, 190, 255];
            }
            m.boja(o, b, p);
            let c = self.p.p[s];
            if c != b'.' {
                let ime = format!("SAH_{}{}", if beo(c) { "B" } else { "C" }, c.to_ascii_uppercase() as char);
                m.slika(o, &ime, (p.0 + 1.0, p.1 + 1.0, K - 2.0, K - 2.0));
            }
            if cilj.contains(&s) {
                m.slika(o, "KLIK_B", (p.0 + 11.0, p.1 + 11.0, 11.0, 11.0));
            }
            if self.kursor.is_some_and(|k| (if self.ja_beli { k } else { 63 - k }) == s) {
                m.okvir(o, [255, 200, 0], p, 2.5);
            }
        }
        let n = self.problem().potezi.len() / 2 + 1;
        m.boja(o, [255, 252, 240], (304.0, 18.0, 203.0, 264.0));
        m.slika(o, if self.ja_beli { "SAH_BK" } else { "SAH_CK" }, (375.0, 26.0, 62.0, 62.0));
        m.tekst(o, if self.ja_beli { "Igraš belim" } else { "Igraš crnim" }, (310.0, 92.0, 191.0, 28.0), 25.0, LJUB);
        m.tekst(o, &format!("Mat u {n} {}", if n == 1 { "potezu" } else { "poteza" }), (310.0, 124.0, 191.0, 34.0), 32.0, CRV);
        m.pasus(o, if n == 1 { "Nađi potez posle kog protivnik nema odbranu." } else { "Nađi prvi potez, sačekaj odgovor, pa matiraj." }, 314.0, 168.0, 183.0, 19.0, LJUB);
        if !self.zadatak {
            let d = 1.0 - (self.t / self.vreme()).clamp(0.0, 1.0);
            m.tekst(o, &format!("Bodovi: {}", self.bodovi), (310.0, 236.0, 191.0, 24.0), 21.0, LJUB);
            m.boja(o, [120, 100, 150], (316.0, 268.0, 179.0, 7.0));
            m.boja(o, if d > 0.3 { [40, 190, 90] } else { [235, 50, 60] }, (317.0, 269.0, 177.0 * d, 5.0));
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn prebroj(p: &Polozaj, n: u32) -> usize {
        if n == 0 { 1 } else { p.potezi().into_iter().map(|m| prebroj(&p.povuci(m), n - 1)).sum() }
    }
    /// Poznati brojevi poteza za dva proverena polozaja: rokade, en passant, veziva i sahovi.
    #[test]
    fn broj_poteza_je_poznat() {
        let p = Polozaj::iz_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -").unwrap();
        assert_eq!([1, 2, 3].map(|n| prebroj(&p, n)), [20, 400, 8902]);
        let p = Polozaj::iz_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -").unwrap();
        assert_eq!([1, 2, 3].map(|n| prebroj(&p, n)), [48, 2039, 97862]);
        let p = Polozaj::iz_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -").unwrap();
        assert_eq!([1, 2, 3, 4].map(|n| prebroj(&p, n)), [14, 191, 2812, 43238]);
    }
    #[test]
    fn svaki_problem_je_resiv_i_tacan() {
        let v = problemi();
        assert!(v.len() > 100);
        for q in &v {
            let n = q.potezi.len() as u32 / 2 + 1;
            assert!(q.p.vodi_u_mat(q.potezi[0], n));
            assert!(n == 1 || !q.p.matira(n - 1), "ima i brzi mat");
            assert!(q.potezi.iter().fold(q.p.clone(), |p, m| p.povuci(*m)).mat());
        }
    }
    #[test]
    fn cela_igra_kroz_klikove() {
        let mut s = Sah::nova(4, false);
        let mut n = 0;
        while !s.reseno() {
            n += 1;
            assert!(n < 9000);
            if s.na_potezu() {
                let k = if s.poslednji.is_some() { 2 } else { 0 };
                let (a, b) = s.problem().potezi[k];
                for q in [a, b] {
                    let p = s.mesto(q);
                    assert!(s.moze(p.0 + 9.0, p.1 + 9.0));
                    s.klik(p.0 + 9.0, p.1 + 9.0);
                }
            }
            s.napred(0.1);
        }
        assert_eq!(s.rezultat(), 80);
        let mut z = Sah::nova(4, true);
        let los = z.p.potezi().into_iter().find(|m| !z.p.vodi_u_mat(*m, z.ostalo)).unwrap();
        assert_eq!(z.igraj(los), Ishod::Propalo);
        z.nastavi();
        assert!(z.p == z.problem().p && z.na_potezu());
    }
}
