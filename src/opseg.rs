//! Adaptivni binarni aritmeticki koder (range coder) - osnova video kodeka.

#[derive(Clone, Copy)]
pub struct Bit(u16);
impl Default for Bit {
    fn default() -> Self {
        Bit(1 << 11)
    }
}
const BRZINA: u16 = 4;

pub struct Koder {
    low: u64,
    range: u32,
    cache: u8,
    cekaju: u64,
    pub izlaz: Vec<u8>,
}
impl Default for Koder {
    fn default() -> Self {
        Self::new()
    }
}
impl Koder {
    pub fn new() -> Self {
        Koder { low: 0, range: u32::MAX, cache: 0, cekaju: 1, izlaz: Vec::new() }
    }
    fn pomeri(&mut self) {
        if self.low < 0xFF00_0000 || self.low > 0xFFFF_FFFF {
            let prenos = (self.low >> 32) as u8;
            let mut b = self.cache;
            loop {
                self.izlaz.push(b.wrapping_add(prenos));
                b = 0xFF;
                self.cekaju -= 1;
                if self.cekaju == 0 {
                    break;
                }
            }
            self.cache = (self.low >> 24) as u8;
        }
        self.cekaju += 1;
        self.low = (self.low & 0x00FF_FFFF) << 8;
    }
    pub fn bit(&mut self, m: &mut Bit, b: bool) {
        let g = (self.range >> 12) * m.0 as u32;
        if b {
            self.low += g as u64;
            self.range -= g;
            m.0 -= m.0 >> BRZINA;
        } else {
            self.range = g;
            m.0 += (4096 - m.0) >> BRZINA;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.pomeri();
        }
    }
    pub fn sirov(&mut self, b: bool) {
        self.range >>= 1;
        if b {
            self.low += self.range as u64;
        }
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.pomeri();
        }
    }
    pub fn kraj(mut self) -> Vec<u8> {
        for _ in 0..5 {
            self.pomeri();
        }
        self.izlaz
    }
}

pub struct Dekoder<'a> {
    d: &'a [u8],
    p: usize,
    range: u32,
    kod: u32,
}
impl<'a> Dekoder<'a> {
    pub fn new(d: &'a [u8]) -> Self {
        let mut s = Dekoder { d, p: 1, range: u32::MAX, kod: 0 };
        for _ in 0..4 {
            s.kod = s.kod << 8 | s.bajt();
        }
        s
    }
    fn bajt(&mut self) -> u32 {
        let b = self.d.get(self.p).copied().unwrap_or(0);
        self.p += 1;
        b as u32
    }
    fn norm(&mut self) {
        while self.range < 1 << 24 {
            self.range <<= 8;
            self.kod = self.kod << 8 | self.bajt();
        }
    }
    #[inline]
    pub fn bit(&mut self, m: &mut Bit) -> bool {
        let g = (self.range >> 12) * m.0 as u32;
        let b = self.kod >= g;
        if b {
            self.kod -= g;
            self.range -= g;
            m.0 -= m.0 >> BRZINA;
        } else {
            self.range = g;
            m.0 += (4096 - m.0) >> BRZINA;
        }
        self.norm();
        b
    }
    pub fn sirov(&mut self) -> bool {
        self.range >>= 1;
        let b = self.kod >= self.range;
        if b {
            self.kod -= self.range;
        }
        self.norm();
        b
    }
}

/// Ista funkcija opisuje i pisanje i citanje: tako format ne moze da se "razidje".
pub trait Tok {
    fn b(&mut self, m: &mut Bit, v: bool) -> bool;
    fn s(&mut self, v: bool) -> bool;
}
impl Tok for Koder {
    fn b(&mut self, m: &mut Bit, v: bool) -> bool {
        self.bit(m, v);
        v
    }
    fn s(&mut self, v: bool) -> bool {
        self.sirov(v);
        v
    }
}
impl Tok for Dekoder<'_> {
    #[inline]
    fn b(&mut self, m: &mut Bit, _: bool) -> bool {
        self.bit(m)
    }
    fn s(&mut self, _: bool) -> bool {
        self.sirov()
    }
}

/// Model za neoznacene brojeve: unarno do 12, pa Exp-Golomb.
#[derive(Clone, Copy, Default)]
pub struct Broj([Bit; 13]);
impl Broj {
    pub fn kod<T: Tok>(&mut self, t: &mut T, v: u32) -> u32 {
        let mut n = 0;
        while n < 12 {
            if !t.b(&mut self.0[n as usize], v > n) {
                return n;
            }
            n += 1;
        }
        let ost = v.wrapping_sub(12).wrapping_add(1);
        let mut k = 0;
        while k < 20 && t.b(&mut self.0[12], (ost >> (k + 1)) != 0 && v >= 12) {
            k += 1;
        }
        let mut r = 1u32;
        for i in (0..k).rev() {
            r = r << 1 | t.s(ost >> i & 1 == 1) as u32;
        }
        r - 1 + 12
    }
    pub fn oznacen<T: Tok>(&mut self, t: &mut T, v: i32) -> i32 {
        let a = self.kod(t, v.unsigned_abs());
        if a == 0 {
            0
        } else if t.s(v < 0) {
            -(a as i32)
        } else {
            a as i32
        }
    }
}
