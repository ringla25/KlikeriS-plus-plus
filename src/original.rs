//! Provera da korisnik ima originalno izdanje igre KlikeriS: disk, folder sa njegovim sadrzajem ili .iso slika.
//! Cuvaju se samo velicine i otisci nekoliko fajlova; iz njih sadrzaj ne moze da se vrati.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// putanja na disku, velicina i prvih 8 bajtova SHA-256
const OTISCI: [(&str, u64, u64); 16] = [
    ("Setup.exe", 4750848, 0xd1c7c7990eb331ec),
    ("KlikeriS/KlikeriS.exe", 2706944, 0x6fce37734de80f22),
    ("KlikeriS/PrenosS.dat", 42214, 0x777af6f9caefaa5f),
    ("KlikeriS/Slike/N1/P01_07.bmp", 15728, 0xeda21be301bc31a1),
    ("KlikeriS/Slike/N1/R06_12.bmp", 7412, 0xe60c6ced8a6f0453),
    ("KlikeriS/Slike/N2/P1_11.bmp", 9296, 0x7e25f9576d894069),
    ("KlikeriS/Slike/N3/06_10_0.bmp", 19028, 0x4655b96e1f114def),
    ("KlikeriS/Slike/N4/P06_13.bmp", 15728, 0xd07a01325c857a4e),
    ("KlikeriS/Slike/N4/S08_08.bmp", 58160, 0x24d2c61dc2f3c1da),
    ("KlikeriS/Slike/Okruz/SA00111.bmp", 19096, 0xe18c813583636fee),
    ("KlikeriS/Zvuk/N1/P04_06.wav", 262262, 0xa6403a31f5cf7f45),
    ("KlikeriS/Zvuk/N3/A01_07.wav", 120182, 0xa866a863e327e1c0),
    ("KlikeriS/Zvuk/N3/A07_06.wav", 170614, 0x81e7c5eedd5ad57c),
    ("KlikeriS/Zvuk/N4/P06_02.wav", 79606, 0x04fdcdad1cc53be0),
    ("KlikeriS/Anima/K033_3.avi", 244040, 0x903f21468c95f5f1),
    ("KlikeriS/Anima/K093_3.avi", 593368, 0x8a7f590f4fe2b5b5),
];
/// Izgreban disk ili malo drugacije stampano izdanje i dalje prolaze, a drugi disk ne moze.
const DOVOLJNO: usize = 11;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nalaz {
    Original,
    /// ima fajlova, ali to nije ta igra
    Nije,
    /// nema tog foldera ili fajla, ili ne moze da se cita
    Nema,
}

pub fn sha256(d: &[u8]) -> [u8; 32] {
    // konstante su razlomljeni delovi korena prvih 64 prostih brojeva
    let prosti = (2u64..).filter(|n| (2..*n).take_while(|d| d * d <= *n).all(|d| n % d != 0));
    let koren = |n: u64, tri: bool| -> u32 {
        // celobrojno: najvece x za koje je x^2 (x^3) <= n * 2^64 (2^96), pa donjih 32 bita
        let (mut a, mut b) = (0u128, 1u128 << 36);
        while b - a > 1 {
            let s = (a + b) / 2;
            let manje = if tri { s * s <= ((n as u128) << 96) / s.max(1) } else { s * s <= (n as u128) << 64 };
            if manje { a = s } else { b = s }
        }
        a as u32
    };
    let p: Vec<u64> = prosti.take(64).collect();
    let k: Vec<u32> = p.iter().map(|n| koren(*n, true)).collect();
    let mut h: Vec<u32> = p[..8].iter().map(|n| koren(*n, false)).collect();
    let mut m = d.to_vec();
    m.push(0x80);
    m.resize((m.len() + 8).div_ceil(64) * 64 - 8, 0);
    m.extend((d.len() as u64 * 8).to_be_bytes());
    let mut w = [0u32; 64];
    for b in m.chunks_exact(64) {
        (0..16).for_each(|i| w[i] = u32::from_be_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()));
        for i in 16..64 {
            let (x, y) = (w[i - 15], w[i - 2]);
            let s0 = x.rotate_right(7) ^ x.rotate_right(18) ^ x >> 3;
            let s1 = y.rotate_right(17) ^ y.rotate_right(19) ^ y >> 10;
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v: [u32; 8] = h[..].try_into().unwrap();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let t1 = v[7].wrapping_add(s1).wrapping_add(v[4] & v[5] ^ !v[4] & v[6]).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add(v[0] & v[1] ^ v[0] & v[2] ^ v[1] & v[2]);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        h.iter_mut().zip(v).for_each(|(a, b)| *a = a.wrapping_add(b));
    }
    let mut o = [0; 32];
    o.chunks_exact_mut(4).zip(h).for_each(|(o, h)| o.copy_from_slice(&h.to_be_bytes()));
    o
}

/// Odakle se citaju fajlovi: obican folder ili slika diska.
enum Izvor {
    Folder(PathBuf),
    Slika(Iso),
}
impl Izvor {
    fn citaj(&mut self, put: &str, vel: u64) -> Option<Vec<u8>> {
        match self {
            Izvor::Folder(d) => {
                let f = nadji(d, put)?;
                (f.metadata().ok()?.len() == vel).then(|| std::fs::read(f).ok())?
            }
            Izvor::Slika(i) => i.citaj(put, vel),
        }
    }
    /// Imena i velicine fajlova u folderu, bez podfoldera.
    fn spisak(&mut self, put: &str) -> Option<Vec<(String, u64)>> {
        match self {
            Izvor::Folder(d) => Some(std::fs::read_dir(nadji(d, put)?).ok()?.flatten().filter_map(|f| {
                let m = std::fs::metadata(f.path()).ok()?;
                m.is_file().then(|| (f.file_name().to_string_lossy().into(), m.len()))
            }).collect()),
            Izvor::Slika(i) => i.spisak(put),
        }
    }
    /// Disk, folder, .iso slika ili Setup.exe sa diska.
    fn otvori(put: &Path) -> Option<Izvor> {
        let folder = if put.is_dir() {
            Some(put.to_path_buf())
        } else {
            put.file_name().filter(|n| n.to_string_lossy().to_lowercase().ends_with(".exe")).and(put.parent()).map(Path::to_path_buf)
        };
        match folder {
            // neko ce izabrati i folder KlikeriS na disku, umesto samog diska
            Some(d) if nadji(&d, "KlikeriS").is_none() && nadji(&d, "PrenosS.dat").is_some() => Some(Izvor::Folder(d.parent().map_or(d.clone(), Path::to_path_buf))),
            Some(d) => Some(Izvor::Folder(d)),
            None => Iso::otvori(put).map(Izvor::Slika),
        }
    }
}
/// Putanja bez obzira na velika i mala slova: Linux disk prikazuje imena raznim slovima.
fn nadji(d: &Path, put: &str) -> Option<PathBuf> {
    let mut t = d.to_path_buf();
    for deo in put.split('/') {
        let n = t.join(deo);
        t = if n.exists() { n } else { std::fs::read_dir(&t).ok()?.flatten().find(|f| f.file_name().to_string_lossy().eq_ignore_ascii_case(deo))?.path() };
    }
    Some(t)
}

/// Citanje ISO 9660 (i Joliet) slike, bas onoliko koliko treba da se nadje fajl po putanji.
struct Iso {
    f: File,
    /// velicina sektora i pocetak podataka u njemu; .bin slike imaju 2352 bajta po sektoru
    sektor: (u64, u64),
    koren: (u32, u32),
    joliet: bool,
}
impl Iso {
    fn otvori(put: &Path) -> Option<Iso> {
        let f = File::open(put).ok()?;
        let mut i = Iso { f, sektor: (2048, 0), koren: (0, 0), joliet: false };
        for s in [(2048, 0), (2352, 16), (2352, 24)] {
            i.sektor = s;
            for n in 16..32 {
                let Some(b) = i.sektori(n, 2048) else { break };
                if &b[1..6] != b"CD001" || b[0] == 255 {
                    break;
                }
                let joliet = b[0] == 2 && &b[88..90] == b"%/";
                if b[0] == 1 || joliet {
                    let br = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap());
                    (i.koren, i.joliet) = ((br(158), br(166)), joliet);
                }
            }
            if i.koren.1 > 0 {
                return Some(i);
            }
        }
        None
    }
    fn sektori(&mut self, prvi: u32, vel: u64) -> Option<Vec<u8>> {
        let mut o = vec![0; vel as usize];
        let (s, p) = self.sektor;
        if s == 2048 {
            self.f.seek(SeekFrom::Start(prvi as u64 * s)).ok()?;
            self.f.read_exact(&mut o).ok()?;
        } else {
            for (n, d) in o.chunks_mut(2048).enumerate() {
                self.f.seek(SeekFrom::Start((prvi as u64 + n as u64) * s + p)).ok()?;
                self.f.read_exact(d).ok()?;
            }
        }
        Some(o)
    }
    /// Sve stavke foldera: ime, mesto, velicina i da li je folder.
    fn stavke(&mut self, (prvi, vel): (u32, u32)) -> Option<Vec<(String, u32, u32, bool)>> {
        // ostecena slika ne sme da potrosi svu memoriju
        let d = self.sektori(prvi, vel.min(1 << 22) as u64)?;
        let mut o = vec![];
        let mut i = 0;
        while i + 33 < d.len() {
            let n = d[i] as usize;
            if n == 0 {
                i = (i / 2048 + 1) * 2048;
                continue;
            }
            if n < 34 || i + n > d.len() {
                return None;
            }
            let k = d[i + 32] as usize;
            let z = d.get(i + 33..i + 33 + k)?;
            let t = if self.joliet { String::from_utf16_lossy(&z.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()) } else { String::from_utf8_lossy(z).into() };
            let br = |o: usize| u32::from_le_bytes(d[i + o..i + o + 4].try_into().unwrap());
            o.push((t.split(';').next().unwrap_or("").trim_end_matches('.').into(), br(2), br(10), d[i + 25] & 2 > 0));
            i += n;
        }
        Some(o)
    }
    fn nadji(&mut self, put: &str) -> Option<(u32, u32)> {
        let mut t = self.koren;
        for deo in put.split('/') {
            t = self.stavke(t)?.into_iter().find(|s| s.0.eq_ignore_ascii_case(deo)).map(|s| (s.1, s.2))?;
        }
        Some(t)
    }
    fn spisak(&mut self, put: &str) -> Option<Vec<(String, u64)>> {
        let t = self.nadji(put)?;
        Some(self.stavke(t)?.into_iter().filter(|s| !s.3).map(|s| (s.0, s.2 as u64)).collect())
    }
    fn citaj(&mut self, put: &str, vel: u64) -> Option<Vec<u8>> {
        let t = self.nadji(put)?;
        (t.1 as u64 == vel).then(|| self.sektori(t.0, vel))?
    }
}

/// Proverava disk, folder, .iso sliku ili Setup.exe sa diska.
pub fn proveri(put: &Path) -> Nalaz {
    if std::fs::metadata(put).is_err() {
        return Nalaz::Nema;
    }
    let Some(mut iz) = Izvor::otvori(put) else { return Nalaz::Nije };
    let isto = OTISCI.iter().filter(|(p, v, h)| iz.citaj(p, *v).is_some_and(|d| sha256(&d)[..8] == h.to_be_bytes())).count();
    if isto >= DOVOLJNO { Nalaz::Original } else { Nalaz::Nije }
}

/// Folderi originala koji trebaju igri, sa brojem fajlova na neostecenom disku.
const FOLDERI: [(&str, usize); 12] = [
    ("Slike/N1", 450), ("Slike/N2", 81), ("Slike/N3", 132), ("Slike/N4", 347), ("Slike/N5", 7), ("Slike/Koment", 22), ("Slike/Okruz", 242),
    ("Zvuk/N1", 133), ("Zvuk/N3", 132), ("Zvuk/N4", 100), ("Zvuk/Okruz", 11), ("Anima", 244),
];
/// Prepisuje original u `cilj`, bajt po bajt i bez ikakvih izmena. Imena se pisu velikim slovima, jer ih razni
/// sistemi sa istog diska citaju razlicito. Vraca broj prepisanih fajlova.
pub fn prepisi(put: &Path, cilj: &Path) -> Result<usize, String> {
    let mut iz = Izvor::otvori(put).ok_or("Disk ne može da se otvori.")?;
    let mut n = 0;
    let mut losih = vec![];
    for (f, treba) in FOLDERI {
        let d = cilj.join(f.to_uppercase());
        std::fs::create_dir_all(&d).map_err(|e| format!("Ne mogu da pišem u {}: {e}", d.display()))?;
        let s = iz.spisak(&format!("KlikeriS/{f}")).unwrap_or_default();
        if s.len() < treba {
            losih.push(f.to_string());
        }
        for (ime, vel) in s {
            // ime dolazi sa tudjeg diska, pa ne sme da izvede fajl iz foldera
            if ime.contains(['/', '\\', ':']) || !["BMP", "WAV", "AVI", "DAT"].iter().any(|e| ime.to_uppercase().ends_with(e)) {
                continue;
            }
            match iz.citaj(&format!("KlikeriS/{f}/{ime}"), vel) {
                Some(b) => std::fs::write(d.join(ime.to_uppercase()), b).map_err(|e| format!("Upisivanje nije uspelo: {e}"))?,
                None => losih.push(ime),
            }
            n += 1;
        }
    }
    let exe = OTISCI[1];
    match iz.citaj(exe.0, exe.1) {
        Some(b) => std::fs::write(cilj.join("KLIKERIS.EXE"), b).map_err(|e| format!("Upisivanje nije uspelo: {e}"))?,
        None => losih.push("KlikeriS.exe".into()),
    }
    if let Some(p) = losih.first() {
        return Err(format!("Disk je oštećen: ne može da se pročita {p}{}. Obriši ga mekom krpom ili napravi ISO sliku, pa probaj ponovo.", if losih.len() > 1 { format!(" i još {}", losih.len() - 1) } else { String::new() }));
    }
    Ok(n + 1)
}

/// Diskovi koji su sada u racunaru, bilo da ih je sistem vec otvorio ili ne.
pub fn diskovi() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDriveTypeW(p: *const u16) -> u32;
        }
        ('A'..='Z').map(|s| format!("{s}:\\")).filter(|d| unsafe { GetDriveTypeW(d.encode_utf16().chain([0]).collect::<Vec<_>>().as_ptr()) } == 5).map(PathBuf::from).filter(|d| d.join("KlikeriS").is_dir()).collect()
    }
    #[cfg(not(windows))]
    {
        let u = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()).collect::<Vec<_>>();
        let korisnik = std::env::var("USER").unwrap_or_default();
        let mut o: Vec<PathBuf> = ["/run/media", "/media"].iter().flat_map(|k| u(&Path::new(k).join(&korisnik)).into_iter().chain(u(Path::new(k)))).chain(u(Path::new("/mnt"))).filter(|d| nadji(d, "KlikeriS").is_some()).collect();
        // disk koji jos nije otvoren moze da se procita i direktno iz uredjaja
        o.extend(["/dev/sr0", "/dev/sr1"].iter().map(PathBuf::from).filter(|d| Iso::otvori(d).is_some()));
        o
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn sha256_poznati_primeri() {
        let h = |d: &[u8]| sha256(d).iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(h(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(h(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(h(&[b'a'; 1000]), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }
    /// Pravi disk postoji samo na racunaru na kome se igra pravi: KLIKERI_ORIGINAL=folder:slika.iso
    #[test]
    fn original_prolazi_a_ostalo_ne() {
        assert_eq!(proveri(Path::new("/nema/toga")), Nalaz::Nema);
        assert_eq!(proveri(Path::new(env!("CARGO_MANIFEST_DIR"))), Nalaz::Nije);
        assert_eq!(proveri(&Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")), Nalaz::Nije);
        for p in std::env::var("KLIKERI_ORIGINAL").unwrap_or_default().split(':').filter(|p| !p.is_empty()) {
            assert_eq!(proveri(Path::new(p)), Nalaz::Original, "{p}");
        }
    }
    /// Kopija mora da bude ista bez obzira da li dolazi sa diska, iz foldera ili iz slike.
    #[test]
    fn prepisivanje_je_verno() {
        let imena = |d: &Path| {
            let mut o = vec![];
            let mut red = vec![d.to_path_buf()];
            while let Some(p) = red.pop() {
                for f in std::fs::read_dir(&p).unwrap().flatten().map(|f| f.path()) {
                    if f.is_dir() { red.push(f) } else { o.push((f.strip_prefix(d).unwrap().to_path_buf(), sha256(&std::fs::read(&f).unwrap()))) }
                }
            }
            o.sort();
            o
        };
        let mut prva = None;
        for (i, p) in std::env::var("KLIKERI_ORIGINAL").unwrap_or_default().split(':').filter(|p| !p.is_empty()).enumerate() {
            let d = std::env::temp_dir().join(format!("klikeri-proba-{}-{i}", std::process::id()));
            assert_eq!(prepisi(Path::new(p), &d), Ok(1902), "{p}");
            let s = imena(&d);
            std::fs::remove_dir_all(&d).unwrap();
            assert!(s.len() == 1902 && *prva.get_or_insert(s.clone()) == s, "{p}");
        }
    }
}
