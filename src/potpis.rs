//! ECDSA nad krivom P-256 i sertifikat kojim racunar potpisuje svoj .apk. Android trazi potpis da bi paket uopste
//! prihvatio i da bi novija verzija smela da zameni staru; zato kljuc nastaje jednom i ostaje na racunaru.
use crate::original::sha256;

/// Broj od 256 bita, najnizi deo prvi.
type B = [u64; 4];
const P: B = [0xffffffffffffffff, 0x00000000ffffffff, 0, 0xffffffff00000001];
const N: B = [0xf3b9cac2fc632551, 0xbce6faada7179e84, 0xffffffffffffffff, 0xffffffff00000000];
#[cfg(test)]
const B7: B = [0x3bce3c3e27d2604b, 0x651d06b0cc53b0f6, 0xb3ebbd55769886bc, 0x5ac635d8aa3a93e7];
const GX: B = [0xf4a13945d898c296, 0x77037d812deb33a0, 0xf8bce6e563a440f2, 0x6b17d1f2e12c4247];
const GY: B = [0xcbb6406837bf51f5, 0x2bce33576b315ece, 0x8ee7eb4a7c0f9e16, 0x4fe342e2fe1a7f9b];
const JEDAN: B = [1, 0, 0, 0];

fn iz_bajtova(d: &[u8]) -> B {
    std::array::from_fn(|i| u64::from_be_bytes(d[24 - i * 8..32 - i * 8].try_into().unwrap()))
}
fn u_bajtove(a: &B) -> [u8; 32] {
    let mut o = [0; 32];
    (0..4).for_each(|i| o[24 - i * 8..32 - i * 8].copy_from_slice(&a[i].to_be_bytes()));
    o
}
fn saberi(a: &B, b: &B) -> (B, bool) {
    let (mut o, mut c) = ([0; 4], 0u128);
    for i in 0..4 {
        c += a[i] as u128 + b[i] as u128;
        o[i] = c as u64;
        c >>= 64;
    }
    (o, c > 0)
}
fn oduzmi(a: &B, b: &B) -> (B, bool) {
    let (mut o, mut c) = ([0; 4], false);
    for i in 0..4 {
        let (x, p) = a[i].overflowing_sub(b[i]);
        let (x, q) = x.overflowing_sub(c as u64);
        (o[i], c) = (x, p || q);
    }
    (o, c)
}
/// Racunanje po modulu; mnozenje je Montgomerijevo, pa nema deljenja.
struct Polje {
    m: B,
    /// -1/m mod 2^64
    k: u64,
    /// 2^512 mod m
    r2: B,
}
impl Polje {
    fn novo(m: B) -> Polje {
        // Njutnov postupak: svaki korak udvostruci broj tacnih bitova
        let k = (0..6).fold(1u64, |x, _| x.wrapping_mul(2u64.wrapping_sub(m[0].wrapping_mul(x))));
        let mut f = Polje { m, k: k.wrapping_neg(), r2: JEDAN };
        f.r2 = (0..512).fold(JEDAN, |a, _| f.plus(&a, &a));
        f
    }
    fn plus(&self, a: &B, b: &B) -> B {
        let (s, preko) = saberi(a, b);
        let (t, ispod) = oduzmi(&s, &self.m);
        if preko || !ispod { t } else { s }
    }
    fn minus(&self, a: &B, b: &B) -> B {
        let (s, ispod) = oduzmi(a, b);
        if ispod { saberi(&s, &self.m).0 } else { s }
    }
    /// a * b / 2^256
    fn mont(&self, a: &B, b: &B) -> B {
        let mut t = [0u64; 6];
        for x in a {
            let mut c = 0u128;
            for j in 0..4 {
                c += t[j] as u128 + *x as u128 * b[j] as u128;
                t[j] = c as u64;
                c >>= 64;
            }
            c += t[4] as u128;
            (t[4], t[5]) = (c as u64, (c >> 64) as u64);
            let q = t[0].wrapping_mul(self.k);
            let mut c = (t[0] as u128 + q as u128 * self.m[0] as u128) >> 64;
            for j in 1..4 {
                c += t[j] as u128 + q as u128 * self.m[j] as u128;
                t[j - 1] = c as u64;
                c >>= 64;
            }
            c += t[4] as u128;
            t[3] = c as u64;
            t[4] = t[5] + (c >> 64) as u64;
        }
        let o = [t[0], t[1], t[2], t[3]];
        let (s, ispod) = oduzmi(&o, &self.m);
        if t[4] > 0 || !ispod { s } else { o }
    }
    fn puta(&self, a: &B, b: &B) -> B {
        self.mont(&self.mont(a, &self.r2), b)
    }
    /// Mali Fermaov stav: a^(m-2)
    fn obrnuto(&self, a: &B) -> B {
        let e = oduzmi(&self.m, &[2, 0, 0, 0]).0;
        (0..256).rev().fold(JEDAN, |o, i| {
            let o = self.puta(&o, &o);
            if e[i / 64] >> (i % 64) & 1 == 1 { self.puta(&o, a) } else { o }
        })
    }
}
type Tacka = Option<(B, B)>;
fn zbir(f: &Polje, a: Tacka, b: Tacka) -> Tacka {
    let (Some((x1, y1)), Some((x2, y2))) = (a, b) else { return a.or(b) };
    let l = if x1 != x2 {
        f.puta(&f.minus(&y2, &y1), &f.obrnuto(&f.minus(&x2, &x1)))
    } else if y1 == y2 && y1 != [0; 4] {
        // nagib tangente: (3x^2 - 3) / 2y
        let x = f.minus(&f.puta(&x1, &x1), &JEDAN);
        f.puta(&f.plus(&f.plus(&x, &x), &x), &f.obrnuto(&f.plus(&y1, &y1)))
    } else {
        return None;
    };
    let x = f.minus(&f.minus(&f.puta(&l, &l), &x1), &x2);
    Some((x, f.minus(&f.puta(&l, &f.minus(&x1, &x)), &y1)))
}
fn umnozak(f: &Polje, k: &B, t: Tacka) -> Tacka {
    (0..256).rev().fold(None, |o, i| {
        let o = zbir(f, o, o);
        if k[i / 64] >> (i % 64) & 1 == 1 { zbir(f, o, t) } else { o }
    })
}
fn hmac(kljuc: &[u8; 32], d: &[u8]) -> [u8; 32] {
    let blok = |x: u8| (0..64).map(|i| kljuc.get(i).unwrap_or(&0) ^ x).collect::<Vec<u8>>();
    let unutra = sha256(&[&blok(0x36), d].concat());
    sha256(&[&blok(0x5c)[..], &unutra].concat())
}

// ------------------------------------------------------------ DER zapis
fn der(vrsta: u8, d: &[u8]) -> Vec<u8> {
    let mut o = vec![vrsta];
    match d.len() {
        n @ 0..=127 => o.push(n as u8),
        n @ 128..=255 => o.extend([0x81, n as u8]),
        n => o.extend([0x82, (n >> 8) as u8, n as u8]),
    }
    o.extend(d);
    o
}
fn niz(delovi: &[&[u8]]) -> Vec<u8> {
    der(0x30, &delovi.concat())
}
fn der_broj(d: &[u8]) -> Vec<u8> {
    let i = d.iter().position(|b| *b != 0).unwrap_or(d.len() - 1);
    der(2, &[if d[i] > 127 { &[0u8][..] } else { &[] }, &d[i..]].concat())
}

pub struct Kljuc {
    d: B,
    x: B,
    y: B,
}
impl Kljuc {
    /// Prazno ako broj nije u opsegu; za slucajne bajtove se to prakticno ne desava.
    pub fn iz(d: &[u8; 32]) -> Option<Kljuc> {
        let d = iz_bajtova(d);
        if d == [0; 4] || !oduzmi(&d, &N).1 {
            return None;
        }
        let (x, y) = umnozak(&Polje::novo(P), &d, Some((GX, GY)))?;
        Some(Kljuc { d, x, y })
    }
    /// ECDSA sa SHA-256; slucajni broj se izvodi iz kljuca i poruke (RFC 6979), pa lose slucajne brojeve nema ko da napravi.
    pub fn potpisi(&self, poruka: &[u8]) -> Vec<u8> {
        let n = Polje::novo(N);
        let z = n.plus(&iz_bajtova(&sha256(poruka)), &[0; 4]);
        let ulaz = [u_bajtove(&self.d), u_bajtove(&z)].concat();
        let (mut k, mut v) = ([0u8; 32], [1u8; 32]);
        for i in [0, 1] {
            k = hmac(&k, &[&v[..], &[i], &ulaz].concat());
            v = hmac(&k, &v);
        }
        loop {
            v = hmac(&k, &v);
            let t = iz_bajtova(&v);
            if t != [0; 4] && oduzmi(&t, &N).1 {
                let (x, _) = umnozak(&Polje::novo(P), &t, Some((GX, GY))).unwrap();
                let r = n.plus(&x, &[0; 4]);
                let s = n.puta(&n.obrnuto(&t), &n.plus(&z, &n.puta(&r, &self.d)));
                if r != [0; 4] && s != [0; 4] {
                    return niz(&[&der_broj(&u_bajtove(&r)), &der_broj(&u_bajtove(&s))]);
                }
            }
            k = hmac(&k, &[&v[..], &[0]].concat());
            v = hmac(&k, &v);
        }
    }
    /// SubjectPublicKeyInfo
    pub fn javni(&self) -> Vec<u8> {
        let vrsta = niz(&[&[6, 7, 0x2a, 0x86, 0x48, 0xce, 0x3d, 2, 1], &[6, 8, 0x2a, 0x86, 0x48, 0xce, 0x3d, 3, 1, 7]]);
        niz(&[&vrsta, &der(3, &[&[0, 4][..], &u_bajtove(&self.x), &u_bajtove(&self.y)].concat())])
    }
    /// Samopotpisan sertifikat. Isti kljuc uvek daje isti sertifikat, jer Android bas njega poredi pri nadogradnji.
    pub fn sertifikat(&self) -> Vec<u8> {
        let vrsta = niz(&[&[6, 8, 0x2a, 0x86, 0x48, 0xce, 0x3d, 4, 3, 2]]);
        let ime = niz(&[&der(0x31, &niz(&[&[6, 3, 0x55, 4, 3], &der(0x0c, b"KlikeriS++")]))]);
        let vazi = niz(&[&der(0x17, b"020101000000Z"), &der(0x17, b"491231235959Z")]);
        let javni = self.javni();
        let telo = niz(&[&der_broj(&sha256(&javni)[..8]), &vrsta, &ime, &vazi, &ime, &javni]);
        niz(&[&telo, &vrsta, &der(3, &[&[0][..], &self.potpisi(&telo)].concat())])
    }
}

/// 32 slucajna bajta od operativnog sistema.
pub fn slucajno() -> std::io::Result<[u8; 32]> {
    let mut b = [0; 32];
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(a: *mut std::ffi::c_void, b: *mut u8, n: u32, f: u32) -> i32;
        }
        if unsafe { BCryptGenRandom(std::ptr::null_mut(), b.as_mut_ptr(), 32, 2) } != 0 {
            return Err(std::io::Error::other("nema slucajnih brojeva"));
        }
    }
    #[cfg(not(windows))]
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom")?, &mut b)?;
    Ok(b)
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn h(s: &str) -> Vec<u8> {
        (0..s.len() / 2).map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap()).collect()
    }
    /// Primer iz RFC 6979, A.2.5.
    #[test]
    fn potpis_je_kao_u_standardu() {
        let k = Kljuc::iz(&h("c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721").try_into().unwrap()).unwrap();
        assert_eq!(u_bajtove(&k.x)[..], h("60fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6"));
        assert_eq!(u_bajtove(&k.y)[..], h("7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299"));
        let r = der_broj(&h("efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716"));
        let s = der_broj(&h("f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8"));
        assert_eq!(k.potpisi(b"sample"), niz(&[&r, &s]));
        assert_eq!(k.sertifikat(), k.sertifikat());
    }
    #[test]
    fn tacka_je_na_krivoj_i_red_je_tacan() {
        let f = Polje::novo(P);
        let g = Some((GX, GY));
        let (x, y) = umnozak(&f, &[12345, 678, 9, 1], g).unwrap();
        let desno = f.plus(&f.minus(&f.puta(&f.puta(&x, &x), &x), &f.plus(&f.plus(&x, &x), &x)), &B7);
        assert_eq!(f.puta(&y, &y), desno);
        assert_eq!(umnozak(&f, &N, g), None);
        assert!(Kljuc::iz(&[0; 32]).is_none() && Kljuc::iz(&[255; 32]).is_none());
    }
}
