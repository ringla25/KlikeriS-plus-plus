//! Pravi .apk na korisnikovom racunaru: prazan paket (program bez ijednog podatka) dobija novi sadrzaj i fajlove sa
//! korisnikovog originalnog diska, pa se potpise. Zato se igra za telefon nigde ne preuzima gotova.
use crate::original::sha256;
use crate::potpis::{slucajno, Kljuc};
use crate::skladiste::U_PAKETU;
use crate::zip::{self, Pisac};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};

/// Deo na koji se paket deli za potpis, propisan je formatom.
const DEO: u64 = 1 << 20;
const ECDSA_SHA256: u32 = 0x0201;

fn sa_duzinom(d: &[u8]) -> Vec<u8> {
    [&(d.len() as u32).to_le_bytes()[..], d].concat()
}
/// APK Signature Scheme v2: potpisuje se ceo paket u delovima od 1 MB, a potpis stoji izmedju sadrzaja i spiska.
fn potpis_v2(k: &Kljuc, delovi: Vec<[u8; 32]>) -> Vec<u8> {
    let zbir = sha256(&[&[0x5a][..], &(delovi.len() as u32).to_le_bytes(), &delovi.concat()].concat());
    let vrsta = ECDSA_SHA256.to_le_bytes();
    let podaci = [sa_duzinom(&sa_duzinom(&[&vrsta[..], &sa_duzinom(&zbir)].concat())), sa_duzinom(&sa_duzinom(&k.sertifikat())), sa_duzinom(&[])].concat();
    let potpis = sa_duzinom(&[&vrsta[..], &sa_duzinom(&k.potpisi(&podaci))].concat());
    let potpisnik = [sa_duzinom(&podaci), sa_duzinom(&potpis), sa_duzinom(&k.javni())].concat();
    let v2 = sa_duzinom(&sa_duzinom(&potpisnik));
    let par = [&(v2.len() as u64 + 4).to_le_bytes()[..], &0x7109871au32.to_le_bytes(), &v2].concat();
    let vel = (par.len() as u64 + 24).to_le_bytes();
    [&vel[..], &par, &vel, b"APK Sig Block 42"].concat()
}
fn otisak_dela(d: &[u8]) -> [u8; 32] {
    sha256(&[&[0xa5][..], &(d.len() as u32).to_le_bytes(), d].concat())
}
/// Otisci delova sadrzaja; delovi su nezavisni, pa ih racunaju sva jezgra.
fn otisci(f: &Path, n: u64, napredak: &(impl Fn(f32) + Sync)) -> std::io::Result<Vec<[u8; 32]>> {
    let broj = n.div_ceil(DEO) as usize;
    let (sledeci, gotovo) = (AtomicUsize::new(0), AtomicU64::new(0));
    let radi = || -> std::io::Result<Vec<(usize, [u8; 32])>> {
        let (mut f, mut o, mut b) = (File::open(f)?, vec![], vec![0; DEO as usize]);
        loop {
            let i = sledeci.fetch_add(1, Relaxed);
            if i >= broj {
                return Ok(o);
            }
            let d = &mut b[..DEO.min(n - i as u64 * DEO) as usize];
            f.seek(SeekFrom::Start(i as u64 * DEO))?;
            f.read_exact(d)?;
            o.push((i, otisak_dela(d)));
            napredak((gotovo.fetch_add(1, Relaxed) + 1) as f32 / broj as f32);
        }
    };
    let jezgara = std::thread::available_parallelism().map_or(2, |n| n.get()).min(8);
    let mut o = std::thread::scope(|s| {
        let niti: Vec<_> = (0..jezgara).map(|_| s.spawn(radi)).collect();
        niti.into_iter().map(|n| n.join().unwrap()).collect::<std::io::Result<Vec<_>>>()
    })?.concat();
    o.sort();
    Ok(o.into_iter().map(|x| x.1).collect())
}
fn svi_fajlovi(d: &Path, ime: &str, o: &mut Vec<(String, PathBuf, u64)>) -> std::io::Result<()> {
    for f in fs::read_dir(d)? {
        let f = f?;
        let (m, i) = (fs::metadata(f.path())?, format!("{ime}/{}", f.file_name().to_string_lossy()));
        if m.is_dir() { svi_fajlovi(&f.path(), &i, o)? } else { o.push((i, f.path(), m.len())) }
    }
    Ok(())
}
/// Kljuc ovog racunara; napravi ga prvi put, a posle uvek cita isti, da novija igra na telefonu moze da zameni staru.
pub fn kljuc(f: &Path) -> Result<Kljuc, String> {
    let g = |e: std::io::Error| format!("Ključ za potpis ({}): {e}", f.display());
    if let Ok(b) = fs::read(f) {
        return <&[u8; 32]>::try_from(&b[..]).ok().and_then(Kljuc::iz).ok_or(format!("Ključ za potpis je oštećen: {}. Obriši ga, pa pokušaj ponovo.", f.display()));
    }
    let (b, k) = loop {
        let b = slucajno().map_err(g)?;
        if let Some(k) = Kljuc::iz(&b) {
            break (b, k);
        }
    };
    if let Some(p) = f.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(p).map_err(g)?;
    }
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(f).and_then(|mut f| f.write_all(&b)).map_err(g)?;
    Ok(k)
}

/// `sablon` je prazan paket, `podaci` folder data instalirane igre. Napredak ide od 0 do 1.
pub fn napravi(sablon: &Path, podaci: &Path, izlaz: &Path, k: &Kljuc, napredak: impl Fn(f32) + Sync) -> Result<(), String> {
    if !podaci.join("disk").join(crate::disk::EXE).exists() {
        return Err("Nedostaju fajlovi sa originalnog diska, pa nema od čega da se napravi igra za telefon.".into());
    }
    let novo = izlaz.with_extension("apk.novo");
    let r = slozi(sablon, podaci, &novo, k, &napredak).and_then(|_| fs::rename(&novo, izlaz));
    r.map_err(|e| {
        let _ = fs::remove_file(&novo);
        format!("Igra za telefon nije napravljena ({}): {e}", izlaz.display())
    })
}
fn slozi(sablon: &Path, podaci: &Path, novo: &Path, k: &Kljuc, napredak: &(impl Fn(f32) + Sync)) -> std::io::Result<()> {
    let lose = || std::io::Error::other("oštećen je sablon.apk");
    let mut spisak = vec![];
    // poslednja cetiri postoje samo kod onoga ko je sam napravio poboljsane slike i zvuk
    for d in ["nova", "glas", "disk", "img", "img_ai", "anim", "zvuk"].into_iter().filter(|d| podaci.join(d).is_dir()) {
        svi_fajlovi(&podaci.join(d), d, &mut spisak)?;
    }
    for f in ["izdanje.txt", "pitanja.txt"].into_iter().filter(|f| podaci.join(f).exists()) {
        spisak.push((f.into(), podaci.join(f), 0));
    }
    spisak.sort();
    let ukupno = spisak.iter().map(|s| s.2).sum::<u64>().max(1) as f32;
    let mut p = Pisac::novi(BufWriter::with_capacity(1 << 20, File::create(novo)?));
    let mut s = File::open(sablon)?;
    for u in zip::spisak(&mut s).ok_or_else(lose)?.0 {
        let mut d = vec![0; u.sazeto as usize];
        let m = zip::mesto(&mut s, &u).ok_or_else(lose)?;
        s.seek(SeekFrom::Start(m))?;
        s.read_exact(&mut d)?;
        // biblioteke se mapiraju u memoriju pravo iz paketa, a na novijim telefonima stranica ima 16 KB
        p.prepisi(&u, &d, if u.ime.ends_with(".so") { 16384 } else { 4 })?;
    }
    let mut prosao = 0;
    for (ime, f, n) in &spisak {
        p.dodaj(&format!("{U_PAKETU}{ime}"), &fs::read(f)?, 4)?;
        prosao += n;
        napredak(0.7 * prosao as f32 / ukupno);
    }
    let n = p.na;
    let (w, zbirni, kraj) = p.zavrsi()?;
    let mut f = w.into_inner().map_err(|e| e.into_error())?;
    let mut o = otisci(novo, n, &|d| napredak(0.7 + 0.29 * d))?;
    // za potpis se racuna kao da spisak pocinje tamo gde pocinje potpis, sto je bas `n`
    o.extend(zbirni.chunks(DEO as usize).map(otisak_dela));
    o.push(otisak_dela(&kraj));
    let blok = potpis_v2(k, o);
    let mut kraj = kraj;
    kraj[16..20].copy_from_slice(&((n + blok.len() as u64) as u32).to_le_bytes());
    f.write_all(&[blok, zbirni, kraj].concat())?;
    f.sync_all()?;
    napredak(1.0);
    Ok(())
}

#[cfg(test)]
mod testovi {
    use super::*;
    use crate::skladiste::Skladiste;
    #[test]
    fn paket_se_cita_kao_i_folder() {
        let d = std::env::temp_dir().join(format!("klikeri-apk-{}", std::process::id()));
        for (f, s) in [("disk/KLIKERIS.EXE", vec![7; 3 << 20]), ("disk/SLIKE/N1/A.BMP", vec![1, 2, 3]), ("nova/recepti.txt", b"X 1 1\n".to_vec()), ("izdanje.txt", b"original\n".to_vec())] {
            let f = d.join("data").join(f);
            fs::create_dir_all(f.parent().unwrap()).unwrap();
            fs::write(f, s).unwrap();
        }
        let sablon = d.join("sablon.apk");
        let mut p = Pisac::novi(vec![]);
        p.dodaj("AndroidManifest.xml", b"m", 4).unwrap();
        p.dodaj("lib/arm64-v8a/libmain.so", &[9; 5000], 1).unwrap();
        let (a, b, c) = p.zavrsi().unwrap();
        fs::write(&sablon, [a, b, c].concat()).unwrap();
        let (k, izlaz) = (kljuc(&d.join("k/kljuc")).unwrap(), d.join("igra.apk"));
        assert_eq!(k.javni(), kljuc(&d.join("k/kljuc")).unwrap().javni());
        napravi(&sablon, &d.join("data"), &izlaz, &k, |_| {}).unwrap();
        let mut f = File::open(&izlaz).unwrap();
        for u in zip::spisak(&mut f).unwrap().0 {
            let m = zip::mesto(&mut f, &u).unwrap();
            assert_eq!(m % if u.ime.ends_with(".so") { 16384 } else { 4 }, 0, "{}", u.ime);
        }
        let (a, b) = (Skladiste::otvori(&izlaz), Skladiste::otvori(&d.join("data")));
        for i in ["disk/KLIKERIS.EXE", "disk/SLIKE/N1/A.BMP", "nova/recepti.txt", "izdanje.txt", "nema"] {
            assert!(a.citaj(i) == b.citaj(i) && a.ima(i) == b.ima(i), "{i}");
        }
        assert_eq!(a.pocetak("disk/SLIKE/N1/A.BMP", 2), Some(vec![1, 2]));
        assert_eq!((a.spisak("disk/SLIKE"), a.sa_nastavkom("disk/SLIKE/N1", "BMP")), (vec!["N1".to_string()], vec!["A".to_string()]));
        assert_eq!(a.tekst("izdanje.txt"), "original\n");
        // bez originala nema paketa
        fs::remove_file(d.join("data/disk/KLIKERIS.EXE")).unwrap();
        assert!(napravi(&sablon, &d.join("data"), &izlaz, &k, |_| {}).is_err());
        fs::remove_dir_all(d).unwrap();
    }
}
