//! Snimci voditelja onakvi kakvi su na originalnom disku: AVI sa Microsoft MPEG-4 v2 slikom i PCM zvukom.
//! Dekoder je pisan za ovu igru. Tabele kodova (opis formata) preuzete su iz FFmpeg-a: https://github.com/FFmpeg/FFmpeg (LGPL 2.1+).
use crate::video_kodek::Kadar;

/// Koeficijenti, svetlina pune slike: (kod, duzina); poslednji kod je izlaz iz tabele
#[rustfmt::skip]
const SVETLO: &[(u16, u8)] = &[(2, 2), (6, 3), (15, 4), (13, 5), (12, 5), (21, 6), (19, 6), (18, 6), (23, 7), (31, 8), (30, 8), (29, 8), (37, 9), (36, 9), (35, 9), (33, 9), (33, 10), (32, 10), (15, 10), (14, 10), (7, 11), (6, 11), (32, 11), (33, 11), (80, 12), (81, 12), (82, 12), (14, 4), (20, 6), (22, 7), (28, 8), (32, 9), (31, 9), (13, 10), (34, 11), (83, 12), (85, 12), (11, 5), (21, 7), (30, 9), (12, 10), (86, 12), (17, 6), (27, 8), (29, 9), (11, 10), (16, 6), (34, 9), (10, 10), (13, 6), (28, 9), (8, 10), (18, 7), (27, 9), (84, 12), (20, 7), (26, 9), (87, 12), (25, 8), (9, 10), (24, 8), (35, 11), (23, 8), (25, 9), (24, 9), (7, 10), (88, 12), (7, 4), (12, 6), (22, 8), (23, 9), (6, 10), (5, 11), (4, 11), (89, 12), (15, 6), (22, 9), (5, 10), (14, 6), (4, 10), (17, 7), (36, 11), (16, 7), (37, 11), (19, 7), (90, 12), (21, 8), (91, 12), (20, 8), (19, 8), (26, 8), (21, 9), (20, 9), (19, 9), (18, 9), (17, 9), (38, 11), (39, 11), (92, 12), (93, 12), (94, 12), (95, 12), (3, 7)];
/// (nula pre njega, vrednost)
#[rustfmt::skip]
const SVETLO_NIZ: &[(u8, u8)] = &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7), (0, 8), (0, 9), (0, 10), (0, 11), (0, 12), (0, 13), (0, 14), (0, 15), (0, 16), (0, 17), (0, 18), (0, 19), (0, 20), (0, 21), (0, 22), (0, 23), (0, 24), (0, 25), (0, 26), (0, 27), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (1, 7), (1, 8), (1, 9), (1, 10), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5), (3, 1), (3, 2), (3, 3), (3, 4), (4, 1), (4, 2), (4, 3), (5, 1), (5, 2), (5, 3), (6, 1), (6, 2), (6, 3), (7, 1), (7, 2), (7, 3), (8, 1), (8, 2), (9, 1), (9, 2), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7), (0, 8), (1, 1), (1, 2), (1, 3), (2, 1), (2, 2), (3, 1), (3, 2), (4, 1), (4, 2), (5, 1), (5, 2), (6, 1), (6, 2), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1), (17, 1), (18, 1), (19, 1), (20, 1)];
/// Koeficijenti, boja i razlike: (kod, duzina); poslednji kod je izlaz iz tabele
#[rustfmt::skip]
const OSTALO: &[(u16, u8)] = &[(2, 2), (15, 4), (21, 6), (23, 7), (31, 8), (37, 9), (36, 9), (33, 10), (32, 10), (7, 11), (6, 11), (32, 11), (6, 3), (20, 6), (30, 8), (15, 10), (33, 11), (80, 12), (14, 4), (29, 8), (14, 10), (81, 12), (13, 5), (35, 9), (13, 10), (12, 5), (34, 9), (82, 12), (11, 5), (12, 10), (83, 12), (19, 6), (11, 10), (84, 12), (18, 6), (10, 10), (17, 6), (9, 10), (16, 6), (8, 10), (22, 7), (85, 12), (21, 7), (20, 7), (28, 8), (27, 8), (33, 9), (32, 9), (31, 9), (30, 9), (29, 9), (28, 9), (27, 9), (26, 9), (34, 11), (35, 11), (86, 12), (87, 12), (7, 4), (25, 9), (5, 11), (15, 6), (4, 11), (14, 6), (13, 6), (12, 6), (19, 7), (18, 7), (17, 7), (16, 7), (26, 8), (25, 8), (24, 8), (23, 8), (22, 8), (21, 8), (20, 8), (19, 8), (24, 9), (23, 9), (22, 9), (21, 9), (20, 9), (19, 9), (18, 9), (17, 9), (7, 10), (6, 10), (5, 10), (4, 10), (36, 11), (37, 11), (38, 11), (39, 11), (88, 12), (89, 12), (90, 12), (91, 12), (92, 12), (93, 12), (94, 12), (95, 12), (3, 7)];
/// (nula pre njega, vrednost)
#[rustfmt::skip]
const OSTALO_NIZ: &[(u8, u8)] = &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7), (0, 8), (0, 9), (0, 10), (0, 11), (0, 12), (1, 1), (1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (2, 1), (2, 2), (2, 3), (2, 4), (3, 1), (3, 2), (3, 3), (4, 1), (4, 2), (4, 3), (5, 1), (5, 2), (5, 3), (6, 1), (6, 2), (6, 3), (7, 1), (7, 2), (8, 1), (8, 2), (9, 1), (9, 2), (10, 1), (10, 2), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1), (17, 1), (18, 1), (19, 1), (20, 1), (21, 1), (22, 1), (23, 1), (24, 1), (25, 1), (26, 1), (0, 1), (0, 2), (0, 3), (1, 1), (1, 2), (2, 1), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1), (13, 1), (14, 1), (15, 1), (16, 1), (17, 1), (18, 1), (19, 1), (20, 1), (21, 1), (22, 1), (23, 1), (24, 1), (25, 1), (26, 1), (27, 1), (28, 1), (29, 1), (30, 1), (31, 1), (32, 1), (33, 1), (34, 1), (35, 1), (36, 1), (37, 1), (38, 1), (39, 1), (40, 1)];
/// vrsta kvadrata u razlici: donja dva bita su boja, treci je cela slika
#[rustfmt::skip]
const VRSTA: &[(u16, u8)] = &[(1, 1), (0, 2), (3, 3), (9, 5), (5, 4), (33, 7), (32, 7), (17, 6)];
/// koji kvadrati boje imaju koeficijente
#[rustfmt::skip]
const BOJA: &[(u16, u8)] = &[(1, 1), (0, 3), (1, 3), (1, 2)];
/// koji kvadrati svetline imaju koeficijente
#[rustfmt::skip]
const SVETLINA: &[(u16, u8)] = &[(3, 4), (5, 5), (4, 5), (9, 4), (3, 5), (7, 4), (2, 6), (11, 4), (2, 5), (3, 6), (5, 4), (10, 4), (4, 4), (8, 4), (6, 4), (3, 2)];
/// pomak u pola tacke
#[rustfmt::skip]
const POMAK: &[(u16, u8)] = &[(1, 1), (1, 2), (1, 3), (1, 4), (3, 6), (5, 7), (4, 7), (3, 7), (11, 9), (10, 9), (9, 9), (17, 10), (16, 10), (15, 10), (14, 10), (13, 10), (12, 10), (11, 10), (10, 10), (9, 10), (8, 10), (7, 10), (6, 10), (5, 10), (4, 10), (7, 11), (6, 11), (5, 11), (4, 11), (3, 11), (2, 11), (3, 12), (2, 12)];

const CIKCAK: [u8; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45,
    38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
const VODORAVNO: [u8; 64] = [
    0, 1, 2, 3, 8, 9, 16, 17, 10, 11, 4, 5, 6, 7, 15, 14, 13, 12, 19, 18, 24, 25, 32, 33, 26, 27, 20, 21, 22, 23, 28, 29, 30, 31, 34, 35, 40, 41, 48, 49, 42, 43, 36, 37, 38, 39, 44, 45, 46, 47, 50, 51, 56,
    57, 58, 59, 52, 53, 54, 55, 60, 61, 62, 63,
];
const USPRAVNO: [u8; 64] = [
    0, 8, 16, 24, 1, 9, 2, 10, 17, 25, 32, 40, 48, 56, 57, 49, 41, 33, 26, 18, 3, 11, 4, 12, 19, 27, 34, 42, 50, 58, 35, 43, 51, 59, 20, 28, 5, 13, 6, 14, 21, 29, 36, 44, 52, 60, 37, 45, 53, 61, 22, 30, 7,
    15, 23, 31, 38, 46, 54, 62, 39, 47, 55, 63,
];

struct Bitovi<'a> {
    d: &'a [u8],
    p: usize,
}
impl Bitovi<'_> {
    /// narednih n (do 24) bitova bez pomeranja; iza kraja su nule
    fn vidi(&self, n: u32) -> u32 {
        let b = |i: usize| self.d.get(self.p / 8 + i).copied().unwrap_or(0) as u32;
        let v = b(0) << 24 | b(1) << 16 | b(2) << 8 | b(3);
        (v << (self.p % 8)) >> (32 - n)
    }
    fn uzmi(&mut self, n: u32) -> Option<u32> {
        let v = self.vidi(n);
        self.p += n as usize;
        (self.p <= self.d.len() * 8).then_some(v)
    }
    fn kod(&mut self, t: &Kodovi) -> Option<usize> {
        let (v, n) = t.t[self.vidi(t.n) as usize];
        self.uzmi((n > 0).then_some(n as u32)?)?;
        Some(v as usize)
    }
}
/// Kodovi promenljive duzine kao tabela direktnog pristupa.
struct Kodovi {
    n: u32,
    t: Vec<(u16, u8)>,
}
impl Kodovi {
    fn novi(k: impl Iterator<Item = (u32, u32)> + Clone) -> Self {
        let n = k.clone().map(|x| x.1).max().unwrap_or(1);
        let mut t = vec![(0, 0); 1 << n];
        for (i, (kod, d)) in k.enumerate() {
            let a = (kod << (n - d)) as usize;
            t[a..a + (1 << (n - d))].fill((i as u16, d as u8));
        }
        Kodovi { n, t }
    }
    fn iz(k: &[(u16, u8)]) -> Self {
        Self::novi(k.iter().map(|x| (x.0 as u32, x.1 as u32)))
    }
}
struct Nizovi {
    kod: Kodovi,
    niz: &'static [(u8, u8)],
    /// od ovog mesta kodovi znace i kraj kvadrata
    kraj: usize,
    najvrednost: [[u8; 64]; 2],
    najniz: [[u8; 64]; 2],
}
impl Nizovi {
    fn novi(k: &[(u16, u8)], niz: &'static [(u8, u8)], kraj: usize) -> Self {
        let mut s = Nizovi { kod: Kodovi::iz(k), niz, kraj, najvrednost: [[0; 64]; 2], najniz: [[0; 64]; 2] };
        for (i, (n, v)) in niz.iter().enumerate() {
            let k = (i >= kraj) as usize;
            let (a, b) = (&mut s.najvrednost[k][*n as usize], &mut s.najniz[k][*v as usize]);
            (*a, *b) = ((*a).max(*v), (*b).max(*n));
        }
        s
    }
    /// (kraj, nula pre, vrednost)
    fn sledeci(&self, b: &mut Bitovi) -> Option<(bool, usize, i32)> {
        let znak = |b: &mut Bitovi, v: i32| Some(if b.uzmi(1)? == 1 { -v } else { v });
        let par = |b: &mut Bitovi| {
            let i = b.kod(&self.kod)?;
            self.niz.get(i).map(|x| (i >= self.kraj, x.0 as usize, x.1 as i32))
        };
        let i = b.kod(&self.kod)?;
        if let Some(x) = self.niz.get(i) {
            return Some((i >= self.kraj, x.0 as usize, znak(b, x.1 as i32)?));
        }
        if b.uzmi(1)? == 1 {
            let (k, n, v) = par(b)?;
            return Some((k, n, znak(b, v + self.najvrednost[k as usize][n] as i32)?));
        }
        if b.uzmi(1)? == 1 {
            let (k, n, v) = par(b)?;
            return Some((k, n + self.najniz[k as usize][v as usize] as usize, znak(b, v)?));
        }
        let (k, n) = (b.uzmi(1)? == 1, b.uzmi(6)? as usize);
        Some((k, n, b.uzmi(8)? as u8 as i8 as i32))
    }
}

/// Obrnuta kosinusna transformacija u celim brojevima; upisuje ili dodaje u sliku.
fn kosinus(b: &mut [i32; 64], o: &mut [u8], sirina: usize, dodaj: bool) {
    const W: [i32; 8] = [0, 22725, 21407, 19266, 16383, 12873, 8867, 4520];
    let prolaz = |x: [i32; 8], pola: i32, pomak: u32| {
        let c = W[4].wrapping_mul(x[0]) + pola;
        let (p, q) = (W[2] * x[2] + W[6] * x[6], W[6] * x[2] - W[2] * x[6]);
        let e = W[4] * x[4];
        let a = [c + p + e, c + q - e, c - q - e, c - p + e];
        let n = [
            W[1] * x[1] + W[3] * x[3] + W[5] * x[5] + W[7] * x[7],
            W[3] * x[1] - W[7] * x[3] - W[1] * x[5] - W[5] * x[7],
            W[5] * x[1] - W[1] * x[3] + W[7] * x[5] + W[3] * x[7],
            W[7] * x[1] - W[5] * x[3] + W[3] * x[5] - W[1] * x[7],
        ];
        let mut r = [0; 8];
        for i in 0..4 {
            (r[i], r[7 - i]) = ((a[i] + n[i]) >> pomak, (a[i] - n[i]) >> pomak);
        }
        r
    };
    for r in b.chunks_exact_mut(8) {
        let x: [i32; 8] = (&*r).try_into().unwrap();
        r.copy_from_slice(&if x[1..].iter().all(|v| *v == 0) { [x[0] << 3; 8] } else { prolaz(x, 1 << 10, 11) });
    }
    for i in 0..8 {
        let k = prolaz([0, 1, 2, 3, 4, 5, 6, 7].map(|j| b[j * 8 + i]), (1 << 19) / W[4] * W[4], 20);
        for (j, v) in k.into_iter().enumerate() {
            let t = &mut o[j * sirina + i];
            *t = (v + if dodaj { *t as i32 } else { 0 }).clamp(0, 255) as u8;
        }
    }
}

/// Predvidjanje za jednu ravan slike: osnova i prvi red i kolona svakog kvadrata 8x8.
struct Sused {
    w: usize,
    v: Vec<([i32; 8], [i32; 8])>,
}
const PRAZAN: ([i32; 8], [i32; 8]) = ([1024, 0, 0, 0, 0, 0, 0, 0], [0; 8]);
impl Sused {
    fn novi(w: usize, h: usize) -> Self {
        Sused { w: w + 1, v: vec![PRAZAN; (w + 1) * (h + 1)] }
    }
}

struct Slika {
    /// mere u kvadratima 16x16
    mw: usize,
    mh: usize,
    kadar: Kadar,
    pre: Kadar,
    susedi: [Sused; 3],
    pomaci: Vec<[i32; 2]>,
    svetlo: Nizovi,
    ostalo: Nizovi,
    osnova: [Kodovi; 2],
    vrsta: Kodovi,
    boja: Kodovi,
    svetlina: Kodovi,
    pomak: Kodovi,
}
/// Razlika osnove: broj bitova kao u MPEG-4, ali su kodovi okrenuti naopako.
fn osnova(duzine: [(u32, u32); 9]) -> Kodovi {
    let k: Vec<(u32, u32)> = (-256i32..256)
        .map(|v| {
            let n = 32 - v.unsigned_abs().leading_zeros();
            let (kod, d) = duzine[n.min(8) as usize];
            let (kod, d) = if n > 8 { (1, d + 1) } else { (kod, d) };
            let kod = kod ^ ((1 << d) - 1);
            let l = if v < 0 { v.unsigned_abs() ^ ((1 << n) - 1) } else { v as u32 };
            let (kod, d) = (kod << n | l, d + n);
            if n > 8 { (kod << 1 | 1, d + 1) } else { (kod, d) }
        })
        .collect();
    Kodovi::novi(k.iter().copied())
}
impl Slika {
    fn nova(w: usize, h: usize) -> Self {
        let (mw, mh) = (w.div_ceil(16), h.div_ceil(16));
        Slika {
            mw,
            mh,
            kadar: Kadar::new(mw * 16, mh * 16),
            pre: Kadar::new(mw * 16, mh * 16),
            susedi: [Sused::novi(mw * 2, mh * 2), Sused::novi(mw, mh), Sused::novi(mw, mh)],
            pomaci: vec![[0; 2]; mw * mh],
            svetlo: Nizovi::novi(SVETLO, SVETLO_NIZ, 67),
            ostalo: Nizovi::novi(OSTALO, OSTALO_NIZ, 58),
            osnova: [
                osnova([(3, 3), (3, 2), (2, 2), (2, 3), (1, 3), (1, 4), (1, 5), (1, 6), (1, 7)]),
                osnova([(3, 2), (2, 2), (1, 2), (1, 3), (1, 4), (1, 5), (1, 6), (1, 7), (1, 8)]),
            ],
            vrsta: Kodovi::iz(VRSTA),
            boja: Kodovi::iz(BOJA),
            svetlina: Kodovi::iz(SVETLINA),
            pomak: Kodovi::iz(POMAK),
        }
    }
    fn dekodiraj(&mut self, d: &[u8]) -> Option<()> {
        let mut b = Bitovi { d, p: 0 };
        let razlika = match b.uzmi(2)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let q = b.uzmi(5).filter(|q| *q > 0)? as i32;
        let (mut deo, mut preskace) = (self.mh, false);
        if razlika {
            preskace = b.uzmi(1)? == 1;
            std::mem::swap(&mut self.kadar, &mut self.pre);
        } else {
            deo = self.mh / (b.uzmi(5)?.checked_sub(0x16).filter(|n| *n > 0)? as usize);
        }
        self.susedi.iter_mut().for_each(|s| s.v.fill(PRAZAN));
        for my in 0..self.mh {
            for mx in 0..self.mw {
                self.kvadrat(&mut b, mx, my, q, razlika, preskace, my % deo.max(1) == 0)?;
            }
        }
        Some(())
    }
    #[allow(clippy::too_many_arguments)]
    fn kvadrat(&mut self, b: &mut Bitovi, mx: usize, my: usize, q: i32, razlika: bool, preskace: bool, prvi_red: bool) -> Option<()> {
        self.pomaci[my * self.mw + mx] = [0; 2];
        if preskace && b.uzmi(1)? == 1 {
            self.prenesi(mx, my, [0; 2]);
            return Some(());
        }
        let v = if razlika { b.kod(&self.vrsta)? } else { 4 | b.kod(&self.boja)? };
        let (ceo, mut ima) = (v & 4 != 0, v & 3);
        let po_susedu = ceo && b.uzmi(1)? == 1;
        ima |= b.kod(&self.svetlina)? << 2;
        if !ceo {
            if ima & 3 != 3 {
                ima ^= 0x3c;
            }
            let p = self.predvidi(mx, my, prvi_red);
            let m = [self.citaj_pomak(b, p[0])?, self.citaj_pomak(b, p[1])?];
            self.pomaci[my * self.mw + mx] = m;
            self.prenesi(mx, my, m);
        }
        for n in 0..6 {
            let (r, x, y) = if n < 4 { (0, mx * 2 + n % 2, my * 2 + n / 2) } else { (n - 3, mx, my) };
            let sirina = if r == 0 { self.mw * 16 } else { self.mw * 8 };
            let ima = ima >> (5 - n) & 1 == 1;
            let mut k = [0i32; 64];
            let mesto = (y * sirina + x) * 8;
            if ceo {
                self.puni(b, &mut k, r, x, y, q, ima, po_susedu, prvi_red && n < 2 || prvi_red && n > 3)?;
                kosinus(&mut k, &mut self.kadar.p[r][mesto..], sirina, false);
            } else if ima {
                let mut i = 0;
                loop {
                    let (kraj, nula, v) = self.ostalo.sledeci(b)?;
                    i += nula;
                    k[CIKCAK[i.min(63)] as usize] = v * 2 * q + v.signum() * ((q - 1) | 1);
                    i += 1;
                    if kraj || i > 63 {
                        break;
                    }
                }
                kosinus(&mut k, &mut self.kadar.p[r][mesto..], sirina, true);
            }
        }
        Some(())
    }
    /// Kvadrat koji ne zavisi od prethodne slike.
    #[allow(clippy::too_many_arguments)]
    fn puni(&mut self, b: &mut Bitovi, k: &mut [i32; 64], r: usize, x: usize, y: usize, q: i32, ima: bool, po_susedu: bool, vrh: bool) -> Option<()> {
        let s = &mut self.susedi[r];
        let ja = (y + 1) * s.w + x + 1;
        let o = |i: usize| (s.v[i].0[0] + 4) / 8;
        let (a, bb, c) = if vrh { (o(ja - 1), 128, 128) } else { (o(ja - 1), o(ja - 1 - s.w), o(ja - s.w)) };
        let gore = (a - bb).abs() <= (bb - c).abs();
        k[0] = b.kod(&self.osnova[(r > 0) as usize])? as i32 - 256 + if gore { c } else { a };
        if ima {
            let red = if !po_susedu { &CIKCAK } else if gore { &VODORAVNO } else { &USPRAVNO };
            let t = if r == 0 { &self.svetlo } else { &self.ostalo };
            let mut i = 1;
            loop {
                let (kraj, nula, v) = t.sledeci(b)?;
                i += nula;
                k[red[i.min(63)] as usize] = v;
                i += 1;
                if kraj || i > 63 {
                    break;
                }
            }
        }
        if po_susedu {
            for i in 1..8 {
                if gore { k[i] += s.v[ja - s.w].1[i] } else { k[i * 8] += s.v[ja - 1].0[i] }
            }
        }
        k[0] *= 8;
        for i in 0..8 {
            (s.v[ja].0[i], s.v[ja].1[i]) = (k[i * 8], k[i]);
        }
        for v in k[1..].iter_mut().filter(|v| **v != 0) {
            *v = *v * 2 * q + v.signum() * ((q - 1) | 1);
        }
        Some(())
    }
    /// Srednja vrednost pomaka levo, gore i gore desno.
    fn predvidi(&self, mx: usize, my: usize, prvi_red: bool) -> [i32; 2] {
        let p = |x: isize, y: usize| if x < 0 || x >= self.mw as isize { [0; 2] } else { self.pomaci[y * self.mw + x as usize] };
        let x = mx as isize;
        let a = p(x - 1, my);
        if prvi_red {
            return a;
        }
        let (g, d) = (p(x, my - 1), p(x + 1, my - 1));
        [0, 1].map(|i| a[i].max(g[i]).min(a[i].min(g[i]).max(d[i])))
    }
    fn citaj_pomak(&self, b: &mut Bitovi, p: i32) -> Option<i32> {
        let k = b.kod(&self.pomak)? as i32;
        if k == 0 {
            return Some(p);
        }
        let v = p + if b.uzmi(1)? == 1 { -k } else { k };
        Some(if v <= -64 { v + 64 } else if v >= 64 { v - 64 } else { v })
    }
    /// Prepisuje kvadrat iz prethodne slike, pomeren za pola tacke tacnosti.
    fn prenesi(&mut self, mx: usize, my: usize, m: [i32; 2]) {
        for r in 0..3 {
            let (n, w, h) = if r == 0 { (16, self.mw * 16, self.mh * 16) } else { (8, self.mw * 8, self.mh * 8) };
            // boja ima upola manje tacaka: ostatak pomaka se zaokruzuje na polovinu
            let polu = |v: i32| if r == 0 { (v >> 1, v & 1) } else { (v >> 2, (v & 3 != 0) as i32) };
            let ((dx, px), (dy, py)) = (polu(m[0]), polu(m[1]));
            let (x0, y0) = ((mx * n) as i32 + dx, (my * n) as i32 + dy);
            let (iz, u) = (&self.pre.p[r], &mut self.kadar.p[r]);
            let red = |y: i32| y.clamp(0, h as i32 - 1) as usize * w;
            for y in 0..n {
                let (a, b) = (red(y0 + y as i32), red(y0 + y as i32 + py));
                let o = &mut u[(my * n + y) * w + mx * n..][..n];
                for (x, o) in o.iter_mut().enumerate() {
                    let (s, t) = ((x0 + x as i32).clamp(0, w as i32 - 1) as usize, (x0 + x as i32 + px).clamp(0, w as i32 - 1) as usize);
                    let z = |i: usize| iz[i] as u32;
                    *o = match (px, py) {
                        (0, 0) => iz[a + s],
                        (1, 0) => ((z(a + s) + z(a + t) + 1) >> 1) as u8,
                        (0, _) => ((z(a + s) + z(b + s) + 1) >> 1) as u8,
                        _ => ((z(a + s) + z(a + t) + z(b + s) + z(b + t) + 2) >> 2) as u8,
                    };
                }
            }
        }
    }
}

/// Delovi AVI fajla koji igri trebaju.
pub struct Avi {
    pub w: usize,
    pub h: usize,
    pub fps: f32,
    d: Vec<u8>,
    kadrovi: Vec<(usize, usize)>,
    zvuk: Vec<(usize, usize)>,
    hz: u32,
    bita: u16,
    kanala: u16,
}
impl Avi {
    pub fn otvori(d: Vec<u8>) -> Option<Avi> {
        if d.get(..4)? != b"RIFF" || d.get(8..12)? != b"AVI " {
            return None;
        }
        let mut a = Avi { w: 0, h: 0, fps: 15.0, kadrovi: vec![], zvuk: vec![], hz: 0, bita: 0, kanala: 0, d: vec![] };
        let u = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
        let (mut p, mut slika) = (12, false);
        while let (Some(ime), Some(n)) = (d.get(p..p + 4), u(p + 4)) {
            let (t, n) = (p + 8, n as usize);
            match ime {
                b"LIST" => {
                    p += 12; // ulazi unutra
                    continue;
                }
                b"avih" => a.fps = 1e6 / u(t)?.max(1) as f32,
                b"strh" => slika = d.get(t..t + 4)? == b"vids",
                b"strf" if slika => (a.w, a.h) = (u(t + 4)? as usize, u(t + 8)? as usize),
                b"strf" => {
                    (a.kanala, a.hz) = (u(t)?.to_le_bytes()[2] as u16, u(t + 4)?);
                    a.bita = (u(t + 12)? >> 16) as u16;
                }
                _ if ime.ends_with(b"dc") || ime.ends_with(b"db") => a.kadrovi.push((t, t.saturating_add(n).min(d.len()))),
                _ if ime.ends_with(b"wb") => a.zvuk.push((t, t.saturating_add(n).min(d.len()))),
                _ => {}
            }
            p = t.checked_add(n)?.checked_add(n % 2)?;
        }
        a.d = d;
        (a.w > 0 && a.w <= 4096 && a.h > 0 && a.h <= 4096 && !a.kadrovi.is_empty()).then_some(a)
    }
    pub fn trajanje(&self) -> f64 {
        self.kadrovi.len() as f64 / self.fps as f64
    }
    pub fn kadrova(&self) -> usize {
        self.kadrovi.len()
    }
    pub fn zvuk(&self) -> Option<(u32, Vec<i16>)> {
        let b: Vec<u8> = self.zvuk.iter().flat_map(|(a, b)| self.d[*a..*b].iter().copied()).collect();
        Some((self.hz, uzorci(&b, self.bita, self.kanala)?))
    }
}
/// PCM od 8 ili 16 bita, sveden na jedan kanal.
fn uzorci(b: &[u8], bita: u16, kanala: u16) -> Option<Vec<i16>> {
    let k = kanala.max(1) as usize;
    let v: Vec<i32> = match bita {
        8 => b.iter().map(|v| (*v as i32 - 128) * 256).collect(),
        16 => b.chunks_exact(2).map(|v| i16::from_le_bytes([v[0], v[1]]) as i32).collect(),
        _ => return None,
    };
    Some(v.chunks_exact(k).map(|c| (c.iter().sum::<i32>() / k as i32) as i16).collect())
}
/// Microsoft ADPCM: svaki uzorak je cetiri bita razlike od predvidjenog, a korak se menja u hodu. Kanali se mesaju u jedan.
fn adpcm(b: &[u8], blok: usize, kanala: u16) -> Option<Vec<i16>> {
    const KORAK: [i32; 16] = [230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230];
    const K: [(i32, i32); 7] = [(256, 0), (512, -256), (0, 0), (192, 64), (240, 0), (460, -208), (392, -232)];
    let n = kanala as usize;
    if n == 0 || n > 2 || blok < 7 * n {
        return None;
    }
    let mut o = vec![];
    for c in b.chunks(blok).filter(|c| c.len() >= 7 * n) {
        let r = |i: usize| i16::from_le_bytes([c[i], c[i + 1]]) as i32;
        let mut s: Vec<(i32, i32, i32, i32, i32)> = vec![];
        for k in 0..n {
            let (a, d) = *K.get(c[k] as usize)?;
            s.push((a, d, r(n + 2 * k), r(3 * n + 2 * k), r(5 * n + 2 * k)));
        }
        let srednje = |v: &mut dyn Iterator<Item = i32>| (v.sum::<i32>() / n as i32) as i16;
        o.push(srednje(&mut s.iter().map(|x| x.4)));
        o.push(srednje(&mut s.iter().map(|x| x.3)));
        let cetvrtine: Vec<u8> = c[7 * n..].iter().flat_map(|x| [x >> 4, x & 15]).collect();
        for u in cetvrtine.chunks_exact(n) {
            for (x, q) in s.iter_mut().zip(u) {
                let e = if *q > 7 { *q as i32 - 16 } else { *q as i32 };
                let v = ((x.3 * x.0 + x.4 * x.1) / 256 + e * x.2).clamp(-32768, 32767);
                (x.4, x.3, x.2) = (x.3, v, (KORAK[*q as usize] * x.2 / 256).max(16));
            }
            o.push(srednje(&mut s.iter().map(|x| x.3)));
        }
    }
    Some(o)
}
/// WAV fajl: (ucestanost, uzorci).
pub fn wav(d: &[u8]) -> Option<(u32, Vec<i16>)> {
    if d.get(..4)? != b"RIFF" || d.get(8..12)? != b"WAVE" {
        return None;
    }
    let u = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
    let (mut p, mut f) = (12usize, None);
    while let (Some(ime), Some(n)) = (d.get(p..p + 4), u(p + 4)) {
        let (t, n) = (p + 8, n as usize);
        if ime == b"fmt " {
            let (prvi, blok_bita) = (u(t)?, u(t + 12)?);
            f = Some((prvi as u16, (prvi >> 16) as u16, u(t + 4)?, blok_bita as u16 as usize, (blok_bita >> 16) as u16));
        } else if ime == b"data" {
            let (vrsta, k, hz, vel_bloka, bita) = f?;
            let kraj = t.saturating_add(n).min(d.len());
            let deo = &d[t.min(d.len())..kraj];
            if vrsta == 2 {
                return Some((hz, adpcm(deo, vel_bloka, k)?));
            }
            return Some((hz, uzorci(deo, bita, k)?));
        }
        p = t.checked_add(n)?.checked_add(n % 2)?;
    }
    None
}

/// Snimak sa diska kao niz kadrova. Bela ivica oko voditelja (deo starog kodiranja) se odseca.
pub struct Snimak {
    a: Avi,
    s: Slika,
    i: usize,
    izlaz: Kadar,
}
impl Snimak {
    pub fn otvori(d: Vec<u8>) -> Option<Snimak> {
        let a = Avi::otvori(d)?;
        let s = Slika::nova(a.w, a.h);
        let izlaz = Kadar::new(a.w & !1, a.h & !1);
        Some(Snimak { a, s, i: 0, izlaz })
    }
    pub fn mere(&self) -> (usize, usize, f32, usize) {
        (self.izlaz.w, self.izlaz.h, self.a.fps, self.a.kadrovi.len())
    }
    /// Prazan ili ostecen kadar ponavlja prethodnu sliku.
    pub fn sledeci(&mut self) -> Option<&Kadar> {
        let (a, b) = *self.a.kadrovi.get(self.i)?;
        self.i += 1;
        if b > a {
            self.s.dekodiraj(&self.a.d[a..b]);
            for r in 0..3 {
                let k = (r > 0) as usize;
                let (w, sw) = (self.izlaz.w >> k, self.s.kadar.w >> k);
                self.izlaz.p[r].chunks_exact_mut(w).zip(self.s.kadar.p[r].chunks_exact(sw)).for_each(|(o, i)| o.copy_from_slice(&i[..w]));
            }
        }
        Some(&self.izlaz)
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn wav_sa_junk_delom() {
        let mut d = Vec::new();
        d.extend_from_slice(b"RIFF");
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(b"WAVE");
        // JUNK pre fmt pomera fmt sa uobicajenog mesta
        d.extend_from_slice(b"JUNK");
        d.extend_from_slice(&8u32.to_le_bytes());
        d.extend_from_slice(&[0u8; 8]);
        d.extend_from_slice(b"fmt ");
        d.extend_from_slice(&16u32.to_le_bytes());
        d.extend_from_slice(&1u16.to_le_bytes()); // PCM
        d.extend_from_slice(&1u16.to_le_bytes()); // mono
        d.extend_from_slice(&22050u32.to_le_bytes());
        d.extend_from_slice(&44100u32.to_le_bytes());
        d.extend_from_slice(&2u16.to_le_bytes()); // block align
        d.extend_from_slice(&16u16.to_le_bytes()); // bits
        d.extend_from_slice(b"data");
        d.extend_from_slice(&4u32.to_le_bytes());
        d.extend_from_slice(&1000i16.to_le_bytes());
        d.extend_from_slice(&(-1000i16).to_le_bytes());
        assert_eq!(wav(&d), Some((22050, vec![1000, -1000])));
    }
}
