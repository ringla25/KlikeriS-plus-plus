//! Obican (baseline) JPEG, samo za fotografije uz nova pitanja: kao PNG bile bi deset puta vece.
use crate::png::Slika;

const CIK: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52,
    45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
];
/// Hafmanova tabela: za svaku duzinu prvi kod, broj kodova i mesto prvog znaka.
#[derive(Clone, Default)]
struct Hafman {
    broj: [i32; 17],
    znak: Vec<u8>,
}
struct Bitovi<'a> {
    d: &'a [u8],
    i: usize,
    b: u32,
    n: u32,
}
impl Bitovi<'_> {
    fn bit(&mut self) -> i32 {
        if self.n == 0 {
            // iza kraja i ispred oznake stizu nule, pa ostecena slika ne obara igru
            self.b = match (self.d.get(self.i), self.d.get(self.i + 1)) {
                (Some(255), Some(0)) => { self.i += 2; 255 }
                (Some(255), _) | (None, _) => 0,
                (Some(&v), _) => { self.i += 1; v as u32 }
            };
            self.n = 8;
        }
        self.n -= 1;
        (self.b >> self.n & 1) as i32
    }
    fn znak(&mut self, h: &Hafman) -> Option<u8> {
        let (mut kod, mut prvi, mut mesto) = (0, 0, 0);
        for k in 1..17 {
            kod |= self.bit();
            if kod - prvi < h.broj[k] {
                return h.znak.get((mesto + kod - prvi) as usize).copied();
            }
            mesto += h.broj[k];
            prvi = (prvi + h.broj[k]) << 1;
            kod <<= 1;
        }
        None
    }
    fn broj(&mut self, n: u8) -> i32 {
        let v = (0..n).fold(0, |v, _| v << 1 | self.bit());
        if n > 0 && v < 1 << (n - 1) { v - (1 << n) + 1 } else { v }
    }
}
#[derive(Default)]
struct Kanal {
    ime: u8,
    h: usize,
    v: usize,
    q: usize,
    dc: usize,
    ac: usize,
    pre: i32,
    sir: usize,
    px: Vec<u8>,
}
fn u16be(d: &[u8], i: usize) -> Option<usize> {
    Some((*d.get(i)? as usize) << 8 | *d.get(i + 1)? as usize)
}
/// Delovi zaglavlja: (oznaka, sadrzaj, mesto posle njega).
fn deo(d: &[u8], i: usize) -> Option<(u8, &[u8], usize)> {
    let n = u16be(d, i + 2)?;
    (d.get(i)? == &255 && n >= 2).then_some(())?;
    Some((d[i + 1], d.get(i + 4..i + 2 + n)?, i + 2 + n))
}
pub fn velicina(d: &[u8]) -> Option<(usize, usize)> {
    let mut i = 2;
    loop {
        let (o, s, k) = deo(d, i)?;
        if o == 0xC0 {
            return Some((u16be(s, 3)?, u16be(s, 1)?));
        }
        i = k;
    }
}
pub fn ucitaj(d: &[u8]) -> Option<Slika> {
    (d.get(..2)? == [255, 0xD8]).then_some(())?;
    let mut i = 2;
    let mut q = vec![[1f32; 64]; 4];
    let mut haf = vec![Hafman::default(); 8];
    let (mut w, mut h) = (0, 0);
    let mut kan: Vec<Kanal> = vec![];
    let mut korak = 0;
    loop {
        let (o, mut s, k) = deo(d, i)?;
        i = k;
        match o {
            0xDB => {
                while !s.is_empty() {
                    let t = q.get_mut(s[0] as usize)?;
                    s.get(1..65)?.iter().zip(CIK).for_each(|(v, z)| t[z] = *v as f32);
                    s = &s[65..];
                }
            }
            0xC4 => {
                while !s.is_empty() {
                    let mut t = Hafman::default();
                    s.get(1..17)?.iter().enumerate().for_each(|(k, v)| t.broj[k + 1] = *v as i32);
                    let n = t.broj.iter().sum::<i32>() as usize;
                    t.znak = s.get(17..17 + n)?.to_vec();
                    *haf.get_mut((s[0] >> 4) as usize * 4 + (s[0] & 15) as usize)? = t;
                    s = &s[17 + n..];
                }
            }
            0xC0 => {
                (h, w) = (u16be(s, 1)?, u16be(s, 3)?);
                (w > 0 && h > 0 && w <= 4096 && h <= 4096 && s[0] == 8).then_some(())?;
                for c in s.get(6..)?.chunks_exact(3) {
                    kan.push(Kanal { ime: c[0], h: (c[1] >> 4) as usize, v: (c[1] & 15) as usize, q: (c[2] & 3) as usize, ..Default::default() });
                }
                (kan.len() == 3 && kan.iter().all(|k| (1..=2).contains(&k.h) && (1..=2).contains(&k.v))).then_some(())?;
            }
            0xC1..=0xCF => return None, // progresivne i ostale retke vrste
            0xDD => korak = u16be(s, 0)?,
            0xDA => {
                for c in s.get(1..1 + 2 * *s.first()? as usize)?.chunks_exact(2) {
                    let k = kan.iter_mut().find(|k| k.ime == c[0])?;
                    (k.dc, k.ac) = ((c[1] >> 4 & 3) as usize, 4 + (c[1] & 3) as usize);
                }
                break;
            }
            _ => {}
        }
    }
    let (mh, mv) = (kan.iter().map(|k| k.h).max()?, kan.iter().map(|k| k.v).max()?);
    let (mx, my) = (w.div_ceil(8 * mh), h.div_ceil(8 * mv));
    for k in &mut kan {
        k.sir = mx * k.h * 8;
        k.px = vec![0; k.sir * my * k.v * 8];
    }
    let mut kos = [[0f32; 8]; 8];
    for (x, r) in kos.iter_mut().enumerate() {
        for (u, v) in r.iter_mut().enumerate() {
            *v = ((2 * x + 1) as f32 * u as f32 * std::f32::consts::PI / 16.0).cos() * if u == 0 { 0.125f32.sqrt() } else { 0.5 };
        }
    }
    let mut b = Bitovi { d, i, b: 0, n: 0 };
    for m in 0..mx * my {
        if korak > 0 && m > 0 && m % korak == 0 {
            b.n = 0;
            b.i += 2;
            kan.iter_mut().for_each(|k| k.pre = 0);
        }
        for k in &mut kan {
            for z in 0..k.h * k.v {
                let mut c = [0f32; 64];
                let n = b.znak(&haf[k.dc])?;
                k.pre = k.pre.wrapping_add(b.broj(n.min(15)));
                c[0] = k.pre as f32 * q[k.q][0];
                let mut j = 1;
                while j < 64 {
                    let s = b.znak(&haf[k.ac])?;
                    if s == 0 {
                        break;
                    }
                    j += (s >> 4) as usize;
                    if j > 63 {
                        break;
                    }
                    c[CIK[j]] = b.broj(s & 15) as f32 * q[k.q][CIK[j]];
                    j += 1;
                }
                let mut t = [0f32; 64];
                for y in 0..8 {
                    for x in 0..8 {
                        t[y * 8 + x] = (0..8).map(|u| c[y * 8 + u] * kos[x][u]).sum();
                    }
                }
                let x0 = (m % mx * k.h + z % k.h) * 8;
                let y0 = (m / mx * k.v + z / k.h) * 8;
                for y in 0..8 {
                    for x in 0..8 {
                        let v: f32 = (0..8).map(|u| t[u * 8 + x] * kos[y][u]).sum();
                        k.px[(y0 + y) * k.sir + x0 + x] = (v + 128.0).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let [l, cb, cr] = [0, 1, 2].map(|c| { let k = &kan[c]; k.px[y * k.v / mv * k.sir + x * k.h / mh] as f32 });
            let (cb, cr) = (cb - 128.0, cr - 128.0);
            px.extend([l + 1.402 * cr, l - 0.344136 * cb - 0.714136 * cr, l + 1.772 * cb].map(|v| v.round().clamp(0.0, 255.0) as u8));
            px.push(255);
        }
    }
    Some(Slika { w, h, px })
}

#[cfg(test)]
mod testovi {
    /// Ostecen fajl sme da da losu sliku ili nista, ali ne sme da obori igru.
    #[test]
    fn ostecen_jpeg_ne_obara() {
        let Some(f) = std::fs::read_dir("data/nova/img").ok().and_then(|d| d.flatten().map(|f| f.path()).find(|f| f.extension().is_some_and(|e| e == "jpg"))) else { return };
        let d = std::fs::read(f).unwrap();
        let s = super::ucitaj(&d).unwrap();
        assert_eq!((s.w, s.h), super::velicina(&d).unwrap());
        let mut r = crate::pravila::Slucaj::new(5);
        for _ in 0..60 {
            let mut k = d.clone();
            for _ in 0..4 {
                let n = k.len();
                k[r.br(n)] = r.br(256) as u8;
            }
            k.truncate(d.len() / 2 + r.br(d.len() / 2));
            super::ucitaj(&k);
        }
    }
}
