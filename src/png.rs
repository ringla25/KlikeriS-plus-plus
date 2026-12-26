//! Mali PNG citac (8 bita, siva/RGB/RGBA/paleta, bez preplitanja) sa sopstvenim inflate-om.
pub struct Slika {
    pub w: usize,
    pub h: usize,
    /// RGBA
    pub px: Vec<u8>,
}

struct Bitovi<'a> {
    d: &'a [u8],
    p: usize,
    a: u64,
    n: u32,
}
impl Bitovi<'_> {
    fn dopuni(&mut self) {
        while self.n <= 48 {
            self.a |= (self.d.get(self.p).copied().unwrap_or(0) as u64) << self.n;
            self.p += 1;
            self.n += 8;
        }
    }
    fn uzmi(&mut self, n: u32) -> usize {
        self.dopuni();
        let v = self.a & ((1 << n) - 1);
        self.a >>= n;
        self.n -= n;
        v as usize
    }
}
/// Direktna tabela: indeks je obrnutih 15 bita, vrednost simbol<<4 | duzina.
struct Huf(Vec<u16>, u32);
impl Huf {
    fn new(duz: &[u8]) -> Option<Huf> {
        let m = *duz.iter().max()? as u32;
        if m == 0 {
            return Some(Huf(vec![0; 2], 1));
        }
        let mut t = vec![0u16; 1 << m];
        let mut kod = 0u32;
        for l in 1..=m {
            for (s, _) in duz.iter().enumerate().filter(|(_, d)| **d as u32 == l) {
                if kod >> l != 0 {
                    return None;
                }
                let mut i = (kod.reverse_bits() >> (32 - l)) as usize;
                while i < t.len() {
                    t[i] = (s as u16) << 4 | l as u16;
                    i += 1 << l;
                }
                kod += 1;
            }
            kod <<= 1;
        }
        Some(Huf(t, m))
    }
    #[inline]
    fn cit(&self, b: &mut Bitovi) -> Option<usize> {
        b.dopuni();
        let e = self.0[(b.a & ((1 << self.1) - 1)) as usize];
        let l = (e & 15) as u32;
        if l == 0 {
            return None;
        }
        b.a >>= l;
        b.n -= l;
        Some((e >> 4) as usize)
    }
}

pub fn inflate(d: &[u8], ocekivano: usize) -> Option<Vec<u8>> {
    let mut o = Vec::with_capacity(ocekivano);
    let mut b = Bitovi { d, p: 0, a: 0, n: 0 };
    loop {
        let kraj = b.uzmi(1);
        let (ll, dd);
        match b.uzmi(2) {
            0 => {
                let v = b.n % 8;
                b.uzmi(v);
                let n = b.uzmi(16);
                let nlen = b.uzmi(16);
                if (n ^ nlen) != 0xFFFF {
                    return None;
                }
                for _ in 0..n {
                    o.push(b.uzmi(8) as u8);
                }
                if b.p > d.len() + 16 {
                    return None;
                }
                if kraj == 1 {
                    return Some(o);
                }
                continue;
            }
            1 => {
                let mut l = [8u8; 288];
                l[144..256].fill(9);
                l[256..280].fill(7);
                ll = Huf::new(&l)?;
                dd = Huf::new(&[5; 32])?;
            }
            2 => {
                let (hl, hd, hc) = (b.uzmi(5) + 257, b.uzmi(5) + 1, b.uzmi(4) + 4);
                let mut c = [0u8; 19];
                for i in [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15].into_iter().take(hc) {
                    c[i] = b.uzmi(3) as u8;
                }
                let ch = Huf::new(&c)?;
                let mut l = Vec::with_capacity(hl + hd);
                while l.len() < hl + hd {
                    let (v, n) = match ch.cit(&mut b)? {
                        16 => (*l.last()?, 3 + b.uzmi(2)),
                        17 => (0, 3 + b.uzmi(3)),
                        18 => (0, 11 + b.uzmi(7)),
                        s => (s as u8, 1),
                    };
                    l.extend(std::iter::repeat_n(v, n));
                }
                ll = Huf::new(&l[..hl])?;
                dd = Huf::new(&l[hl..hl + hd])?;
            }
            _ => return None,
        }
        loop {
            if b.p > d.len() + 16 {
                return None;
            }
            let s = ll.cit(&mut b)?;
            if s < 256 {
                o.push(s as u8);
                continue;
            }
            if s == 256 {
                break;
            }
            let s = s - 257;
            let n = match s {
                0..=7 => s + 3,
                8..=27 => {
                    let e = (s / 4 - 1) as u32;
                    ((4 + s % 4) << e) + 3 + b.uzmi(e)
                }
                28 => 258,
                _ => return None,
            };
            let s = dd.cit(&mut b)?;
            if s > 29 {
                return None;
            }
            let r = if s < 4 {
                s + 1
            } else {
                let e = (s / 2 - 1) as u32;
                ((2 + s % 2) << e) + 1 + b.uzmi(e)
            };
            if r > o.len() {
                return None;
            }
            let p = o.len() - r;
            for i in 0..n {
                o.push(o[p + i]);
            }
        }
        if kraj == 1 {
            return Some(o);
        }
    }
}

pub fn ucitaj(d: &[u8]) -> Option<Slika> {
    if d.get(..8)? != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let (mut p, mut idat, mut pal, mut prov) = (8, Vec::new(), Vec::new(), Vec::new());
    let (mut w, mut h, mut tip) = (0, 0, 0);
    while p + 8 <= d.len() {
        let n = u32::from_be_bytes(d[p..p + 4].try_into().ok()?) as usize;
        let c = d.get(p + 8..p.checked_add(8)?.checked_add(n)?)?;
        match &d[p + 4..p + 8] {
            b"IHDR" => {
                w = u32::from_be_bytes(c.get(..4)?.try_into().ok()?) as usize;
                h = u32::from_be_bytes(c.get(4..8)?.try_into().ok()?) as usize;
                tip = *c.get(9)?;
                if c[8] != 8 || c.get(12) != Some(&0) || w * h == 0 || w > 16384 || h > 16384 {
                    return None;
                }
            }
            b"PLTE" => pal = c.to_vec(),
            b"tRNS" => prov = c.to_vec(),
            b"IDAT" => idat.extend_from_slice(c),
            b"IEND" => break,
            _ => {}
        }
        p = p.checked_add(12)?.checked_add(n)?;
    }
    let k = match tip { 0 | 3 => 1, 2 => 3, 4 => 2, 6 => 4, _ => return None };
    let red = w * k;
    let mut r = inflate(idat.get(2..)?, (red + 1) * h)?;
    if r.len() < (red + 1) * h {
        return None;
    }
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let (pre, ost) = r.split_at_mut(y * (red + 1));
        let gore: &[u8] = if y > 0 { &pre[pre.len() - red..] } else { &[] };
        let f = ost[0];
        let t = &mut ost[1..=red];
        for i in 0..red {
            let a = if i >= k { t[i - k] } else { 0 };
            let b = if y > 0 { gore[i] } else { 0 };
            let c = if y > 0 && i >= k { gore[i - k] } else { 0 };
            let d = match f {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) / 2) as u8,
                4 => {
                    let q = a as i32 + b as i32 - c as i32;
                    let (da, db, dc) = ((q - a as i32).abs(), (q - b as i32).abs(), (q - c as i32).abs());
                    if da <= db && da <= dc { a } else if db <= dc { b } else { c }
                }
                _ => return None,
            };
            t[i] = t[i].wrapping_add(d);
        }
        for c in t.chunks_exact(k) {
            px.extend_from_slice(&match tip {
                0 => [c[0], c[0], c[0], 255],
                2 => [c[0], c[1], c[2], 255],
                3 => {
                    let i = c[0] as usize;
                    let q = pal.get(i * 3..i * 3 + 3)?;
                    [q[0], q[1], q[2], prov.get(i).copied().unwrap_or(255)]
                }
                4 => [c[0], c[0], c[0], c[1]],
                _ => [c[0], c[1], c[2], c[3]],
            });
        }
    }
    Some(Slika { w, h, px })
}

/// Samo sirina i visina iz zaglavlja, bez raspakivanja slike.
pub fn velicina(z: &[u8]) -> Option<(usize, usize)> {
    let z: &[u8; 24] = z.first_chunk()?;
    let br = |i: usize| u32::from_be_bytes([z[i], z[i + 1], z[i + 2], z[i + 3]]) as usize;
    (z[..8] == *b"\x89PNG\r\n\x1a\n" && br(16) > 0 && br(20) > 0).then(|| (br(16), br(20)))
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn ostecen_inflate_ne_zaglavljuje() {
        // los nlen u nesazetom bloku
        assert!(inflate(&[0x01, 0x04, 0x00, 0x00, 0x00, 1, 2, 3, 4], 4).is_none());
        // ispravan nesazet blok
        assert_eq!(inflate(&[0x01, 0x03, 0x00, 0xfc, 0xff, 7, 8, 9], 3), Some(vec![7, 8, 9]));
        // skracen dinamicki blok gde kod 0 daje simbol ne sme u beskonacnu petlju
        assert!(inflate(&[0x05, 0x00, 0x00, 0x00, 0x00], 100).is_none());
    }
}
