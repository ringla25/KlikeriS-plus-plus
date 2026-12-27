//! KLV - sopstveni video kodek: 16x16 makroblokovi, kompenzacija pokreta, 8x8 DCT,
//! adaptivno aritmeticko kodiranje. Prvi kadar je I, ostali P.
//! Fajl: "KLV1" sirina:u16 visina:u16 fps:u16 kadrova:u32, pa za svaki kadar duzina:u32 + podaci.
use crate::opseg::*;

#[derive(Clone)]
pub struct Kadar {
    pub w: usize,
    pub h: usize,
    /// Y, U, V; hroma je upola manja
    pub p: [Vec<u8>; 3],
}
impl Kadar {
    pub fn new(w: usize, h: usize) -> Self {
        Kadar { w, h, p: [vec![0; w * h], vec![128; w * h / 4], vec![128; w * h / 4]] }
    }
}

#[rustfmt::skip]
const CIKCAK: [u8; 64] = [
    0,1,8,16,9,2,3,10,17,24,32,25,18,11,4,5,12,19,26,33,40,48,41,34,27,20,13,6,7,14,21,28,
    35,42,49,56,57,50,43,36,29,22,15,23,30,37,44,51,58,59,52,45,38,31,39,46,53,60,61,54,47,55,62,63,
];

fn baza() -> &'static [[f32; 8]; 8] {
    static B: std::sync::OnceLock<[[f32; 8]; 8]> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let mut b = [[0.0; 8]; 8];
        for (u, r) in b.iter_mut().enumerate() {
            let c = if u == 0 { (0.125f64).sqrt() } else { 0.5 };
            for (x, v) in r.iter_mut().enumerate() {
                *v = (c * ((2 * x + 1) as f64 * u as f64 * std::f64::consts::PI / 16.0).cos()) as f32;
            }
        }
        b
    })
}
fn dct(a: &[f32; 64], b: &[[f32; 8]; 8]) -> [f32; 64] {
    let (mut t, mut o) = ([0f32; 64], [0f32; 64]);
    for y in 0..8 {
        for u in 0..8 {
            t[y * 8 + u] = (0..8).map(|x| a[y * 8 + x] * b[u][x]).sum();
        }
    }
    for v in 0..8 {
        for u in 0..8 {
            o[v * 8 + u] = (0..8).map(|y| t[y * 8 + u] * b[v][y]).sum();
        }
    }
    o
}
fn idct(a: &[f32; 64], b: &[[f32; 8]; 8]) -> [f32; 64] {
    let (mut t, mut o) = ([0f32; 64], [0f32; 64]);
    let mut puni = [false; 8];
    for v in 0..8 {
        let red: &mut [f32; 8] = (&mut t[v * 8..v * 8 + 8]).try_into().unwrap();
        for u in 0..8 {
            let c = a[v * 8 + u];
            if c != 0.0 {
                puni[v] = true;
                red.iter_mut().zip(&b[u]).for_each(|(t, b)| *t += c * b);
            }
        }
    }
    // vecina blokova ima koeficijente samo u prvih nekoliko redova
    for (v, _) in puni.iter().enumerate().filter(|p| *p.1) {
        let red: [f32; 8] = t[v * 8..v * 8 + 8].try_into().unwrap();
        for (o, c) in o.chunks_exact_mut(8).zip(&b[v]) {
            o.iter_mut().zip(&red).for_each(|(o, t)| *o += t * c);
        }
    }
    o
}

#[derive(Clone)]
struct Modeli {
    skip: [Bit; 3],
    intra: Bit,
    mv: [Broj; 2],
    ima: [Bit; 2],
    kraj: [[Bit; 64]; 2],
    nula: [[Bit; 64]; 2],
    niv: [[Broj; 3]; 2],
}
impl Modeli {
    fn new() -> Self {
        Modeli {
            skip: Default::default(),
            intra: Default::default(),
            mv: Default::default(),
            ima: Default::default(),
            kraj: [[Bit::default(); 64]; 2],
            nula: [[Bit::default(); 64]; 2],
            niv: Default::default(),
        }
    }
}
fn korak(i: usize, q: f32, hroma: bool) -> f32 {
    let f = (i / 8 + i % 8) as f32;
    q * (1.0 + f * 0.22) * if hroma { 1.15 } else { 1.0 }
}

/// Kodira ili dekodira jedan kvantizovan blok.
fn blok<T: Tok>(t: &mut T, m: &mut Modeli, c: usize, k: &mut [i32; 64]) -> bool {
    let zadnji = k.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| i).max();
    if !t.b(&mut m.ima[c], zadnji.is_some()) {
        return false;
    }
    let zadnji = zadnji.unwrap_or(0);
    let mut i = 0;
    let mut pre = 0usize;
    while i < 64 {
        if i < 63 && t.b(&mut m.nula[c][i], k[i] == 0) {
            i += 1;
            pre = 0;
            continue;
        }
        let v = k[i];
        let a = m.niv[c][pre.min(2)].kod(t, v.unsigned_abs().wrapping_sub(1) & 0xFFFFF) as i32 + 1;
        k[i] = if t.s(v < 0) { -a } else { a };
        pre = if a > 1 { 2 } else { 1 };
        if i == 63 || t.b(&mut m.kraj[c][i], i >= zadnji) {
            break;
        }
        i += 1;
    }
    true
}

pub struct Stanje {
    pub kadar: Kadar,
    pred: Kadar,
    m: Modeli,
    q: f32,
    prvi: bool,
}

fn uzmi(p: &[u8], w: usize, h: usize, x: i32, y: i32, n: usize, o: &mut [f32]) {
    if x >= 0 && y >= 0 && x as usize + n <= w && y as usize + n <= h {
        for (o, p) in o.chunks_exact_mut(n).zip(p[y as usize * w + x as usize..].chunks(w)) {
            o.iter_mut().zip(p).for_each(|(o, p)| *o = *p as f32);
        }
        return;
    }
    for j in 0..n {
        let yy = (y + j as i32).clamp(0, h as i32 - 1) as usize;
        for i in 0..n {
            let xx = (x + i as i32).clamp(0, w as i32 - 1) as usize;
            o[j * n + i] = p[yy * w + xx] as f32;
        }
    }
}
fn sad(a: &Kadar, b: &Kadar, x: usize, y: usize, dx: i32, dy: i32, naj: u32) -> u32 {
    let (w, h) = (a.w, a.h);
    let mut s = 0;
    for j in 0..16 {
        let yy = (y as i32 + j as i32 + dy).clamp(0, h as i32 - 1) as usize;
        for i in 0..16 {
            let xx = (x as i32 + i as i32 + dx).clamp(0, w as i32 - 1) as usize;
            s += a.p[0][(y + j) * w + x + i].abs_diff(b.p[0][yy * w + xx]) as u32;
        }
        if s >= naj {
            return s;
        }
    }
    s
}

impl Stanje {
    pub fn new(w: usize, h: usize, q: f32) -> Self {
        assert!(w % 16 == 0 && h % 16 == 0, "dimenzije moraju biti deljive sa 16");
        Stanje { kadar: Kadar::new(w, h), pred: Kadar::new(w, h), m: Modeli::new(), q, prvi: true }
    }
    /// `cilj` postoji samo pri kodiranju. Isti put koda rekonstruise sliku u oba smera.
    fn obradi<T: Tok>(&mut self, t: &mut T, cilj: Option<&Kadar>) {
        std::mem::swap(&mut self.kadar, &mut self.pred);
        let (w, h) = (self.kadar.w, self.kadar.h);
        let b = baza();
        let mbw = w / 16;
        let mut mvs = vec![(0i32, 0i32); mbw];
        let mut gore_skip = vec![false; mbw];
        for my in 0..h / 16 {
            let mut levo_skip = false;
            for mx in 0..mbw {
                let (x, y) = (mx * 16, my * 16);
                let pmv = if mx > 0 { mvs[mx - 1] } else { mvs[mx] };
                let (mut intra, mut mv, mut skip) = (self.prvi, (0, 0), false);
                let mut koef = [[0i32; 64]; 6];
                if let Some(c) = cilj {
                    if !self.prvi {
                        let nula = sad(c, &self.pred, x, y, 0, 0, u32::MAX);
                        let mut naj = nula;
                        for s in [pmv, mvs[mx]] {
                            let v = sad(c, &self.pred, x, y, s.0, s.1, naj);
                            if v + 24 < naj {
                                naj = v;
                                mv = s;
                            }
                        }
                        if naj > 300 {
                            let mut k = 8;
                            while k > 0 {
                                let o = mv;
                                for (dx, dy) in [(k, 0), (-k, 0), (0, k), (0, -k), (k, k), (-k, -k), (k, -k), (-k, k)] {
                                    let s = ((o.0 + dx).clamp(-40, 40), (o.1 + dy).clamp(-40, 40));
                                    let v = sad(c, &self.pred, x, y, s.0, s.1, naj);
                                    if v + 12 < naj {
                                        naj = v;
                                        mv = s;
                                    }
                                }
                                if mv == o {
                                    k /= 2;
                                }
                            }
                        }
                        let pr: u32 = (0..256).map(|i| c.p[0][(y + i / 16) * w + x + i % 16] as u32).sum::<u32>() / 256;
                        let var: u32 = (0..256).map(|i| (c.p[0][(y + i / 16) * w + x + i % 16] as u32).abs_diff(pr)).sum();
                        intra = var + 600 < naj;
                        if intra {
                            mv = (0, 0);
                        }
                    }
                }
                // predikcija
                let mut pr = [[0f32; 64]; 6];
                let mut predvidi = |s: &Self, intra: bool, mv: (i32, i32)| {
                    if intra {
                        for (n, (pl, px, py, sz)) in [(0, x, y, 16), (1, x / 2, y / 2, 8), (2, x / 2, y / 2, 8)].into_iter().enumerate() {
                            let pw = if pl == 0 { w } else { w / 2 };
                            let (mut z, mut br) = (0u32, 0);
                            for i in 0..sz {
                                if px > 0 {
                                    z += s.kadar.p[pl][(py + i) * pw + px - 1] as u32;
                                    br += 1;
                                }
                                if py > 0 {
                                    z += s.kadar.p[pl][(py - 1) * pw + px + i] as u32;
                                    br += 1;
                                }
                            }
                            let v = if br > 0 { (z / br) as f32 } else { 128.0 };
                            if n == 0 {
                                pr[..4].iter_mut().for_each(|q| *q = [v; 64]);
                            } else {
                                pr[3 + n] = [v; 64];
                            }
                        }
                    } else {
                        for (n, q) in pr.iter_mut().enumerate() {
                            if n < 4 {
                                let (bx, by) = ((x + n % 2 * 8) as i32, (y + n / 2 * 8) as i32);
                                uzmi(&s.pred.p[0], w, h, bx + mv.0, by + mv.1, 8, q);
                            } else {
                                uzmi(&s.pred.p[n - 3], w / 2, h / 2, x as i32 / 2 + (mv.0 >> 1), y as i32 / 2 + (mv.1 >> 1), 8, q);
                            }
                        }
                    }
                    pr
                };
                let mesto = |n: usize| -> (usize, usize, usize, usize) {
                    if n < 4 { (0, w, x + n % 2 * 8, y + n / 2 * 8) } else { (n - 3, w / 2, x / 2, y / 2) }
                };
                if let Some(c) = cilj {
                    let pr = predvidi(self, intra, mv);
                    for n in 0..6 {
                        let (pl, pw, bx, by) = mesto(n);
                        let mut r = [0f32; 64];
                        for i in 0..64 {
                            r[i] = c.p[pl][(by + i / 8) * pw + bx + i % 8] as f32 - pr[n][i];
                        }
                        let f = dct(&r, b);
                        for i in 0..64 {
                            let z = CIKCAK[i] as usize;
                            let v = f[z] / korak(z, self.q, n > 3);
                            let zona = if intra { 0.40 } else { 0.30 };
                            koef[n][i] = (v.abs() + zona) as i32 * v.signum() as i32;
                        }
                        // usamljeni sicusni koeficijenti su sum od upscale-a, ne slika
                        if !intra {
                            let nz = koef[n].iter().filter(|v| **v != 0).count();
                            if nz <= 2 && koef[n].iter().all(|v| v.abs() <= 1) {
                                koef[n] = [0; 64];
                            }
                        }
                    }
                    skip = !self.prvi && !intra && mv == (0, 0) && koef.iter().flatten().all(|v| *v == 0);
                }
                if !self.prvi {
                    let ctx = levo_skip as usize + gore_skip[mx] as usize;
                    skip = t.b(&mut self.m.skip[ctx], skip);
                }
                levo_skip = skip;
                gore_skip[mx] = skip;
                if skip {
                    mvs[mx] = (0, 0);
                    for (pl, d) in [(0, 1), (1, 2), (2, 2)] {
                        let (pw, sz) = (w / d, 16 / d);
                        for j in 0..sz {
                            let o = (y / d + j) * pw + x / d;
                            self.kadar.p[pl][o..o + sz].copy_from_slice(&self.pred.p[pl][o..o + sz]);
                        }
                    }
                    continue;
                }
                if !self.prvi {
                    intra = t.b(&mut self.m.intra, intra);
                }
                if !intra {
                    mv.0 = pmv.0 + self.m.mv[0].oznacen(t, mv.0 - pmv.0);
                    mv.1 = pmv.1 + self.m.mv[1].oznacen(t, mv.1 - pmv.1);
                }
                mvs[mx] = mv;
                let pr = predvidi(self, intra, mv);
                for n in 0..6 {
                    let ima = blok(t, &mut self.m, (n > 3) as usize, &mut koef[n]);
                    let (pl, pw, bx, by) = mesto(n);
                    let red = self.kadar.p[pl][by * pw + bx..].chunks_mut(pw).zip(pr[n].chunks_exact(8));
                    if !ima {
                        red.for_each(|(o, p)| o[..8].iter_mut().zip(p).for_each(|(o, p)| *o = (p + 0.5) as u8));
                        continue;
                    }
                    let mut f = [0f32; 64];
                    for i in 0..64 {
                        if koef[n][i] != 0 {
                            let z = CIKCAK[i] as usize;
                            f[z] = koef[n][i] as f32 * korak(z, self.q, n > 3);
                        }
                    }
                    let r = idct(&f, b);
                    red.zip(r.chunks_exact(8)).for_each(|((o, p), r)| o[..8].iter_mut().zip(p.iter().zip(r)).for_each(|(o, (p, r))| *o = (p + r + 0.5) as u8));
                }
            }
        }
        self.prvi = false;
    }
    pub fn kodiraj(&mut self, c: &Kadar) -> Vec<u8> {
        let mut k = Koder::new();
        self.obradi(&mut k, Some(c));
        k.kraj()
    }
    pub fn dekodiraj(&mut self, d: &[u8]) {
        self.obradi(&mut Dekoder::new(d), None);
    }
}

pub struct Video {
    pub w: usize,
    pub h: usize,
    pub fps: u32,
    pub kadrova: usize,
    d: Vec<u8>,
    p: usize,
    st: Stanje,
}
impl Video {
    pub fn otvori(d: Vec<u8>) -> Option<Video> {
        if d.len() < 18 || &d[..4] != b"KLV1" {
            return None;
        }
        let u = |i: usize| u16::from_le_bytes([d[i], d[i + 1]]);
        let (w, h, fps, q) = (u(4) as usize, u(6) as usize, u(8) as u32, u(10) as f32 / 256.0);
        if w == 0 || h == 0 || w % 16 != 0 || h % 16 != 0 || fps == 0 {
            return None;
        }
        let kadrova = u32::from_le_bytes(d[12..16].try_into().ok()?) as usize;
        Some(Video { w, h, fps, kadrova, d, p: 16, st: Stanje::new(w, h, q) })
    }
    pub fn sledeci(&mut self) -> Option<&Kadar> {
        let n = u32::from_le_bytes(self.d.get(self.p..self.p + 4)?.try_into().ok()?) as usize;
        let k = self.d.get(self.p + 4..self.p + 4 + n)?;
        self.st.dekodiraj(k);
        self.p += 4 + n;
        Some(&self.st.kadar)
    }
}
pub fn zaglavlje(w: usize, h: usize, fps: u32, q: f32, kadrova: usize) -> Vec<u8> {
    let mut o = b"KLV1".to_vec();
    for v in [w as u16, h as u16, fps as u16, (q * 256.0) as u16] {
        o.extend(v.to_le_bytes());
    }
    o.extend((kadrova as u32).to_le_bytes());
    o
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn slika(n: usize) -> Kadar {
        let mut k = Kadar::new(64, 48);
        for y in 0..48 {
            for x in 0..64 {
                let krug = ((x as i32 - 20 - n as i32 * 2).pow(2) + (y as i32 - 24).pow(2)) < 100;
                k.p[0][y * 64 + x] = if krug { 220 } else { (40 + x + y) as u8 };
            }
        }
        k
    }
    #[test]
    fn koder_i_dekoder_se_slazu() {
        let mut e = Stanje::new(64, 48, 6.0);
        let mut d = Stanje::new(64, 48, 6.0);
        for n in 0..12 {
            let k = slika(n);
            d.dekodiraj(&e.kodiraj(&k));
            assert!(d.kadar.p == e.kadar.p, "kadar {n} se razisao");
            let g: u64 = (0..64 * 48).map(|i| (d.kadar.p[0][i].abs_diff(k.p[0][i]) as u64).pow(2)).sum();
            assert!(g / (64 * 48) < 40, "kadar {n}: prevelika greska");
        }
    }
    #[test]
    fn ostecen_fajl_ne_rusi_igru() {
        let mut e = Stanje::new(64, 48, 6.0);
        let mut b = e.kodiraj(&slika(0));
        for i in (0..b.len()).step_by(3) {
            b[i] ^= 0x5A;
        }
        let mut d = Stanje::new(64, 48, 6.0);
        d.dekodiraj(&b);
        d.dekodiraj(&[]);
        d.dekodiraj(&b);
    }
}
