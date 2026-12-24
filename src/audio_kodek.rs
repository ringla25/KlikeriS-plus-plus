//! KLA - sopstveni kodek zvuka bez gubitaka: fiksni prediktori 0-6. reda + Rice kod po blokovima.
//! Fajl: "KLA1" ucestanost:u32 uzoraka:u32, pa blokovi od 1024 uzorka (mono, 16 bita).
const BLOK: usize = 1024;
const RED: usize = 7;

fn predvidi(o: &[i32], i: usize, red: usize) -> i64 {
    const K: [&[i64]; RED] = [&[], &[1], &[2, -1], &[3, -3, 1], &[4, -6, 4, -1], &[5, -10, 10, -5, 1], &[6, -15, 20, -15, 6, -1]];
    K[red].iter().enumerate().map(|(j, k)| if i > j { k * o[i - 1 - j] as i64 } else { 0 }).sum()
}

struct Pisac {
    o: Vec<u8>,
    a: u64,
    n: u32,
}
impl Pisac {
    fn b(&mut self, v: u32, n: u32) {
        self.a = self.a << n | v as u64;
        self.n += n;
        while self.n >= 8 {
            self.n -= 8;
            self.o.push((self.a >> self.n) as u8);
        }
        self.a &= (1 << self.n) - 1;
    }
}
struct Citac<'a> {
    d: &'a [u8],
    a: u64,
    n: u32,
}
impl Citac<'_> {
    fn b(&mut self, n: u32) -> u32 {
        while self.n < n {
            let (b, r) = self.d.split_first().map(|(b, r)| (*b, r)).unwrap_or((0x55, &[]));
            self.d = r;
            self.a = self.a << 8 | b as u64;
            self.n += 8;
        }
        self.n -= n;
        let v = self.a >> self.n;
        self.a &= (1 << self.n) - 1;
        v as u32
    }
}

pub fn kodiraj(s: &[i16], hz: u32) -> Vec<u8> {
    let x: Vec<i32> = s.iter().map(|v| *v as i32).collect();
    let mut p = Pisac { o: b"KLA1".to_vec(), a: 0, n: 0 };
    p.o.extend(hz.to_le_bytes());
    p.o.extend((s.len() as u32).to_le_bytes());
    let mut i = 0;
    while i < x.len() {
        let kr = (i + BLOK).min(x.len());
        let ost = |r: usize| (i..kr).map(|j| x[j] as i64 - predvidi(&x, j, r)).map(|e| ((e << 1) ^ (e >> 63)) as u64).collect::<Vec<_>>();
        let (red, e) = (0..RED).map(|r| (r, ost(r))).min_by_key(|(_, e)| e.iter().sum::<u64>()).unwrap();
        let sr = e.iter().sum::<u64>() / e.len() as u64;
        let k = (64 - (sr + 1).leading_zeros()).saturating_sub(1).min(15);
        p.b(red as u32, 3);
        p.b(k, 4);
        for v in e {
            let q = v >> k;
            if q < 24 {
                p.b(1, q as u32 + 1);
                p.b((v & ((1 << k) - 1)) as u32, k);
            } else {
                p.b(0, 24);
                p.b(v as u32, 24);
            }
        }
        i = kr;
    }
    p.b(0, 7);
    p.o
}

pub fn dekodiraj(d: &[u8]) -> Option<(u32, Vec<i16>)> {
    if d.len() < 12 || &d[..4] != b"KLA1" {
        return None;
    }
    let hz = u32::from_le_bytes(d[4..8].try_into().ok()?);
    let n = u32::from_le_bytes(d[8..12].try_into().ok()?) as usize;
    if n > d.len() * 64 {
        return None;
    }
    let mut c = Citac { d: &d[12..], a: 0, n: 0 };
    let mut x: Vec<i32> = Vec::with_capacity(n);
    while x.len() < n {
        let red = (c.b(3) as usize).min(RED - 1);
        let k = c.b(4);
        for _ in 0..BLOK.min(n - x.len()) {
            let mut q = 0;
            while q < 24 && c.b(1) == 0 {
                q += 1;
            }
            let v = if q < 24 { (q as u64) << k | c.b(k) as u64 } else { c.b(24) as u64 };
            let e = (v >> 1) as i64 ^ -((v & 1) as i64);
            let s = predvidi(&x, x.len(), red) + e;
            x.push(s.clamp(-32768, 32767) as i32);
        }
    }
    Some((hz, x.into_iter().map(|v| v as i16).collect()))
}

#[test]
fn zvuk_se_vraca_bez_gubitka() {
    let mut z = 12345u32;
    let s: Vec<i16> = (0..5000)
        .map(|i| {
            z = z.wrapping_mul(1664525).wrapping_add(1013904223);
            let sum = (z >> 20) as i32 - 2048;
            if i > 4000 { (z >> 16) as i16 } else { ((i as f32 * 0.05).sin() * 12000.0) as i16 + sum as i16 }
        })
        .collect();
    assert_eq!(dekodiraj(&kodiraj(&s, 48000)).unwrap(), (48000, s));
}
