//! KlikeriS++: prozor, ulaz i glavna petlja.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod crtanje;
mod sdl;
mod zvuk;

use klikeri::igraonica::OPISI;
use klikeri::liste::{Liste, Upis};
use klikeri::igra::{Dogadjaj, Igra, Istorija, Katalog, Nacin, Taster};
use klikeri::disk::Izvori;
use klikeri::skladiste::Skladiste;
use klikeri::png;
use sdl::Ulaz;
mod ekran_instalera;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use zvuk::Kanal;

const POMOC: &str = "\
KlikeriS++ - nova verzija kviza Upotrebi klikere

  klikeri [opcije]
    --prozor         pokreni u prozoru (inace ceo ekran)
    --velicina SxV   velicina prozora, npr. 1280x720
    --prikaz NACIN   original   slika 4:3 kao u staroj igri
                     razvuceno  ista slika preko celog sirokog ekrana
                     siroko     novi raspored, crtan za 16:9
                     (igra pamti poslednji izbor)
    --bez-uvoda      preskoci uvodne spice
    --podaci DIR     folder sa podacima igre, ili .apk napravljen opcijom --apk
    --cuvanje DIR    folder za rezultate i podesavanja
    --dodir          veca polja i tastatura na ekranu, za ekrane na dodir
    --tv             upravljanje daljinskim upravljacem (Android TV)
    --apk [FAJL]     od ove, instalirane igre pravi paket za Android telefon
    --prepisi DISK DATA IZDANJE   prepisuje original sa diska ili iz .iso slike u DATA (izdanje: puna ili original)
    --pomoc          ovaj tekst

U igri: F1 otvara podesavanja, F8 igru za vise igraca, F9 mini igre, F10 menja prikaz, F11 ili Alt+Enter menja ceo ekran
i prozor, F12 snima sliku ekrana, Esc izlazi. Tab preskace pricu, ako je to ukljuceno u podesavanjima.
Slagalica: strelice ili W A S D. Pitanja da/ne: D ili Y za da, N ili X za ne.
";

fn podaci(zadato: Option<PathBuf>) -> Option<PathBuf> {
    let pored = std::env::current_exe().ok().and_then(|e| Some(e.canonicalize().ok()?.parent()?.join("data")));
    [zadato, pored, Some(PathBuf::from("data")), Some(PathBuf::from("/usr/share/klikeri"))].into_iter().flatten().find(|d| Skladiste::otvori(d).ima("nova/recepti.txt"))
}
/// Slike instalera stoje pored programa koji omotac privremeno raspakuje.
fn podaci_instalera() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.canonicalize().ok()?.parent()?.join("data")).filter(|d| d.join("nova/img/INST_POCETAK.png").exists())
}
fn dom() -> PathBuf {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map_or_else(|| ".".into(), PathBuf::from)
}
/// Na telefonu rezultati idu u folder koji sistem odredi, a ne u licni folder korisnika.
static CUVANJE: OnceLock<PathBuf> = OnceLock::new();
fn cuvanje() -> PathBuf {
    if let Some(d) = CUVANJE.get() {
        return d.join("rezultati.txt");
    }
    // na Windowsu je to %APPDATA%, na Linuxu XDG folder
    let kljuc = if cfg!(windows) { "APPDATA" } else { "XDG_DATA_HOME" };
    let koren = std::env::var_os(kljuc).filter(|s| !s.is_empty()).map_or_else(|| dom().join(".local/share"), PathBuf::from);
    koren.join("klikeri/rezultati.txt")
}
fn podesavanja() -> PathBuf {
    cuvanje().with_file_name("podesavanja.txt")
}
fn liste() -> PathBuf {
    cuvanje().with_file_name("liste.txt")
}
/// Podesavanja, po jedan podatak u redu.
fn citaj_podesavanja(igra: &mut Igra, t: &str) {
    for l in t.lines() {
        let d: Vec<&str> = l.split_whitespace().collect();
        match d[..] {
            // rekordi iz verzije 1.2 prelaze u liste, bez imena
            ["mini", i, r] => {
                if let (Some(o), Ok(r)) = (i.parse().ok().and_then(|i: usize| OPISI.get(i)), r.parse()) {
                    if igra.mini.liste.najbolji(o.kljuc).is_none() {
                        igra.mini.liste.upisi(o.kljuc, Upis { ime: String::new(), rezultat: r, dan: igra.mini.dan }, true);
                    }
                }
            }
            [kljuc, v] => igra.op.citaj(kljuc, v),
            _ => {}
        }
    }
}
/// Prvo u privremeni fajl pa preimenuj: nestanak struje ne moze da pokvari rezultate.
fn sacuvaj(f: PathBuf, sadrzaj: String) {
    let t = f.with_extension("novo");
    let dir = match f.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(p) => std::fs::create_dir_all(p),
        None => Ok(()),
    };
    let r = dir.and_then(|_| std::fs::write(&t, sadrzaj)).and_then(|_| std::fs::rename(&t, &f));
    if let Err(e) = r {
        eprintln!("{} nije sacuvan: {e}", f.display());
    }
}

const TELEFON: bool = cfg!(target_os = "android");
const TV: bool = cfg!(feature = "tv");
/// Na Androidu program je biblioteka: SDL-ov Java deo je ucita i pozove ovo umesto main.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn SDL_main(n: std::ffi::c_int, a: *const *const std::ffi::c_char) -> std::ffi::c_int {
    std::panic::set_hook(Box::new(|p| sdl::dnevnik(&p.to_string())));
    let a: Vec<String> = if n > 1 && !a.is_null() {
        (1..n as usize).map(|i| unsafe { std::ffi::CStr::from_ptr(*a.add(i)) }.to_string_lossy().into()).collect()
    } else {
        vec![]
    };
    if let Err(g) = pokreni(a) {
        sdl::dnevnik(&g);
        sdl::poruka(&g);
    }
    0
}
#[cfg_attr(target_os = "android", allow(dead_code))]
fn main() {
    if let Err(g) = pokreni(std::env::args().skip(1).collect()) {
        eprintln!("klikeri: {g}");
        sdl::poruka(&g);
        std::process::exit(1);
    }
}

/// Gde korisnik ocekuje nov fajl: Preuzimanja, pa radna povrsina, pa licni folder.
fn preuzimanja() -> PathBuf {
    let xdg = || Some(PathBuf::from(String::from_utf8(std::process::Command::new("xdg-user-dir").arg("DOWNLOAD").output().ok()?.stdout).ok()?.trim()));
    let xdg = if cfg!(target_os = "linux") { xdg() } else { None };
    xdg.into_iter().chain([dom().join("Downloads"), dom().join("Desktop")]).find(|d| d.is_absolute() && d.is_dir() && *d != dom()).unwrap_or_else(dom)
}
/// Paket za telefon od igre u folderu `igra`; vraca gde je napravljen.
fn napravi_apk(igra: &Path, izlaz: Option<PathBuf>, napredak: impl Fn(f32) + Sync) -> Result<PathBuf, String> {
    let sablon = igra.join("telefon/sablon.apk");
    if !sablon.exists() {
        return Err(format!("Uz ovu igru nema dela za telefon ({}).", sablon.display()));
    }
    let izlaz = izlaz.unwrap_or_else(|| preuzimanja().join(concat!("KlikeriS++-", env!("CARGO_PKG_VERSION"), ".apk")));
    let k = klikeri::apk::kljuc(&cuvanje().with_file_name("kljuc-za-telefon"))?;
    klikeri::apk::napravi(&sablon, &igra.join("data"), &izlaz, &k, napredak).map(|_| izlaz)
}

fn pokreni(a: Vec<String>) -> Result<(), String> {
    let (mut prozor, mut uvod, mut dir, mut vel, mut nacin, mut dodir, mut daljinski) = (false, true, None, (1280, 960), None, TELEFON && !TV, TV);
    let mut a = a.into_iter();
    while let Some(o) = a.next() {
        match o.as_str() {
            "--prozor" => prozor = true,
            "--bez-uvoda" => uvod = false,
            "--prikaz" => nacin = Some(a.next().and_then(|n| Nacin::iz(&n)).ok_or("prikaz moze biti: original, razvuceno ili siroko")?),
            "--podaci" => dir = a.next().map(PathBuf::from),
            "--cuvanje" => _ = a.next().map(|d| CUVANJE.set(d.into())),
            "--dodir" => dodir = true,
            "--tv" => daljinski = true,
            "--apk" => {
                let igra = std::env::current_exe().ok().and_then(|e| Some(e.canonicalize().ok()?.parent()?.to_path_buf())).ok_or("ne znam gde je igra")?;
                match napravi_apk(&igra, a.next().map(PathBuf::from), |_| {}) {
                    Ok(f) => println!("{}", f.display()),
                    Err(g) => {
                        eprintln!("{g}");
                        std::process::exit(1);
                    }
                }
                return Ok(());
            }
            "--velicina" => {
                let v = a.next().and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.parse::<i32>().ok().filter(|v| *v > 0)?, h.parse::<i32>().ok().filter(|v| *v > 0)?))));
                vel = v.ok_or("velicina se pise kao 1280x720")?;
                prozor = true;
            }
            "--instaler" => return ekran_instalera::pokreni(a.next().ok_or("fali folder za dogovor sa instalerom")?.into(), a.collect()),
            "--prepisi" => {
                let mut b = || a.next().ok_or("upotreba: --prepisi DISK_ILI_ISO FOLDER_DATA puna|original");
                // zove se i iz skripti, pa se greska samo ispise, bez prozorcica
                if let Err(g) = ekran_instalera::prepisi(&b()?, std::path::Path::new(&b()?), &b()?) {
                    eprintln!("{g}");
                    std::process::exit(1);
                }
                return Ok(());
            }
            "--prepisi-iz" => std::process::exit(ekran_instalera::prepisi_iz(std::path::Path::new(&a.next().unwrap_or_default()), std::path::Path::new(&a.next().unwrap_or_default())).is_err() as i32),
            "--proveri-original" => std::process::exit((klikeri::original::proveri(std::path::Path::new(a.next().unwrap_or_default().trim_end_matches('"'))) != klikeri::original::Nalaz::Original) as i32),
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
    let iz = Arc::new(Izvori::otvori(&dir));
    let pitanja = iz.pitanja();
    if !iz.ima_disk() || pitanja.len() < 200 {
        return Err("Nedostaju fajlovi sa originalnog diska \"Upotrebi klikere\". Pokreni instaler i ubaci disk ili izaberi njegov ISO.".into());
    }
    let kat = Katalog::ucitaj(&iz);
    let ist = Istorija::citaj(&std::fs::read_to_string(cuvanje()).unwrap_or_default());
    let seme = std::env::var("KLIKERI_SEME").ok().and_then(|s| s.parse().ok()).unwrap_or(sada.as_nanos() as u64);
    let mut igra = Igra::nova(kat, pitanja, ist, sada.as_secs() as i64 / 86400, seme);
    igra.mini.liste = Liste::citaj(&std::fs::read_to_string(liste()).unwrap_or_default());
    igra.mini.dan = (sada.as_secs() / 86400) as u32;
    if TELEFON || daljinski {
        igra.op.prikaz = Nacin::Siroko;
    }
    citaj_podesavanja(&mut igra, &std::fs::read_to_string(podesavanja()).unwrap_or_default());
    igra.dodir = dodir;
    igra.postavi_daljinski(daljinski);
    if let Some(n) = nacin {
        igra.op.prikaz = n;
    }
    igra.op.ceo_ekran = TELEFON || (TV && !prozor) || igra.op.ceo_ekran && !prozor;

    let mut ekran = sdl::Ekran::otvori(igra.op.ceo_ekran, vel.0, vel.1)?;
    if let Some(mut s) = iz.skladiste.citaj("nova/ikona.png").and_then(|d| png::ucitaj(&d)) {
        ekran.ikona(s.w, s.h, &mut s.px);
    }
    let zvuk = zvuk::Zvuk::novi(iz.clone());
    zvuk.jacine(igra.op.jacine);
    // bez zvucne kartice igra radi dalje, samo tiho
    let zvucnik = sdl::Zvucnik::otvori(zvuk.mikser()).map_err(|e| eprintln!("zvuk ne radi: {e}")).ok();
    let mut platno = crtanje::Platno::novo(iz.clone());
    prilagodi(&mut platno, &mut igra, &ekran);
    if dnevnik {
        eprintln!("{} {} {:?}", ekran.opis(), zvucnik.as_ref().map_or("zvuk=nema".into(), |z| z.opis()), ekran.velicina());
    }

    igra.pocni(uvod && igra.op.spice);
    let mut pre = Instant::now();
    let mut mis = (-1.0, -1.0);
    let mut staro = String::new();
    let mut sistemski_unos = false;
    let mut video_ime = false;
    let mut sakrivena_ime = false;
    let mut tastatura_dole = 0.0f32;
    loop {
        for u in ekran.ulazi() {
            match u {
                Ulaz::Zatvori => igra.izadji(),
                Ulaz::Velicina => {
                    if !sistemski_unos {
                        prilagodi(&mut platno, &mut igra, &ekran);
                    }
                    prilagodi_prikaz(&mut platno, &mut igra, &ekran, tastatura_dole);
                    if dnevnik {
                        eprintln!("velicina {:?}", ekran.velicina());
                    }
                }
                Ulaz::IzgubljeneTeksture => {
                    platno.zaboravi();
                    prilagodi(&mut platno, &mut igra, &ekran);
                    prilagodi_prikaz(&mut platno, &mut igra, &ekran, tastatura_dole);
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
                    if TELEFON {
                        // podignut prst nije vise ni nad cim
                        mis = (-1.0, -1.0);
                        igra.mis(-1.0, -1.0);
                    }
                }
                Ulaz::BezFokusa => igra.pauziraj(true),
                Ulaz::Fajl(_) => {}
                Ulaz::Tekst(s) => {
                    for ch in s.chars() {
                        if ch == ' ' {
                            // na Androidu sistemska tastatura salje razmak kroz TextInput umesto kroz taster 32
                            if TELEFON && sistemski_unos {
                                igra.taster(Taster::Razmak);
                            }
                        } else {
                            igra.taster(Taster::Slovo(ch));
                        }
                    }
                }
                Ulaz::Taster(k, ctrl, alt, ponovljen) => match k {
                    1073741892 | 13 if (k != 13 || alt) && !ponovljen => igra.prebaci(1),
                    1073741882 if !ponovljen => igra.podesavanja(!igra.podesava),
                    1073741889 if !ponovljen => igra.drustvo_prozor(!igra.drustvo_otvoreno),
                    1073741890 if !ponovljen => igra.mini_prozor(!igra.mini_otvoren),
                    1073741891 if !ponovljen => igra.prebaci(0),
                    1073741896 if !ponovljen => igra.pauziraj(!igra.pauza),
                    1073741893 if !ponovljen => snimi_ekran(&ekran),
                    1073741885 if alt => igra.izadji(),
                    9 if !alt && !ctrl && !ponovljen => igra.taster(Taster::Preskoci),
                    8 => igra.taster(Taster::Brisi),
                    1073741904 | 1073741903 | 1073741906 | 1073741905 if TELEFON && sistemski_unos && sakrivena_ime => {
                        // korisnik je ranije sakrio Android TV tastaturu pa je opet poziva strelicom
                        sakrivena_ime = false;
                        video_ime = false;
                        ekran.tekst_unos(true, igra.mesto_unosa().map(|p| platno.na_ekran(p)));
                    }
                    13 | 1073741912 | 1073741943 | 1073741982 if TELEFON && sistemski_unos && sakrivena_ime && igra.unos_prazan() => {
                        sakrivena_ime = false;
                        video_ime = false;
                        ekran.tekst_unos(true, igra.mesto_unosa().map(|p| platno.na_ekran(p)));
                    }
                    1073741904 => igra.taster(Taster::Levo),
                    1073741903 => igra.taster(Taster::Desno),
                    1073741906 => igra.taster(Taster::Gore),
                    1073741905 => igra.taster(Taster::Dole),
                    _ if ponovljen || ctrl || alt => {}
                    // 1073741943 = SDLK_SELECT (OK na Android TV daljinskom), 1073741982 = SDLK_RETURN2
                    13 | 1073741912 | 1073741943 | 1073741982 => igra.taster(Taster::Potvrda),
                    // 1073742106 = SDLK_AC_BACK (Nazad na Android/TV daljinskom)
                    27 | 1073742106 => igra.taster(Taster::Izlaz),
                    // 1073741942 = SDLK_MENU, 1073741925 = SDLK_APPLICATION
                    1073741942 | 1073741925 => igra.taster(Taster::Meni),
                    // Play/Pause na daljinskom: preskace pricu ili otvara pauzu/meni
                    1073742086 | 1073742087 | 1073742095 => {
                        if igra.moze_da_preskoci() {
                            igra.taster(Taster::Preskoci);
                        } else if igra.daljinski {
                            igra.taster(Taster::Meni);
                        } else {
                            igra.pauziraj(!igra.pauza);
                        }
                    }
                    // Kanal+ na daljinskom preskace pricu
                    1073742084 => igra.taster(Taster::Preskoci),
                    // cifre sa daljinskog (kad sistemski TextInput nije ukljucen)
                    k @ 48..=57 if TELEFON && !sistemski_unos => igra.taster(Taster::Slovo(char::from(k as u8))),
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
                    platno.otvori_snimak(&s);
                    zvuk.pusti(Kanal::Voditelj, &s);
                }
                Dogadjaj::StaniSnimak => {
                    platno.stani_snimak();
                    zvuk.stani(Kanal::Voditelj);
                }
                Dogadjaj::Sacuvaj => sacuvaj(cuvanje(), igra.ist.pisi()),
                Dogadjaj::Liste => sacuvaj(liste(), igra.mini.liste.pisi()),
                Dogadjaj::Podesavanja => {
                    if ekran.ceo != igra.op.ceo_ekran && !TELEFON {
                        ekran.ceo_ekran(igra.op.ceo_ekran);
                    }
                    zvuk.jacine(igra.op.jacine);
                    prilagodi(&mut platno, &mut igra, &ekran);
                    prilagodi_prikaz(&mut platno, &mut igra, &ekran, tastatura_dole);
                    sacuvaj(podesavanja(), igra.op.pisi());
                }
                Dogadjaj::Pauza(da) => zvuk.pauza(da),
                Dogadjaj::Kraj => {
                    if TELEFON && sistemski_unos {
                        ekran.tekst_unos(false, None);
                    }
                    drop(zvucnik);
                    sdl::ugasi();
                    return Ok(());
                }
            }
        }
        // sistemska Android TV tastatura: otvara/zatvara IME i prilagodjava ceo raspored iznad nje
        let treba_ime = igra.trazi_sistemski_unos();
        if treba_ime != sistemski_unos {
            sistemski_unos = treba_ime;
            video_ime = false;
            sakrivena_ime = false;
            if TELEFON {
                let (ew, eh) = ekran.velicina();
                let oblast = treba_ime.then(|| {
                    let h_vrh = (eh as f32 * 0.58).round();
                    sdl::Okvir { x: ew as f32 * 0.25, y: h_vrh - 56.0, w: ew as f32 * 0.5, h: 48.0 }
                });
                ekran.tekst_unos(treba_ime, oblast);
            }
        }
        if TELEFON && sistemski_unos {
            if ekran.ekran_tastatura_vidljiva() {
                video_ime = true;
                sakrivena_ime = false;
            } else if video_ime {
                sakrivena_ime = true;
            }
        }
        let (ew, eh) = ekran.velicina();
        let cilj_dole = if sistemski_unos && !sakrivena_ime {
            let inset = ekran.bezbedno_dole();
            if inset >= eh as f32 * 0.12 {
                inset
            } else if ew as f32 >= eh as f32 * 2.1 {
                // Android adjustResize je vec smanjio visinu prozora iznad tastature
                0.0
            } else {
                (eh as f32 * 0.42).round()
            }
        } else {
            0.0
        };
        let pre_dole = tastatura_dole;
        if (cilj_dole - tastatura_dole).abs() < 1.0 {
            tastatura_dole = cilj_dole;
        } else {
            let korak = (dt as f32 * 14.0).min(1.0);
            tastatura_dole += (cilj_dole - tastatura_dole) * korak;
        }
        if (tastatura_dole - pre_dole).abs() > 0.01 {
            prilagodi_prikaz(&mut platno, &mut igra, &ekran, tastatura_dole);
        }
        if dnevnik {
            let s = igra.opis();
            if s != staro {
                eprintln!("{:.2} STANJE {s}", igra.t);
                staro = s;
            }
        }
        zvuk.tisina(igra.u_uvodu());
        ekran.pokazi_ruku(igra.klikabilno(mis.0, mis.1));
        platno.crtaj(&ekran, &igra.scena(), igra.t - igra.snimak_od);
        let poceo = Instant::now();
        // skriven prozor ne ceka osvezavanje ekrana, pa ne sme da trosi procesor u prazno
        if !ekran.prikazi() || poceo.elapsed() < Duration::from_micros(200) && pre.elapsed() < Duration::from_millis(3) {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

fn prilagodi(platno: &mut crtanje::Platno, igra: &mut Igra, e: &sdl::Ekran) {
    let (w, h) = e.velicina();
    igra.ekran(w, h);
    platno.prilagodi(e, igra.op.prikaz, igra.platno(), igra.op.grafika);
}

fn prilagodi_prikaz(platno: &mut crtanje::Platno, igra: &mut Igra, e: &sdl::Ekran, dole: f32) {
    let (w, h) = e.velicina();
    let h_vrh = (h as f32 - dole).round().max(160.0) as i32;
    igra.ekran(w, h_vrh);
    platno.postavi_prikaz(e, igra.op.prikaz, igra.platno(), dole);
}

fn snimi_ekran(e: &sdl::Ekran) {
    let d = [dom().join("Pictures"), dom()].into_iter().find(|d| d.is_dir()).unwrap_or_default();
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let f = d.join(format!("klikeri-{t}.bmp"));
    if e.snimi(&f.to_string_lossy()) {
        eprintln!("slika ekrana: {}", f.display());
    }
}
