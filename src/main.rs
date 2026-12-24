//! Upotrebi klikere - nativna verzija: prozor, ulaz i glavna petlja.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod crtanje;
mod sdl;
mod zvuk;

use klikeri::igra::{Dogadjaj, Igra, Istorija, Katalog, Nacin, Taster};
use klikeri::{png, pravila};
use sdl::Ulaz;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zvuk::Kanal;

const POMOC: &str = "\
Upotrebi klikere (nativna verzija)

  klikeri [opcije]
    --prozor         pokreni u prozoru (inace ceo ekran)
    --velicina SxV   velicina prozora, npr. 1280x720
    --prikaz NACIN   original   slika 4:3 kao u staroj igri
                     razvuceno  ista slika preko celog sirokog ekrana
                     siroko     novi raspored, crtan za 16:9
                     (igra pamti poslednji izbor)
    --bez-uvoda      preskoci uvodne spice
    --podaci DIR     folder sa podacima igre
    --pomoc          ovaj tekst

U igri: F9 otvara mini igre, F10 menja prikaz, F11 ili Alt+Enter menja ceo ekran i prozor,
F12 snima sliku ekrana, Esc izlazi.
";

fn podaci(zadato: Option<PathBuf>) -> Option<PathBuf> {
    let pored = std::env::current_exe().ok().and_then(|e| Some(e.canonicalize().ok()?.parent()?.join("data")));
    [zadato, pored, Some(PathBuf::from("data")), Some(PathBuf::from("/usr/share/klikeri"))].into_iter().flatten().find(|d| d.join("pitanja.txt").exists())
}
fn dom() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(|| ".".into(), PathBuf::from)
}
fn cuvanje() -> PathBuf {
    // na Windowsu je to %APPDATA%, na Linuxu XDG folder
    let kljuc = if cfg!(windows) { "APPDATA" } else { "XDG_DATA_HOME" };
    let koren = std::env::var_os(kljuc).filter(|s| !s.is_empty()).map_or_else(|| dom().join(".local/share"), PathBuf::from);
    koren.join("klikeri/rezultati.txt")
}
fn podesavanja() -> PathBuf {
    cuvanje().with_file_name("podesavanja.txt")
}
/// Prikaz i rekordi mini igara, po jedan podatak u redu.
fn citaj_podesavanja(igra: &mut Igra, t: &str) {
    for l in t.lines() {
        let d: Vec<&str> = l.split_whitespace().collect();
        match d[..] {
            ["prikaz", n] => igra.nacin = Nacin::iz(n).unwrap_or_default(),
            ["mini", i, r] => {
                if let (Ok(i), Ok(r)) = (i.parse::<usize>(), r.parse()) {
                    if let Some(m) = igra.mini.rekordi.get_mut(i) {
                        *m = r;
                    }
                }
            }
            _ => {}
        }
    }
}
fn pisi_podesavanja(igra: &Igra) -> String {
    let mut s = format!("prikaz {}\n", igra.nacin.ime());
    for (i, r) in igra.mini.rekordi.iter().enumerate().filter(|x| *x.1 > 0) {
        s += &format!("mini {i} {r}\n");
    }
    s
}
/// Prvo u privremeni fajl pa preimenuj: nestanak struje ne moze da pokvari rezultate.
fn sacuvaj(f: PathBuf, sadrzaj: String) {
    let t = f.with_extension("novo");
    let r = std::fs::create_dir_all(f.parent().unwrap()).and_then(|_| std::fs::write(&t, sadrzaj)).and_then(|_| std::fs::rename(&t, &f));
    if let Err(e) = r {
        eprintln!("{} nije sacuvan: {e}", f.display());
    }
}

fn main() {
    if let Err(g) = pokreni() {
        eprintln!("klikeri: {g}");
        sdl::poruka(&g);
        std::process::exit(1);
    }
}

fn pokreni() -> Result<(), String> {
    let (mut ceo, mut uvod, mut dir, mut vel, mut nacin) = (true, true, None, (1280, 960), None);
    let mut a = std::env::args().skip(1);
    while let Some(o) = a.next() {
        match o.as_str() {
            "--prozor" => ceo = false,
            "--bez-uvoda" => uvod = false,
            "--prikaz" => nacin = Some(a.next().and_then(|n| Nacin::iz(&n)).ok_or("prikaz moze biti: original, razvuceno ili siroko")?),
            "--podaci" => dir = a.next().map(PathBuf::from),
            "--velicina" => {
                let v = a.next().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))));
                vel = v.ok_or("velicina se pise kao 1280x720")?;
                ceo = false;
            }
            "--pomoc" | "--help" | "-h" => {
                print!("{POMOC}");
                return Ok(());
            }
            _ => return Err(format!("nepoznata opcija {o}\n\n{POMOC}")),
        }
    }
    let dir = podaci(dir).ok_or("Nisu nadjeni podaci igre (folder data pored programa).")?;
    // KLIKERI_DNEVNIK=1: ispisuje tok igre, sluzi za automatsko testiranje pravog prozora
    let dnevnik = std::env::var_os("KLIKERI_DNEVNIK").is_some();

    let sada = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let pitanja = pravila::ucitaj_pitanja(&std::fs::read_to_string(dir.join("pitanja.txt")).map_err(|e| e.to_string())?);
    let kat = Katalog::ucitaj(&dir).map_err(|e| format!("Podaci igre ne mogu da se procitaju: {e}"))?;
    let ist = Istorija::citaj(&std::fs::read_to_string(cuvanje()).unwrap_or_default());
    let seme = std::env::var("KLIKERI_SEME").ok().and_then(|s| s.parse().ok()).unwrap_or(sada.as_nanos() as u64);
    let mut igra = Igra::nova(kat, pitanja, ist, sada.as_secs() as i64 / 86400, seme);
    citaj_podesavanja(&mut igra, &std::fs::read_to_string(podesavanja()).unwrap_or_default());
    if let Some(n) = nacin {
        igra.nacin = n;
    }

    let mut ekran = sdl::Ekran::otvori(ceo, vel.0, vel.1)?;
    if let Some(mut s) = std::fs::read(dir.join("ikona.png")).ok().and_then(|d| png::ucitaj(&d)) {
        ekran.ikona(s.w, s.h, &mut s.px);
    }
    let zvuk = zvuk::Zvuk::novi(&dir);
    // bez zvucne kartice igra radi dalje, samo tiho
    let zvucnik = sdl::Zvucnik::otvori(zvuk.mikser()).map_err(|e| eprintln!("zvuk ne radi: {e}")).ok();
    let mut platno = crtanje::Platno::novo(&dir);
    platno.prilagodi(&ekran, igra.nacin);
    if dnevnik {
        eprintln!("{} {} {:?}", ekran.opis(), zvucnik.as_ref().map_or("zvuk=nema".into(), |z| z.opis()), ekran.velicina());
    }

    igra.pocni(uvod);
    let mut pre = Instant::now();
    let mut mis = (-1.0, -1.0);
    let mut staro = String::new();
    loop {
        for u in ekran.ulazi() {
            match u {
                Ulaz::Zatvori => igra.izadji(),
                Ulaz::Velicina => {
                    platno.prilagodi(&ekran, igra.nacin);
                    if dnevnik {
                        eprintln!("velicina {:?}", ekran.velicina());
                    }
                }
                Ulaz::IzgubljeneTeksture => {
                    platno.zaboravi();
                    platno.prilagodi(&ekran, igra.nacin);
                }
                Ulaz::MisNapolju => {
                    mis = (-1.0, -1.0);
                    igra.mis(-1.0, -1.0);
                }
                Ulaz::Mis(x, y) => {
                    mis = platno.u_igru(&ekran, x, y);
                    igra.mis(mis.0, mis.1);
                }
                Ulaz::Pritisak(x, y) => {
                    mis = platno.u_igru(&ekran, x, y);
                    igra.pritisak(mis.0, mis.1);
                }
                Ulaz::Otpust(x, y) => {
                    mis = platno.u_igru(&ekran, x, y);
                    igra.otpust(mis.0, mis.1);
                }
                Ulaz::Tekst(s) => s.chars().filter(|c| *c != ' ').for_each(|c| igra.taster(Taster::Slovo(c))),
                Ulaz::Taster(k, ctrl, alt, ponovljen) => match k {
                    1073741892 | 13 if (k != 13 || alt) && !ponovljen => ekran.ceo_ekran(!ekran.ceo),
                    1073741890 if !ponovljen => igra.mini_prozor(!igra.mini_otvoren),
                    1073741891 if !ponovljen => igra.sledeci_prikaz(),
                    1073741893 if !ponovljen => snimi_ekran(&ekran),
                    1073741885 if alt => igra.izadji(),
                    8 => igra.taster(Taster::Brisi),
                    1073741904 => igra.taster(Taster::Levo),
                    1073741903 => igra.taster(Taster::Desno),
                    1073741906 => igra.taster(Taster::Gore),
                    1073741905 => igra.taster(Taster::Dole),
                    _ if ponovljen || ctrl || alt => {}
                    13 | 1073741912 => igra.taster(Taster::Potvrda),
                    27 => igra.taster(Taster::Izlaz),
                    32 => igra.taster(Taster::Razmak),
                    _ => {}
                },
            }
        }
        // posle uspavljivanja racunara vreme u igri ne preskace
        let dt = pre.elapsed().min(Duration::from_millis(250)).as_secs_f64();
        pre = Instant::now();
        igra.napred(dt);
        for d in std::mem::take(&mut igra.dogadjaji) {
            if dnevnik {
                eprintln!("{:.2} {d:?}", igra.t);
            }
            match d {
                Dogadjaj::Efekat(n) => zvuk.efekat(n),
                Dogadjaj::Govor(s) => zvuk.pusti(Kanal::Pitanje, &s),
                Dogadjaj::StaniGovor => zvuk.stani(Kanal::Pitanje),
                Dogadjaj::Najava(s) => zvuk.pusti(Kanal::Najava, &s),
                Dogadjaj::StaniNajavu => zvuk.stani(Kanal::Najava),
                Dogadjaj::Snimak(s) => {
                    platno.otvori_snimak(&dir, &s);
                    zvuk.pusti(Kanal::Voditelj, &s);
                }
                Dogadjaj::StaniSnimak => {
                    platno.stani_snimak();
                    zvuk.stani(Kanal::Voditelj);
                }
                Dogadjaj::Sacuvaj => sacuvaj(cuvanje(), igra.ist.pisi()),
                Dogadjaj::Podesavanja => {
                    platno.prilagodi(&ekran, igra.nacin);
                    sacuvaj(podesavanja(), pisi_podesavanja(&igra));
                }
                Dogadjaj::Pauza(da) => zvuk.pauza(da),
                Dogadjaj::Kraj => {
                    drop(zvucnik);
                    sdl::ugasi();
                    return Ok(());
                }
            }
        }
        if dnevnik {
            let s = igra.opis();
            if s != staro {
                eprintln!("{:.2} STANJE {s}", igra.t);
                staro = s;
            }
        }
        ekran.pokazi_ruku(igra.klikabilno(mis.0, mis.1));
        platno.crtaj(&ekran, &igra.scena(), igra.t - igra.snimak_od);
        let poceo = Instant::now();
        // skriven prozor ne ceka osvezavanje ekrana, pa ne sme da trosi procesor u prazno
        if !ekran.prikazi() || poceo.elapsed() < Duration::from_micros(200) && pre.elapsed() < Duration::from_millis(3) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

fn snimi_ekran(e: &sdl::Ekran) {
    let d = [dom().join("Pictures"), dom()].into_iter().find(|d| d.is_dir()).unwrap_or_default();
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let f = d.join(format!("klikeri-{t}.bmp"));
    if e.snimi(&f.to_string_lossy()) {
        eprintln!("slika ekrana: {}", f.display());
    }
}
