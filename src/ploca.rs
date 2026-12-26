//! Zajednicki delovi ekrana koji se crtaju od gotovih slicica: natpisi, dugmad, prozorcici.
use crate::igra::{Crtez, Pismo};
use crate::slova;

pub const CELA: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
pub type Rgb = [u8; 3];
pub const LJUB: Rgb = [80, 16, 130];
pub const CRV: Rgb = [206, 16, 60];
pub const TAMNO: Rgb = [60, 0, 110];
pub type Polje = (f32, f32, f32, f32);

pub fn u((a, b, w, h): Polje, x: f32, y: f32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}

/// Bira najblize polje u zadatom smeru `(dx, dy)` za kretanje daljinskim upravljacem.
pub fn pomeri_fokus(polja: &[(usize, Polje)], sad: Option<usize>, dx: f32, dy: f32) -> Option<usize> {
    if polja.is_empty() {
        return None;
    }
    let Some(sad) = sad.filter(|s| polja.iter().any(|(i, _)| i == s)) else {
        return Some(polja[0].0);
    };
    let sred = |p: Polje| (p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
    let (cx, cy) = sred(polja.iter().find(|(i, _)| *i == sad)?.1);
    let mut naj: Option<(f32, usize)> = None;
    let mut obmotaj: Option<(f32, usize)> = None;
    for &(id, p) in polja {
        if id == sad {
            continue;
        }
        let (ox, oy) = sred(p);
        let prim = (ox - cx) * dx + (oy - cy) * dy;
        let perp = ((ox - cx) * dy - (oy - cy) * dx).abs();
        if prim > 2.0 {
            let cena = prim + perp * 2.5;
            if naj.is_none_or(|n| cena < n.0) {
                naj = Some((cena, id));
            }
        } else {
            // kad je na ivici, prelazak na suprotnu stranu iste trake
            let cena = prim + perp * 3.0;
            if obmotaj.is_none_or(|n| cena < n.0) {
                obmotaj = Some((cena, id));
            }
        }
    }
    naj.or(obmotaj).map(|x| x.1).or(Some(sad))
}

/// Gde na platnu stoji tabla zadatka i koliko je umanjena. `suf` "@4" trazi slike pripremljene cetiri puta manje.
#[derive(Clone, Copy)]
pub struct Mesto {
    pub x: f32,
    pub y: f32,
    pub k: f32,
    pub suf: &'static str,
}
impl Mesto {
    pub fn polje(&self, p: Polje) -> Polje {
        (self.x + self.k * p.0, self.y + self.k * p.1, self.k * p.2, self.k * p.3)
    }
    pub fn slika(&self, o: &mut Vec<Crtez>, ime: &str, p: Polje) {
        self.deo(o, ime, p, CELA);
    }
    pub fn deo(&self, o: &mut Vec<Crtez>, ime: &str, p: Polje, d: [f32; 4]) {
        let (x, y, w, h) = self.polje(p);
        o.push(Crtez::Slika(format!("{ime}{}", self.suf), x, y, w, h, d));
    }
    pub fn boja(&self, o: &mut Vec<Crtez>, b: Rgb, p: Polje) {
        let (x, y, w, h) = self.polje(p);
        o.push(Crtez::Boja(b, x, y, w, h));
    }
    /// Okvir debljine `d` sa unutrasnje strane polja.
    pub fn okvir(&self, o: &mut Vec<Crtez>, b: Rgb, (x, y, w, h): Polje, d: f32) {
        for p in [(x, y, w, d), (x, y + h - d, w, d), (x, y, d, h), (x + w - d, y, d, h)] {
            self.boja(o, b, p);
        }
    }
    /// Tekst visine `v` cije je srediste u sredini polja.
    pub fn tekst(&self, o: &mut Vec<Crtez>, t: &str, p: Polje, v: f32, b: Rgb) {
        let (x, y, w, h) = self.polje(p);
        sredina(o, t, (x, y, w, h), v * self.k, b);
    }
    pub fn dugme(&self, o: &mut Vec<Crtez>, p: Polje, t: &str, v: f32, boja: &str) {
        dugme_v(o, self.polje(p), t, v * self.k, boja);
    }
    /// Pasus poravnat ulevo; vraca visinu u merama table.
    pub fn pasus(&self, o: &mut Vec<Crtez>, t: &str, x: f32, y: f32, w: f32, v: f32, b: Rgb) -> f32 {
        pasus(o, t, self.x + self.k * x, self.y + self.k * y, w * self.k, v * self.k, b) / self.k
    }
}

/// Krupno ide rukopisom, a sitno pismom kojim su u originalu pisani BODOVI i VREME.
fn pismo(v: f32) -> (Pismo, usize) {
    if v >= 23.5 { (Pismo::Ruka, slova::RUKA) } else { (Pismo::Strip, slova::STRIP) }
}
pub fn sirina(t: &str, v: f32) -> f32 {
    slova::sirina(pismo(v).1, t, v)
}
/// Tekst od tacke (x, y) udesno; y je gornja ivica reda.
pub fn natpis(o: &mut Vec<Crtez>, t: &str, x: f32, y: f32, v: f32, b: Rgb) {
    o.push(Crtez::Tekst(t.into(), x, y, v, b, pismo(v).0, 0.0));
}
/// Tekst u sredini polja; ako ne staje, smanji se.
pub fn sredina(o: &mut Vec<Crtez>, t: &str, (x, y, w, h): Polje, v: f32, b: Rgb) {
    let p = pismo(v);
    let v = v.min(v * w / slova::sirina(p.1, t, v).max(0.01));
    // velika slova zauzimaju 0.74 visine i stoje na osnovnoj liniji
    o.push(Crtez::Tekst(t.into(), x, y + h / 2.0 - v * 0.65, v, b, p.0, w));
}
/// Naslov na zutom potezu cetkice, sa plavom senkom, kao u petom nivou.
pub fn naslov(o: &mut Vec<Crtez>, t: &str, (x, y, w, h): Polje, v: f32) {
    let v = v.min(v * (w - 36.0) / slova::sirina(slova::RUKA, t, v).max(0.01));
    let s = (slova::sirina(slova::RUKA, t, v) + v * 1.7).min(w);
    let vi = v * 1.5;
    o.push(Crtez::Slika("ST_NASLOV".into(), x + (w - s) / 2.0, y + (h - vi) / 2.0, s, vi, CELA));
    for (d, b) in [(v * 0.05, [150, 160, 240]), (0.0, [226, 14, 40])] {
        o.push(Crtez::Tekst(t.into(), x + d, y + h / 2.0 - v * 0.67 + d, v, b, Pismo::Ruka, w));
    }
}
pub fn pasus(o: &mut Vec<Crtez>, t: &str, x: f32, y: f32, w: f32, v: f32, b: Rgb) -> f32 {
    let r = slova::redovi(pismo(v).1, t, v, w);
    for (i, r) in r.iter().enumerate() {
        natpis(o, r, x, y + i as f32 * v * 1.08, v, b);
    }
    r.len() as f32 * v * 1.08
}
/// Pasus u najvecoj visini (do `v`) koja staje u polje.
pub fn pasus_u(o: &mut Vec<Crtez>, t: &str, (x, y, w, h): Polje, v: f32, b: Rgb) {
    let mut v = v;
    while v > 5.0 && slova::redovi(pismo(v).1, t, v, w).len() as f32 * v * 1.08 > h {
        v -= 0.25;
    }
    pasus(o, t, x, y, w, v, b);
}
pub fn dugme(o: &mut Vec<Crtez>, p: Polje, t: &str, boja: &str) {
    dugme_v(o, p, t, (p.3 * 0.66).min(23.0), boja);
}
/// Boje: ZEL PLA ZUT SIV CRV NAR. Krajevi slike su polukruzni i ne razvlace se.
pub fn dugme_v(o: &mut Vec<Crtez>, (x, y, w, h): Polje, t: &str, v: f32, boja: &str) {
    let c = (h / 2.0).min(w / 2.0);
    for (a, s, d) in [(x, c, [0.0, 0.0, 0.15, 1.0]), (x + c, w - 2.0 * c, [0.15, 0.0, 0.85, 1.0]), (x + w - c, c, [0.85, 0.0, 1.0, 1.0])] {
        if s > 0.0 {
            o.push(Crtez::Slika(format!("MINI_D_{boja}"), a, y, s, h, d));
        }
    }
    if !t.is_empty() {
        sredina(o, t, (x + c * 0.4, y, w - c * 0.8, h), v, TAMNO);
    }
}
/// Prozorcic preko table: beli list na narandzastoj podlozi, kao tabla petog nivoa.
pub fn prozorcic(o: &mut Vec<Crtez>, (x, y, w, h): Polje) {
    let ime = if h > w * 0.62 { "ST_LIST_V" } else { "ST_LIST_S" };
    o.push(Crtez::Slika(ime.into(), x - 15.0, y - 14.0, w + 30.0, h + 28.0, CELA));
}
/// Polje zaobljenih uglova: B belo, Z zuto, R istaknuto.
pub fn kucica(o: &mut Vec<Crtez>, (x, y, w, h): Polje, boja: &str) {
    let c = (h * 0.4).min(w / 2.0);
    for (a, s, d) in [(x, c, [0.0, 0.0, 0.08, 1.0]), (x + c, w - 2.0 * c, [0.08, 0.0, 0.92, 1.0]), (x + w - c, c, [0.92, 0.0, 1.0, 1.0])] {
        if s > 0.0 {
            o.push(Crtez::Slika(format!("ST_POLJE_{boja}"), a, y, s, h, d));
        }
    }
}
impl Mesto {
    /// Prenosi crteze zadate u merama table na njeno mesto.
    pub fn nacrtaj(&self, o: &mut Vec<Crtez>, v: &[Crtez]) {
        for c in v {
            match c {
                Crtez::Slika(i, x, y, w, h, d) => self.deo(o, i, (*x, *y, *w, *h), *d),
                Crtez::Boja(b, x, y, w, h) => self.boja(o, *b, (*x, *y, *w, *h)),
                Crtez::Tekst(t, x, y, v, b, p, w) => o.push(Crtez::Tekst(t.clone(), self.x + self.k * x, self.y + self.k * y, v * self.k, *b, *p, w * self.k)),
                _ => {}
            }
        }
    }
}
