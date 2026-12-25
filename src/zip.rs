//! Najmanji deo ZIP formata koji treba igri: spisak, citanje i pisanje bez sazimanja.
use std::io::{self, Read, Seek, SeekFrom, Write};

#[derive(Clone, Debug)]
pub struct Unos {
    pub ime: String,
    /// 0 bez sazimanja, 8 deflate
    pub metod: u16,
    pub crc: u32,
    pub sazeto: u64,
    pub velicina: u64,
    zaglavlje: u64,
}
fn b2(d: &[u8], i: usize) -> usize {
    u16::from_le_bytes([d[i], d[i + 1]]) as usize
}
fn b4(d: &[u8], i: usize) -> u64 {
    u32::from_le_bytes(d[i..i + 4].try_into().unwrap()) as u64
}
/// Svi fajlovi, i mesto na kome pocinje spisak.
pub fn spisak(f: &mut (impl Read + Seek)) -> Option<(Vec<Unos>, u64)> {
    let n = f.seek(SeekFrom::End(0)).ok()?;
    let rep = n.min(65557);
    f.seek(SeekFrom::End(-(rep as i64))).ok()?;
    let mut d = vec![0; rep as usize];
    f.read_exact(&mut d).ok()?;
    let k = (0..=d.len().checked_sub(22)?).rev().find(|i| d[*i..].starts_with(b"PK\x05\x06"))?;
    let (vel, poc) = (b4(&d, k + 12), b4(&d, k + 16));
    if poc + vel > n {
        return None;
    }
    f.seek(SeekFrom::Start(poc)).ok()?;
    let mut s = vec![0; vel as usize];
    f.read_exact(&mut s).ok()?;
    let (mut o, mut i) = (vec![], 0);
    while i + 46 <= s.len() && s[i..].starts_with(b"PK\x01\x02") {
        let (a, b, c) = (b2(&s, i + 28), b2(&s, i + 30), b2(&s, i + 32));
        let ime = String::from_utf8_lossy(s.get(i + 46..i + 46 + a)?).into_owned();
        o.push(Unos { ime, metod: b2(&s, i + 10) as u16, crc: b4(&s, i + 16) as u32, sazeto: b4(&s, i + 20), velicina: b4(&s, i + 24), zaglavlje: b4(&s, i + 42) });
        i += 46 + a + b + c;
    }
    Some((o, poc))
}
/// Gde pocinje sadrzaj fajla.
pub fn mesto(f: &mut (impl Read + Seek), u: &Unos) -> Option<u64> {
    let mut z = [0; 30];
    f.seek(SeekFrom::Start(u.zaglavlje)).ok()?;
    f.read_exact(&mut z).ok()?;
    z.starts_with(b"PK\x03\x04").then(|| u.zaglavlje + 30 + b2(&z, 26) as u64 + b2(&z, 28) as u64)
}
pub fn crc32(d: &[u8]) -> u32 {
    static T: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 == 1 { 0xedb88320 ^ (c >> 1) } else { c >> 1 })));
    !d.iter().fold(!0, |c, b| t[(c as u8 ^ b) as usize] ^ (c >> 8))
}

pub struct Pisac<W: Write> {
    w: W,
    pub na: u64,
    unosi: Vec<Unos>,
}
impl<W: Write> Pisac<W> {
    pub fn novi(w: W) -> Pisac<W> {
        Pisac { w, na: 0, unosi: vec![] }
    }
    fn pisi(&mut self, d: &[u8]) -> io::Result<()> {
        self.na += d.len() as u64;
        self.w.write_all(d)
    }
    /// Zajednicki deo lokalnog i zbirnog zaglavlja. Vreme je uvek 1. 1. 2002, pa isti podaci daju isti paket.
    fn polja(u: &Unos, dopuna: u16) -> Vec<u8> {
        let mut o = vec![20, 0, 0, 8];
        o.extend(u.metod.to_le_bytes());
        o.extend([0, 0, 0x21, 0x2c]);
        [u.crc, u.sazeto as u32, u.velicina as u32].iter().for_each(|v| o.extend(v.to_le_bytes()));
        o.extend((u.ime.len() as u16).to_le_bytes());
        o.extend(dopuna.to_le_bytes());
        o
    }
    /// Sadrzaj pocinje na umnosku od `poravnanje`, da sistem moze da ga mapira pravo iz paketa.
    pub fn dodaj(&mut self, ime: &str, d: &[u8], poravnanje: u64) -> io::Result<()> {
        self.prepisi(&Unos { ime: ime.into(), metod: 0, crc: crc32(d), sazeto: d.len() as u64, velicina: d.len() as u64, zaglavlje: 0 }, d, poravnanje)
    }
    /// Vec spremljen sadrzaj iz drugog paketa.
    pub fn prepisi(&mut self, u: &Unos, d: &[u8], poravnanje: u64) -> io::Result<()> {
        if self.na + d.len() as u64 + (1 << 24) > u32::MAX as u64 {
            return Err(io::Error::other("paket bi bio veci od 4 GB"));
        }
        let u = Unos { zaglavlje: self.na, ..u.clone() };
        let bez = self.na + 30 + u.ime.len() as u64;
        // dopunsko polje ima svoje zaglavlje od 4 bajta, pa je ili prazno ili bar toliko
        let mut fali = (poravnanje - bez % poravnanje) % poravnanje;
        while fali > 0 && fali < 4 {
            fali += poravnanje;
        }
        let mut z = b"PK\x03\x04".to_vec();
        z.extend(Self::polja(&u, fali as u16));
        z.extend(u.ime.as_bytes());
        if fali > 0 {
            z.extend([0x35, 0xd9]);
            z.extend((fali as u16 - 4).to_le_bytes());
            z.resize(z.len() + fali as usize - 4, 0);
        }
        self.pisi(&z)?;
        self.pisi(d)?;
        self.unosi.push(u);
        Ok(())
    }
    /// Zbirni spisak i zavrsetak paketa; upisuju se odvojeno, jer izmedju sadrzaja i spiska dolazi potpis.
    pub fn zavrsi(mut self) -> io::Result<(W, Vec<u8>, Vec<u8>)> {
        self.w.flush()?;
        let mut s = vec![];
        for u in &self.unosi {
            s.extend(b"PK\x01\x02\x14\0");
            s.extend(Self::polja(u, 0));
            s.extend([0; 10]);
            s.extend((u.zaglavlje as u32).to_le_bytes());
            s.extend(u.ime.as_bytes());
        }
        let mut k = b"PK\x05\x06\0\0\0\0".to_vec();
        k.extend((self.unosi.len() as u16).to_le_bytes());
        k.extend((self.unosi.len() as u16).to_le_bytes());
        k.extend((s.len() as u32).to_le_bytes());
        k.extend((self.na as u32).to_le_bytes());
        k.extend([0, 0]);
        Ok((self.w, s, k))
    }
}
