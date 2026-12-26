//! Prozor instalera. Fajlove kopira omotac (skripta u .run fajlu, NSIS na Windowsu), a ovde se samo bira i prikazuje.
//! Dogovaraju se kroz fajlove u zajednickom folderu:
//!   pid      (mi)      prozor radi                      izbor    (mi)      folder u koji treba instalirati
//!   original (mi)      disk ili .iso                   izdanje  (mi)      puna ili original
//!   meri     (omotac)  folder koji raste dok se kopira  gotovo   (omotac)  sve je uspelo
//!   greska   (omotac)  poruka za korisnika              pokreni  (mi)      pokreni igru posle izlaska
use crate::crtanje::Platno;
use crate::sdl::{self, Ulaz};
use klikeri::igra::{Nacin, Taster};
use klikeri::instaler::{Disk, Faza, Instaler, Radnja, Telefon};
use klikeri::original;
use klikeri::png;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc::channel;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Fajl se pojavi tek kad je ceo upisan, da ga druga strana ne procita napola.
fn upisi(d: &Path, ime: &str, s: &str) -> Result<(), String> {
    // NSIS cita UTF-16, pa imena korisnika sa nasim slovima ostaju citava
    let b: Vec<u8> = if cfg!(windows) { [0xfeffu16].into_iter().chain(s.encode_utf16()).flat_map(u16::to_le_bytes).collect() } else { s.as_bytes().to_vec() };
    let t = d.join(format!("{ime}.novo"));
    std::fs::write(&t, b).and_then(|_| std::fs::rename(&t, d.join(ime))).map_err(|e| e.to_string())
}
fn citaj(f: PathBuf) -> Option<String> {
    let b = std::fs::read(f).ok()?;
    let s = match b.strip_prefix(&[0xff, 0xfe]) {
        Some(b) => String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        None => String::from_utf8_lossy(&b).into(),
    };
    Some(s.trim().into())
}
fn velicina(d: &Path) -> u64 {
    std::fs::read_dir(d).into_iter().flatten().flatten().map(|f| match f.metadata() {
        Ok(m) if m.is_dir() => velicina(&f.path()),
        Ok(m) => m.len(),
        _ => 0,
    }).sum()
}
/// Zasto igra ne moze u taj folder, ako ne moze.
fn proveri_folder(d: &str) -> Option<String> {
    let p = Path::new(d);
    if !p.is_absolute() {
        return Some("Upiši celu putanju do foldera ili klikni PUTANJA.".into());
    }
    if p.exists() && !p.is_dir() {
        return Some("To je fajl, a treba izabrati folder.".into());
    }
    let nas = [".klikeri", "klikeri.exe"].iter().any(|f| p.join(f).exists());
    let prazan = std::fs::read_dir(p).map_or(true, |mut l| l.next().is_none());
    (!nas && !prazan).then(|| "Taj folder nije prazan. Izaberi drugi ili dodaj ime novog foldera.".into())
}

/// Prepisuje original pored programa i upisuje izabrano izdanje.
pub fn prepisi(original: &str, podaci: &Path, izdanje: &str) -> Result<(), String> {
    // putanja oblika E:\ pod navodnicima na Windowsu stize sa navodnikom na kraju
    let original = original.trim().trim_end_matches('"');
    if original::proveri(Path::new(original)) != original::Nalaz::Original {
        return Err("Ovo nije originalno izdanje igre KlikeriS, ili disk ne može da se pročita.".into());
    }
    original::prepisi(Path::new(original), &podaci.join("disk"))?;
    let f = podaci.join("izdanje.txt");
    match izdanje.trim() {
        "original" => std::fs::write(f, "original\n").map_err(|e| e.to_string()),
        "puna" => {
            let _ = std::fs::remove_file(f);
            Ok(())
        }
        _ => Err("Izdanje može biti: puna ili original.".into()),
    }
}
/// Isto, ali po dogovoru iz radnog foldera; gresku prikazuje prozor instalera.
pub fn prepisi_iz(radni: &Path, podaci: &Path) -> Result<(), String> {
    let c = |i: &str| citaj(radni.join(i)).unwrap_or_default();
    prepisi(&c("original"), podaci, &c("izdanje")).inspect_err(|g| _ = upisi(radni, "greska", g))
}

pub fn pokreni(radni: PathBuf, opcije: Vec<String>) -> Result<(), String> {
    let (mut folder, mut mb, mut meni, mut prozor) = (String::new(), 1200u64, String::new(), false);
    let mut a = opcije.into_iter();
    while let Some(o) = a.next() {
        match o.as_str() {
            "--folder" => folder = a.next().unwrap_or_default(),
            "--mb" => mb = a.next().and_then(|m| m.parse().ok()).unwrap_or(mb),
            "--meni" => meni = a.next().unwrap_or_default(),
            "--prozor" => prozor = true,
            _ => return Err(format!("nepoznata opcija instalera {o}")),
        }
    }
    let dir = crate::podaci_instalera().ok_or("Nema slika instalera.")?;
    let mut e = sdl::Ekran::otvori(!prozor, 1200, 900)?;
    if let Some(mut s) = std::fs::read(dir.join("nova/ikona.png")).ok().and_then(|d| png::ucitaj(&d)) {
        e.ikona(s.w, s.h, &mut s.px);
    }
    upisi(&radni, "pid", &std::process::id().to_string())?;
    let mut platno = Platno::novo(std::sync::Arc::new(klikeri::disk::Izvori::otvori(&dir)));
    platno.prilagodi(&e, Nacin::Original, (800.0, 600.0), 1.0, 2);
    let mut i = Instaler::novi(folder, meni);
    let (salji, stize) = channel::<(String, original::Nalaz, bool)>();
    let mut trazi = Instant::now() - Duration::from_secs(9);
    let mut trazi_se = false;
    let (mut pre, mut merenje, mut mis) = (Instant::now(), Instant::now(), (-1.0, -1.0));
    let mut bira_folder = false;
    let izmereno = Arc::new(AtomicU64::new(0));
    let (telefon, od_telefona) = channel::<Result<String, String>>();
    let promila = Arc::new(AtomicU64::new(0));
    loop {
        for u in e.ulazi() {
            match u {
                Ulaz::Zatvori if i.moze_izlaz() => i.radnje.push(Radnja::Izadji),
                Ulaz::Velicina => platno.prilagodi(&e, Nacin::Original, (800.0, 600.0), 1.0, 2),
                Ulaz::IzgubljeneTeksture => {
                    platno.zaboravi();
                    platno.prilagodi(&e, Nacin::Original, (800.0, 600.0), 1.0, 2);
                }
                Ulaz::Mis(x, y) => mis = platno.u_igru(&e, x, y),
                Ulaz::Pritisak(x, y) => {
                    mis = platno.u_igru(&e, x, y);
                    i.pritisak(mis.0, mis.1);
                }
                Ulaz::Otpust(x, y) => {
                    mis = platno.u_igru(&e, x, y);
                    i.otpust(mis.0, mis.1);
                }
                Ulaz::Tekst(s) => i.tekst(&s),
                Ulaz::Fajl(f) if i.faza == Faza::Disk => i.izabran_disk(f),
                Ulaz::Taster(118, true, _, false) => i.tekst(&e.iz_ostave()),
                Ulaz::Taster(8, ..) => i.taster(Taster::Brisi),
                Ulaz::Taster(13 | 1073741912, _, false, false) => i.taster(Taster::Potvrda),
                Ulaz::Taster(1073741906, ..) => i.taster(Taster::Gore),
                Ulaz::Taster(1073741905, ..) => i.taster(Taster::Dole),
                Ulaz::Taster(27, _, _, false) => i.taster(Taster::Izlaz),
                _ => {}
            }
        }
        if let Some(s) = e.izabrano() {
            if !bira_folder && i.faza == Faza::Disk {
                i.izabran_disk(s);
            } else if bira_folder && i.faza == Faza::Folder {
                // u izabranom folderu obicno vec ima necega, pa igra dobija svoj
                i.folder = if proveri_folder(&s).is_none() { s } else { Path::new(&s).join("KlikeriS++").to_string_lossy().into() };
            }
        }
        // ubacen disk se pronalazi sam; sve provere idu u drugoj niti, jer je CD spor
        if i.faza == Faza::Disk && i.disk == Disk::Trazi && !trazi_se && trazi.elapsed() > Duration::from_secs(2) {
            trazi_se = true;
            let s = salji.clone();
            std::thread::spawn(move || {
                let n = original::diskovi().into_iter().find(|d| original::proveri(d) == original::Nalaz::Original);
                let _ = s.send(match n {
                    Some(d) => (d.to_string_lossy().into(), original::Nalaz::Original, true),
                    None => (String::new(), original::Nalaz::Nema, true),
                });
            });
        }
        while let Ok((put, n, sam)) = stize.try_recv() {
            if sam {
                (trazi_se, trazi) = (false, Instant::now());
            }
            i.disk_proveren(&put, n, sam);
        }
        if let Telefon::Pravi(d) = &mut i.telefon {
            *d = promila.load(Relaxed) as f32 / 1000.0;
            if let Ok(r) = od_telefona.try_recv() {
                i.telefon_gotov(r);
            }
        }
        if i.faza == Faza::Radi && merenje.elapsed() > Duration::from_millis(250) {
            merenje = Instant::now();
            if let Some(g) = citaj(radni.join("greska")) {
                i.neuspeh(g);
            } else if radni.join("gotovo").exists() {
                i.faza = Faza::Kraj;
            } else {
                let v = izmereno.load(Relaxed) as f32 / 1048576.0;
                i.gotovo = i.gotovo.max((v / mb.max(1) as f32).min(0.99));
            }
        }
        for r in std::mem::take(&mut i.radnje) {
            match r {
                Radnja::BirajFolder => {
                    bira_folder = true;
                    e.biraj(true);
                }
                Radnja::BirajDisk => {
                    bira_folder = false;
                    e.biraj(false);
                }
                Radnja::ProveriFolder(d) => i.folder_proveren(proveri_folder(&d)),
                Radnja::ProveriDisk(d) => {
                    let s = salji.clone();
                    std::thread::spawn(move || {
                        let n = original::proveri(Path::new(d.trim()));
                        let _ = s.send((d, n, false));
                    });
                }
                Radnja::Instaliraj => {
                    let r = upisi(&radni, "original", i.original.trim()).and_then(|_| upisi(&radni, "izdanje", if i.remake { "original" } else { "puna" }));
                    if let Err(g) = r.and_then(|_| upisi(&radni, "izbor", i.folder.trim())) {
                        i.neuspeh(g);
                    }
                    // merenje cita spisak svih fajlova, pa odmara devet puta duze nego sto radi da ne bi usporilo kopiranje
                    let (radni, rezerva, izmereno) = (radni.clone(), Path::new(i.folder.trim()).join("novo"), izmereno.clone());
                    std::thread::spawn(move || loop {
                        let t = Instant::now();
                        izmereno.store(velicina(&citaj(radni.join("meri")).map_or_else(|| rezerva.clone(), PathBuf::from)), Relaxed);
                        std::thread::sleep((t.elapsed() * 9).max(Duration::from_millis(300)));
                    });
                }
                Radnja::Telefon => {
                    promila.store(0, Relaxed);
                    let (salji, igra, promila) = (telefon.clone(), PathBuf::from(i.folder.trim()), promila.clone());
                    std::thread::spawn(move || {
                        let r = crate::napravi_apk(&igra, None, |d| _ = promila.fetch_max((d * 1000.0) as u64, Relaxed));
                        let _ = salji.send(r.map(|f| f.to_string_lossy().into()));
                    });
                }
                Radnja::Pokreni | Radnja::Izadji => {
                    if r == Radnja::Pokreni {
                        upisi(&radni, "pokreni", "da")?;
                    }
                    sdl::ugasi();
                    return Ok(());
                }
            }
        }
        i.napred(pre.elapsed().min(Duration::from_millis(250)).as_secs_f32());
        pre = Instant::now();
        e.pokazi_ruku(i.klikabilno(mis.0, mis.1));
        platno.crtaj(&e, &i.scena(), 0.0);
        if !e.prikazi() || pre.elapsed() < Duration::from_millis(3) {
            std::thread::sleep(Duration::from_millis(8));
        }
    }
}
