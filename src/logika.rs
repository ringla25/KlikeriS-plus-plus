//! Igre za razmisljanje: pitanja iz Kefala, kineska dama i losi susedi.
use crate::igra::Crtez;
use crate::komande::{Komande, K};
use crate::ploca::*;
use crate::polja::*;
use crate::pravila::Slucaj;
use crate::table::KLIKERI;
use crate::zadatak::{zvuk, Ishod};

// ------------------------------------------------------------ Pitanja iz Kefala

#[derive(Clone, Debug)]
pub struct KefPitanje {
    ime: &'static str,
    nivo: usize,
    minuta: f32,
    /// odgovara se jednim dugmetom, bez kucanja
    ponude: bool,
    znaci: Vec<char>,
    od: &'static str,
    do_: &'static str,
}
pub fn kef_pitanja() -> Vec<KefPitanje> {
    include_str!("podaci/kefalo.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let d: Vec<&str> = l.split('|').collect();
            KefPitanje { ime: d[0], nivo: d[1].parse().unwrap(), minuta: d[2].parse().unwrap(), ponude: d[3].starts_with('P'), znaci: d[3].chars().skip(1).collect(), od: d[4], do_: d[5] }
        })
        .collect()
}
impl KefPitanje {
    fn tacno(&self, t: &str) -> bool {
        match (t.parse::<f64>(), self.od.parse::<f64>(), self.do_.parse::<f64>()) {
            (Ok(t), Ok(a), Ok(b)) => t >= a && t <= b,
            _ => t == self.od || t == self.do_,
        }
    }
    fn sat(&self) -> f32 {
        self.minuta.min(5.0) * 60.0
    }
}
pub struct Kefalo {
    q: Vec<KefPitanje>,
    k: usize,
    zadatak: bool,
    unos: String,
    t: f32,
    /// posle odgovora: koliko se jos vidi resenje i da li je bilo tacno
    pauza: Option<(f32, bool)>,
    bodovi: u32,
    kraj: bool,
    otkriveno: bool,
}
const BRISI: usize = 100;
const DALJE: usize = 101;
impl Kefalo {
    pub fn nova(seme: u64, zadatak: bool) -> Tabla<Self> {
        let mut r = Slucaj::new(seme);
        let sva = kef_pitanja();
        let q = if zadatak {
            let v: Vec<_> = sva.iter().filter(|p| p.minuta <= 3.0).collect();
            vec![v[r.br(v.len())].clone()]
        } else {
            // kao u Kefalu: od lakih ka teskim, po jedno iz svakog nivoa
            (1..=10).map(|n| { let v: Vec<_> = sva.iter().filter(|p| p.nivo == n).collect(); v[r.br(v.len())].clone() }).collect()
        };
        Tabla::nova(Kefalo { q, k: 0, zadatak, unos: String::new(), t: 0.0, pauza: None, bodovi: 0, kraj: false, otkriveno: false })
    }
    fn p(&self) -> &KefPitanje {
        &self.q[self.k]
    }
    fn odgovori(&mut self, zvuk: &mut u8) -> Ishod {
        let da = self.p().tacno(&self.unos);
        *zvuk = if da { zvuk::TACNO } else { zvuk::NETACNO };
        if self.zadatak {
            self.kraj = da;
            if !da {
                self.unos.clear();
            }
            return if da { Ishod::Reseno } else { Ishod::Propalo };
        }
        if da {
            let udeo = 1.0 - self.t / self.p().sat();
            self.bodovi += 5 + (5.0 * (udeo * 1.25).min(1.0)).round() as u32;
        }
        self.pauza = Some((if da { 1.0 } else { 3.0 }, da));
        if da { Ishod::Potez } else { Ishod::NeMoze }
    }
    /// Dugmad desno od slike.
    fn tasteri(&self) -> Vec<(usize, Polje)> {
        let (p, n) = (self.p(), self.p().znaci.len());
        let (x, w) = (418.0, 103.0);
        if p.ponude {
            let h = (214.0 / n as f32).min(46.0);
            return (0..n).map(|i| (i, (x + 4.0, 46.0 + h * i as f32, w - 8.0, h - 4.0))).collect();
        }
        let r = (n + 1).div_ceil(3);
        let h = (166.0 / r as f32).min(42.0);
        // cifre stoje kao na telefonu: 1 2 3 gore, a 0 dole
        let red = |i: usize| if n >= 10 && p.znaci[0] == '0' { if i == 0 { 10 } else if i <= 9 { i - 1 } else { 9 } } else { i };
        let mut v: Vec<_> = (0..n).map(|i| { let j = red(i); (i, (x + 34.6 * (j % 3) as f32, 46.0 + h * (j / 3) as f32, 32.6, h - 3.0)) }).collect();
        v.push((BRISI, (x, 216.0, 40.0, 38.0)));
        v.push((DALJE, (x + 43.0, 216.0, 59.0, 38.0)));
        v
    }
}
impl NaPoljima for Kefalo {
    fn polja(&self) -> Vec<(usize, Polje)> {
        if self.kraj || self.pauza.is_some() || self.otkriveno { vec![] } else { self.tasteri() }
    }
    fn komande(&self) -> Komande {
        vec![(K::Strelice, "biraj znak"), (K::Ok, if self.p().ponude { "odgovori" } else { "upiši" })]
    }
    fn slovo(&self, c: char) -> Option<usize> {
        let c = if c == '*' { 'X' } else if c == '/' { ':' } else if c == ',' { '.' } else { c };
        let z = &self.p().znaci;
        z.iter().position(|x| *x == c).or_else(|| z.iter().position(|x| x.to_lowercase().eq(c.to_lowercase()))).filter(|_| !self.polja().is_empty())
    }
    fn brisi(&self) -> Option<usize> {
        (!self.p().ponude && !self.polja().is_empty()).then_some(BRISI)
    }
    fn pritisni(&mut self, i: usize, z: &mut u8) -> Ishod {
        match i {
            BRISI => {
                *z = zvuk::SPUSTI;
                self.unos.pop();
            }
            DALJE if self.unos.is_empty() => return Ishod::Nista,
            DALJE => return self.odgovori(z),
            _ => {
                let c = self.p().znaci[i];
                if self.p().ponude {
                    self.unos = c.to_string();
                    return self.odgovori(z);
                }
                if self.unos.chars().count() >= 8 {
                    return Ishod::NeMoze;
                }
                *z = zvuk::DIGNI;
                self.unos.push(c);
            }
        }
        Ishod::Izbor
    }
    fn napred(&mut self, dt: f32, z: &mut u8) -> Ishod {
        if self.kraj || self.otkriveno {
            return Ishod::Nista;
        }
        if let Some((s, _)) = &mut self.pauza {
            *s -= dt;
            if *s <= 0.0 {
                (self.pauza, self.t) = (None, 0.0);
                self.unos.clear();
                if self.k + 1 == self.q.len() {
                    self.kraj = true;
                    *z = zvuk::TACNO;
                    return Ishod::Reseno;
                }
                self.k += 1;
            }
            return Ishod::Nista;
        }
        self.t += dt;
        if !self.zadatak && self.t > self.p().sat() {
            self.pauza = Some((3.0, false));
            *z = zvuk::NETACNO;
            return Ishod::NeMoze;
        }
        Ishod::Nista
    }
    fn poruka(&self) -> String {
        if self.zadatak { String::new() } else { format!("Pitanje {} od {}", self.k + 1, self.q.len()) }
    }
    fn reseno(&self) -> bool {
        self.kraj
    }
    fn rezultat(&self) -> u32 {
        self.bodovi
    }
    fn nastavi(&mut self) {
        self.unos.clear();
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
    }
    fn crtaj(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        let p = self.p();
        m.boja(o, [236, 230, 250], PUNO);
        m.slika(o, &format!("KP_{}", p.ime), (3.0, 3.0, 410.0, 265.0));
        m.okvir(o, IVICA, (2.0, 2.0, 412.0, 267.0), 1.5);
        let vidi = self.otkriveno || self.pauza.is_some();
        let da = self.pauza.is_some_and(|p| p.1) || self.kraj && self.zadatak;
        let (t, b) = if vidi && !da { (p.od, CRV) } else { (self.unos.as_str(), if da { [0, 140, 60] } else { LJUB }) };
        kutija(o, m, (418.0, 4.0, 103.0, 36.0), if da { [205, 250, 215] } else { PAPIR }, IVICA, 2.0);
        m.tekst(o, t, (422.0, 4.0, 95.0, 36.0), 28.0, b);
        for (i, q) in self.tasteri() {
            let (t, b) = match i {
                BRISI => ("<".to_string(), "CRV"),
                DALJE => ("OK".to_string(), "ZEL"),
                _ => (p.znaci[i].to_string(), "PLA"),
            };
            let tacna = p.ponude && vidi && t == p.od;
            if p.ponude || i >= BRISI {
                m.dugme(o, q, &t, (q.3 * 0.62).min(26.0), if tacna { "ZEL" } else if vidi { "SIV" } else { b });
            } else {
                kutija(o, m, q, PAPIR, IVICA, 1.5);
                m.tekst(o, &t, q, (q.3 * 0.66).min(25.0), LJUB);
            }
        }
        if vidi && !da {
            m.tekst(o, &format!("Tačan odgovor: {}", p.od), (8.0, 271.0, 505.0, 26.0), 24.0, CRV);
        } else if !self.zadatak {
            m.tekst(o, &format!("Pitanje {} od {}     Bodovi: {}", self.k + 1, self.q.len(), self.bodovi), (8.0, 270.0, 300.0, 26.0), 20.0, LJUB);
            sat(o, m, (316.0, 279.0, 200.0, 9.0), 1.0 - self.t / p.sat());
        }
        if self.kraj && !self.zadatak {
            kraj(o, m, "Kraj igre", &format!("Osvojeno bodova: {}", self.bodovi));
        }
    }
}

// ------------------------------------------------------------ Kineska dama

/// Tabla sa 45 rupa u obliku krsta: preskoceni kliker se skida.
pub struct Dama {
    p: Vec<bool>,
    bilo: Vec<Vec<bool>>,
    izabran: Option<usize>,
    pocetak: usize,
    zadatak: bool,
    kraj: bool,
}
const VRATI: usize = 90;
fn rupa(i: usize) -> bool {
    let (x, y) = (i % 9, i / 9);
    (3..6).contains(&x) || (3..6).contains(&y)
}
impl Dama {
    pub fn nova(seme: u64, zadatak: bool) -> Tabla<Self> {
        let mut r = Slucaj::new(seme);
        let mut p = vec![false; 81];
        {
            // unazad od jednog klikera u sredini: raspored je svaki put drugi, a resenje sigurno postoji
            'opet: loop {
                p.fill(false);
                p[40] = true;
                for _ in 0..if zadatak { 7 } else { 23 } {
                    let v: Vec<_> = (0..81).flat_map(|i| [1i32, -1, 9, -9].map(|d| (i as i32, d))).filter(|(i, d)| Self::niz(*i, *d).is_some_and(|(a, b, c)| p[a] && !p[b] && !p[c])).collect();
                    if v.is_empty() {
                        continue 'opet;
                    }
                    let (i, d) = v[r.br(v.len())];
                    let (a, b, c) = Self::niz(i, d).unwrap();
                    (p[a], p[b], p[c]) = (false, true, true);
                }
                break;
            }
        }
        let pocetak = p.iter().filter(|x| **x).count();
        Tabla::nova(Dama { p, bilo: vec![], izabran: None, pocetak, zadatak, kraj: false })
    }
    /// Tri susedne rupe od `i` u smeru `d`.
    fn niz(i: i32, d: i32) -> Option<(usize, usize, usize)> {
        let (x, k) = (i % 9 + if d.abs() == 1 { 2 * d } else { 0 }, i + 2 * d);
        ((0..9).contains(&x) && (0..81).contains(&k) && rupa(i as usize) && rupa((i + d) as usize) && rupa(k as usize)).then_some((i as usize, (i + d) as usize, k as usize))
    }
    fn skokovi(&self, i: usize) -> Vec<(usize, usize)> {
        [1, -1, 9, -9].iter().filter_map(|d| Self::niz(i as i32, *d)).filter(|(a, b, c)| self.p[*a] && self.p[*b] && !self.p[*c]).map(|(_, b, c)| (b, c)).collect()
    }
    fn ostalo(&self) -> usize {
        self.p.iter().filter(|x| **x).count()
    }
    fn nema(&self) -> bool {
        (0..81).all(|i| self.skokovi(i).is_empty())
    }
    fn polje(i: usize) -> Polje {
        (12.0 + 31.0 * (i % 9) as f32, 11.0 + 31.0 * (i / 9) as f32, 30.0, 30.0)
    }
    fn dugmad(&self) -> Vec<(usize, Polje, &'static str)> {
        let mut v = vec![(VRATI, (326.0, 178.0, 170.0, 34.0), "Vrati potez")];
        if !self.zadatak {
            v.push((DALJE, (326.0, 220.0, 170.0, 34.0), "Završi"));
        }
        v
    }
}
impl NaPoljima for Dama {
    fn polja(&self) -> Vec<(usize, Polje)> {
        if self.kraj {
            return vec![];
        }
        (0..81).filter(|i| rupa(*i)).map(|i| (i, Self::polje(i))).chain(self.dugmad().into_iter().map(|d| (d.0, d.1))).collect()
    }
    fn komande(&self) -> Komande {
        vec![(K::Strelice, "biraj polje"), (K::Ok, if self.izabran.is_some() { "skoči ovde" } else { "uzmi kliker" })]
    }
    fn brisi(&self) -> Option<usize> {
        (!self.kraj).then_some(VRATI)
    }
    fn pritisni(&mut self, i: usize, z: &mut u8) -> Ishod {
        if i == VRATI {
            let Some(p) = self.bilo.pop() else { return Ishod::NeMoze };
            (self.p, self.izabran, *z) = (p, None, zvuk::SPUSTI);
            return Ishod::Izbor;
        }
        if i == DALJE {
            (self.kraj, *z) = (true, zvuk::TACNO);
            return Ishod::Reseno;
        }
        if self.p[i] {
            self.izabran = (self.izabran != Some(i)).then_some(i);
            *z = zvuk::DIGNI;
            return Ishod::Izbor;
        }
        let Some(a) = self.izabran else { return Ishod::Nista };
        let Some((b, _)) = self.skokovi(a).into_iter().find(|s| s.1 == i) else { return Ishod::NeMoze };
        self.bilo.push(self.p.clone());
        (self.p[a], self.p[b], self.p[i]) = (false, false, true);
        *z = zvuk::KUGLICA;
        self.izabran = (!self.skokovi(i).is_empty()).then_some(i);
        if self.ostalo() == 1 {
            (self.kraj, *z) = (true, zvuk::TACNO);
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn poruka(&self) -> String {
        if !self.kraj && self.nema() { "Nema više poteza! Vrati potez.".into() } else { format!("Ostalo klikera: {}", self.ostalo()) }
    }
    fn reseno(&self) -> bool {
        self.kraj
    }
    fn rezultat(&self) -> u32 {
        (self.pocetak - self.ostalo()) as u32
    }
    fn nastavi(&mut self) {
        self.izabran = None;
    }
    fn crtaj(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_L", PUNO);
        for (x, y, w, h) in [(98.0, 4.0, 103.0, 292.0), (4.0, 98.0, 292.0, 103.0)] {
            m.boja(o, IVICA, (x, y, w, h));
        }
        for (x, y, w, h) in [(100.0, 6.0, 99.0, 288.0), (6.0, 100.0, 288.0, 99.0)] {
            m.boja(o, [250, 214, 140], (x, y, w, h));
        }
        let ciljevi: Vec<usize> = self.izabran.map_or(vec![], |i| self.skokovi(i).into_iter().map(|s| s.1).collect());
        for i in (0..81).filter(|i| rupa(*i)) {
            let p = Self::polje(i);
            m.slika(o, "RUPA", (p.0 + 3.0, p.1 + 3.0, 24.0, 24.0));
            if self.p[i] {
                if self.izabran == Some(i) {
                    m.slika(o, "SJAJ", (p.0 - 9.0, p.1 - 9.0, 48.0, 48.0));
                }
                m.slika(o, KLIKERI[(i % 9 + 2 * (i / 9)) % 5], (p.0 + 1.0, p.1 + 1.0, 28.0, 28.0));
            } else if ciljevi.contains(&i) {
                m.slika(o, "TACKA_B", (p.0 + 9.0, p.1 + 9.0, 12.0, 12.0));
            }
        }
        m.tekst(o, "Ostalo klikera", (310.0, 30.0, 202.0, 30.0), 25.0, LJUB);
        m.tekst(o, &self.ostalo().to_string(), (310.0, 62.0, 202.0, 60.0), 56.0, CRV);
        let t = if self.kraj { "" } else if self.nema() { "Nema više poteza!" } else { "Cilj: samo jedan kliker" };
        m.tekst(o, t, (310.0, 130.0, 202.0, 30.0), 20.0, if self.nema() { CRV } else { LJUB });
        for (_, p, t) in self.dugmad() {
            m.dugme(o, p, t, 21.0, "PLA");
        }
        if self.kraj && !self.zadatak {
            kraj(o, m, if self.ostalo() == 1 { "Savršeno!" } else { "Kraj igre" }, &format!("Skinuto klikera: {}", self.rezultat()));
        }
    }
}

// ------------------------------------------------------------ Susedi

/// Rasporedi klikere cetiri boje tako da zabranjeni susedi ne budu jedan do drugog.
pub struct Susedi {
    n: usize,
    p: Vec<Option<u8>>,
    stalna: Vec<bool>,
    resenje: Vec<u8>,
    zabrana: Vec<(u8, u8)>,
    boja: u8,
    t: f32,
    otkriveno: bool,
}
const PALETA: usize = 60;
const BOJE4: [&str; 4] = ["KLIK_R", "KLIK_B", "KLIK_G", "KLIK_Y"];
/// Cetrnaest nivoa igre "Obojena tabla": koja boja ne sme uz koje.
const ZABRANE: [&[(u8, u8)]; 14] = [
    &[(0, 2), (0, 3)], &[(1, 2), (1, 3)], &[(0, 2), (0, 1)], &[(2, 0), (2, 3)], &[(2, 1), (2, 3)], &[(0, 1), (0, 3)], &[(1, 2), (1, 0)],
    &[(1, 0), (1, 3)], &[(3, 0), (3, 2)], &[(3, 1), (3, 0)], &[(0, 0), (1, 1), (2, 2), (3, 3)], &[(2, 1), (3, 0)], &[(1, 3), (2, 0)], &[(2, 3), (1, 0)],
];
impl Susedi {
    pub fn nova(seme: u64, zadatak: bool) -> Tabla<Self> {
        let mut r = Slucaj::new(seme);
        let n = if zadatak { 4 } else { 6 };
        let zabrana = ZABRANE[r.br(14)].to_vec();
        // polazi od nasumicnog rasporeda i zamenjuje dva polja dok ima zabranjenih suseda
        let mut s: Vec<u8> = (0..n * n).map(|i| (i % 4) as u8).collect();
        r.promesaj(&mut s);
        let losih = |s: &[u8]| (0..n * n).map(|i| Self::susedi(n, i).filter(|j| *j > i && zabrana.iter().any(|z| *z == (s[i], s[*j]) || *z == (s[*j], s[i]))).count()).sum::<usize>();
        let (mut l, mut k) = (losih(&s), 0);
        while l > 0 {
            let (a, b) = (r.br(n * n), r.br(n * n));
            s.swap(a, b);
            let l2 = losih(&s);
            k += 1;
            if l2 <= l || r.br(100) < [6, 2, 0][(k / 3000 % 3) as usize] { l = l2 } else { s.swap(a, b) }
            if k % 20000 == 0 {
                r.promesaj(&mut s);
                l = losih(&s);
            }
        }
        let mut red: Vec<usize> = (0..n * n).collect();
        r.promesaj(&mut red);
        let mut stalna = vec![false; n * n];
        red.iter().take(n * n / 3).for_each(|i| stalna[*i] = true);
        let p = (0..n * n).map(|i| stalna[i].then_some(s[i])).collect();
        Tabla::nova(Susedi { n, p, stalna, resenje: s, zabrana, boja: 0, t: 0.0, otkriveno: false })
    }
    fn susedi(n: usize, i: usize) -> impl Iterator<Item = usize> {
        let (x, y) = ((i % n) as i32, (i / n) as i32);
        [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |(a, b)| (x + a, y + b)).filter(move |(a, b)| (0..n as i32).contains(a) && (0..n as i32).contains(b)).map(move |(a, b)| b as usize * n + a as usize)
    }
    fn lose(&self, i: usize) -> bool {
        let Some(a) = self.p[i] else { return false };
        Self::susedi(self.n, i).any(|j| self.p[j].is_some_and(|b| self.zabrana.contains(&(a, b)) || self.zabrana.contains(&(b, a))))
    }
    fn ostalo(&self, b: u8) -> i32 {
        (self.n * self.n / 4) as i32 - self.p.iter().filter(|x| **x == Some(b)).count() as i32
    }
    fn polje(&self, i: usize) -> Polje {
        let k = 282.0 / self.n as f32;
        (10.0 + k * (i % self.n) as f32, 9.0 + k * (i / self.n) as f32, k - 2.0, k - 2.0)
    }
    fn paleta(b: usize) -> Polje {
        (308.0 + 53.0 * b as f32, 214.0, 49.0, 76.0)
    }
}
impl NaPoljima for Susedi {
    fn polja(&self) -> Vec<(usize, Polje)> {
        if self.reseno() || self.otkriveno {
            return vec![];
        }
        (0..self.p.len()).filter(|i| !self.stalna[*i]).map(|i| (i, self.polje(i))).chain((0..4).map(|b| (PALETA + b, Self::paleta(b)))).collect()
    }
    fn komande(&self) -> Komande {
        vec![(K::Strelice, "biraj polje ili boju"), (K::Ok, "stavi ili skloni")]
    }
    fn slovo(&self, c: char) -> Option<usize> {
        c.to_digit(10).filter(|c| (1..5).contains(c) && !self.polja().is_empty()).map(|c| PALETA + c as usize - 1)
    }
    fn pritisni(&mut self, i: usize, z: &mut u8) -> Ishod {
        if i >= PALETA {
            (self.boja, *z) = ((i - PALETA) as u8, zvuk::DIGNI);
            return Ishod::Izbor;
        }
        if self.p[i] == Some(self.boja) {
            (self.p[i], *z) = (None, zvuk::SPUSTI);
            return Ishod::Potez;
        }
        if self.ostalo(self.boja) <= 0 {
            return Ishod::NeMoze;
        }
        (self.p[i], *z) = (Some(self.boja), zvuk::KUGLICA);
        if self.reseno() {
            *z = zvuk::TACNO;
            return Ishod::Reseno;
        }
        Ishod::Potez
    }
    fn napred(&mut self, dt: f32, _: &mut u8) -> Ishod {
        if !self.reseno() {
            self.t += dt;
        }
        Ishod::Nista
    }
    fn reseno(&self) -> bool {
        !self.otkriveno && self.p.iter().all(|x| x.is_some()) && (0..self.p.len()).all(|i| !self.lose(i))
    }
    fn rezultat(&self) -> u32 {
        self.t as u32
    }
    fn otkrij(&mut self) {
        self.otkriveno = true;
        self.p = self.resenje.iter().map(|b| Some(*b)).collect();
    }
    fn crtaj(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, "TABLA_U", PUNO);
        m.boja(o, IVICA, (7.0, 6.0, 286.0, 286.0));
        for i in 0..self.p.len() {
            let p = self.polje(i);
            m.boja(o, if self.lose(i) { [255, 150, 150] } else if self.stalna[i] { [226, 214, 240] } else { PAPIR }, p);
            if let Some(b) = self.p[i] {
                m.slika(o, BOJE4[b as usize], (p.0 + 3.0, p.1 + 3.0, p.2 - 6.0, p.3 - 6.0));
            }
        }
        m.tekst(o, "Ne smeju jedan do drugog:", (302.0, 12.0, 216.0, 26.0), 19.0, LJUB);
        for (j, (a, b)) in self.zabrana.iter().enumerate() {
            let y = 42.0 + 38.0 * j as f32;
            kutija(o, m, (346.0, y, 128.0, 35.0), PAPIR, IVICA, 1.5);
            m.slika(o, BOJE4[*a as usize], (358.0, y + 3.0, 29.0, 29.0));
            m.slika(o, "KRSTIC", (396.0, y + 4.0, 27.0, 27.0));
            m.slika(o, BOJE4[*b as usize], (433.0, y + 3.0, 29.0, 29.0));
        }
        for b in 0..4 {
            let p = Self::paleta(b);
            let sad = self.boja as usize == b;
            kutija(o, m, p, if sad { [255, 236, 130] } else { PAPIR }, if sad { CRV } else { IVICA }, if sad { 3.0 } else { 1.5 });
            m.slika(o, BOJE4[b], (p.0 + 6.0, p.1 + 6.0, 37.0, 37.0));
            m.tekst(o, &self.ostalo(b as u8).to_string(), (p.0, p.1 + 46.0, p.2, 26.0), 24.0, LJUB);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use crate::disk::Izvori;
    use crate::zadatak::Zadatak;
    #[test]
    fn kefalo_pitanja_su_ispravna() {
        let iz = Izvori::za_probu();
        let sva = kef_pitanja();
        assert_eq!(sva.len(), 224);
        // slika nema u javnoj verziji
        let ima = iz.velicina(&format!("KP_{}", sva[0].ime)).is_some();
        for p in &sva {
            assert!(p.tacno(p.od) && p.tacno(p.do_) && !p.tacno("@"), "{}", p.ime);
            assert!(p.od.chars().all(|c| p.znaci.contains(&c)), "{}: {}", p.ime, p.od);
            assert!(!p.ponude || p.od.chars().count() == 1, "{}", p.ime);
            assert!(!ima || iz.velicina(&format!("KP_{}", p.ime)).is_some(), "nema slike {}", p.ime);
        }
        assert!((1..=10).all(|n| sva.iter().filter(|p| p.nivo == n).count() > 5));
    }
    #[test]
    fn kefalo_do_kraja() {
        for zadatak in [false, true] {
            for seme in 0..60 {
                let mut k = Kefalo::nova(seme, zadatak);
                for _ in 0..k.i.q.len() {
                    let p = k.i.p().clone();
                    p.od.chars().for_each(|c| { k.taster(crate::igra::Taster::Slovo(c)); });
                    if !p.ponude {
                        k.taster(crate::igra::Taster::Slovo('?'));
                        let (_, d) = *k.i.polja().iter().find(|x| x.0 == DALJE).unwrap();
                        assert!(k.klik(d.0 + 5.0, d.1 + 5.0) != Ishod::NeMoze, "{}", p.ime);
                    }
                    k.napred(1.1);
                }
                assert!(k.reseno() && (zadatak || k.rezultat() == 100), "{seme} {}", k.rezultat());
            }
        }
        let mut k = Kefalo::nova(3, false);
        (0..200).for_each(|_| { k.napred(20.0); });
        assert!(k.reseno() && k.rezultat() == 0);
    }
    #[test]
    fn dama_ima_resenje() {
        fn resi(d: &mut Dama) -> bool {
            if d.ostalo() == 1 { return true; }
            for i in 0..81 {
                for (b, c) in d.skokovi(i) {
                    (d.p[i], d.p[b], d.p[c]) = (false, false, true);
                    if resi(d) { return true; }
                    (d.p[i], d.p[b], d.p[c]) = (true, true, false);
                }
            }
            false
        }
        assert_eq!((0..81).filter(|i| rupa(*i)).count(), 45);
        assert_eq!(Dama::nova(1, false).i.ostalo(), 24);
        for seme in 0..60 {
            let mut d = Dama::nova(seme, true);
            assert_eq!(d.i.ostalo(), 8);
            assert!(resi(&mut d.i), "{seme}");
        }
    }
    #[test]
    fn susedi_imaju_resenje_i_priznaju_ga() {
        for zadatak in [false, true] {
            for seme in 0..120 {
                let mut s = Susedi::nova(seme, zadatak);
                assert!(!s.reseno());
                let mut z = 0;
                let res = s.i.resenje.clone();
                let mut kraj = Ishod::Nista;
                for (i, b) in res.iter().enumerate().filter(|(i, _)| !Susedi::nova(seme, zadatak).i.stalna[*i]) {
                    s.i.pritisni(PALETA + *b as usize, &mut z);
                    kraj = s.i.pritisni(i, &mut z);
                    assert!(matches!(kraj, Ishod::Potez | Ishod::Reseno));
                }
                assert!(kraj == Ishod::Reseno && s.reseno(), "{seme}");
            }
        }
    }
}
