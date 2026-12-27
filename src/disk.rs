//! Odakle igra uzima slike, zvuk, snimke i odgovore. Redom gleda:
//! lokalne poboljsane fajlove (`img`, `zvuk`, `anim`), sto postoji samo kod onoga ko ih je sam napravio;
//! novi sadrzaj koji ide uz igru (`nova`); i fajlove prepisane sa originalnog diska (`disk`), netaknute.
//! Bez originalnog diska nema ni kviza: ovde se nigde ne nalazi nijedan originalni piksel ili zvuk.
use crate::audio_kodek;
use crate::ms_video::{self, Avi};
use crate::jpeg;
use crate::png::{self, Slika};
use crate::pravila::{ucitaj_pitanja, Pitanje};
use crate::video_kodek::{Kadar, Video};
use std::collections::HashMap;
use std::path::Path;
use crate::skladiste::Skladiste;

/// Kljuc kojim su u originalu sakriveni odgovori (upisan je u sam KlikeriS.exe).
const KLJUC: &[u8] = b"Copyright @2002. Kvark Media";
pub const EXE: &str = "KLIKERIS.EXE";
/// Slike ugradjene u KlikeriS.exe: ime u igri i mesto BMP zaglavlja u fajlu.
#[rustfmt::skip]
const U_EXE: [(&str, usize); 33] = [
    ("UI_IMGPOZADINA", 0x73ff3), ("UI_ICOPOTVRDI1", 0x1d39a5), ("UI_ICOPOTVRDI2", 0x1d4811), ("UI_ICONAGRADA1", 0x1d573a), ("UI_ICONAGRADA2", 0x1d65a6),
    ("UI_ICOPONOVO1", 0x1d74c5), ("UI_ICOPONOVO2", 0x1d8330), ("UI_ICOKRAJ1", 0x1d9254), ("UI_ICOKRAJ2", 0x1da0bc), ("UI_ICOSPIKOFF", 0x1db0b7),
    ("UI_ICONIVO1", 0x1db4c9), ("UI_ICONIVO3", 0x1e0a61), ("UI_ICONIVO4", 0x1e5ff9), ("UI_ICONIVO5", 0x1eb591), ("UI_ICONIVO2", 0x1f0b29), ("UI_IMGSKALA", 0x1f62a1),
    ("UI_ICOBODOVI1", 0x1fc5a2), ("UI_ICOBODOVI2", 0x1fcf2c), ("UI_ICOBODOVI3", 0x1fd8b6), ("UI_ICOBODOVI4", 0x1fe241), ("UI_ICOBODOVI6", 0x1febcc), ("UI_ICOBODOVI7", 0x1ff557),
    ("UI_ICOBODOVI8", 0x1ffee2), ("UI_ICOBODOVI9", 0x20086d), ("UI_ICOBODOVI10", 0x2011f9), ("UI_ICOBODOVI5", 0x201b84), ("UI_IMGBRPODLOGA", 0x203bf4), ("UI_ICOMAIL", 0x20b391),
    ("UI_IMGABDUGME", 0x21518e), ("UI_ICOABAUT1", 0x2171b1), ("UI_ICOABAUT2", 0x218019), ("UI_CDIMG", 0x219122), ("UI_REGIMG", 0x245b21),
];
/// Plave cifre za bodove: spisak slicica 42x50, cetiri u redu, bez BMP zaglavlja (32 bita, odozdo nagore).
const CIFRE_EXE: (usize, usize, usize) = (0x2726c5 + 54, 168, 200);

pub fn bmp(d: &[u8]) -> Option<Slika> {
    let u16_ = |i: usize| Some(u16::from_le_bytes(d.get(i..i + 2)?.try_into().ok()?) as usize);
    let u32_ = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?));
    if d.get(..2)? != b"BM" || u32_(30)? != 0 {
        return bmp_rle(d);
    }
    let (w, h, bita, poc) = (u32_(18)? as usize, u32_(22)? as i32, u16_(28)?, u32_(10)? as usize);
    let (vis, gore) = (h.unsigned_abs() as usize, h < 0);
    if w == 0 || vis == 0 || w > 8192 || vis > 8192 {
        return None;
    }
    let red = (w * bita).div_ceil(32) * 4;
    let paleta = 14 + u32_(14)? as usize;
    let mut px = Vec::with_capacity(w * vis * 4);
    for y in 0..vis {
        let r = d.get(poc + red * if gore { y } else { vis - 1 - y }..)?;
        for x in 0..w {
            let b = match bita {
                32 => r.get(x * 4..x * 4 + 3)?,
                24 => r.get(x * 3..x * 3 + 3)?,
                1 | 4 | 8 => {
                    let i = (*r.get(x * bita / 8)? >> (8 - bita - x * bita % 8)) as usize & ((1 << bita) - 1);
                    d.get(paleta + i * 4..paleta + i * 4 + 3)?
                }
                _ => return None,
            };
            px.extend([b[2], b[1], b[0], 255]);
        }
    }
    Some(Slika { w, h: vis, px })
}
/// BMP sa RLE8 sazimanjem.
fn bmp_rle(d: &[u8]) -> Option<Slika> {
    let u32_ = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize);
    if d.get(..2)? != b"BM" || u32_(30)? != 1 {
        return None;
    }
    let (w, h, mut i, pal) = (u32_(18)?, u32_(22)?, u32_(10)?, 14 + u32_(14)?);
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return None;
    }
    let mut ix = vec![0u8; w * h];
    let (mut x, mut y) = (0, 0);
    let mut stavi = |x: usize, y: usize, v: u8| if x < w && y < h { ix[(h - 1 - y) * w + x] = v };
    while let (Some(&n), Some(&v)) = (d.get(i), d.get(i + 1)) {
        i += 2;
        match (n, v) {
            (0, 0) => (x, y) = (0, y + 1),
            (0, 1) => break,
            (0, 2) => {
                (x, y) = (x + *d.get(i)? as usize, y + *d.get(i + 1)? as usize);
                i += 2;
            }
            (0, n) => {
                for k in 0..n as usize {
                    stavi(x + k, y, *d.get(i + k)?);
                }
                x += n as usize;
                i += (n as usize + 1) & !1;
            }
            (n, v) => {
                (0..n as usize).for_each(|k| stavi(x + k, y, v));
                x += n as usize;
            }
        }
    }
    let px = ix.iter().flat_map(|c| d.get(pal + *c as usize * 4..pal + *c as usize * 4 + 3).map_or([0, 0, 0, 255], |p| [p[2], p[1], p[0], 255])).collect();
    Some(Slika { w, h, px })
}
fn cifre(exe: &[u8]) -> Option<Slika> {
    let (o, w, h) = CIFRE_EXE;
    let a = exe.get(o..o + w * h * 4)?;
    let mut px = vec![255; 420 * 50 * 4];
    for c in 0..10 {
        for y in 0..50 {
            for x in 0..42 {
                let i = ((h - 1 - (c / 4 * 50 + y)) * w + c % 4 * 42 + x) * 4;
                let j = (y * 420 + c * 42 + x) * 4;
                (0..3).for_each(|k| px[j + k] = a[i + 2 - k]);
            }
        }
    }
    Some(Slika { w: 420, h: 50, px })
}
/// Odgovori iz PitN1.dat, PitN4.dat i PitN5.dat.
fn odgovori(nivo: u8, d: &[u8]) -> Vec<Pitanje> {
    let n = if nivo == 5 { 22 } else { 53 };
    let tekst = |b: &[u8]| b.iter().take_while(|c| **c != 0).map(|c| cp1250(*c)).collect::<String>();
    d.chunks_exact(n)
        .enumerate()
        .filter_map(|(i, r)| {
            let r: Vec<u8> = r.iter().zip(KLJUC.iter().cycle()).map(|(a, b)| a ^ b).collect();
            if nivo == 5 {
                return Some(Pitanje { nivo, kategorija: i as u8 + 1, broj: r[0], komentar: 0, ponudjeni: false, odgovor: tekst(&r[1..]), slovo: String::new() });
            }
            let dva = |i: usize| std::str::from_utf8(&r[i..i + 2]).ok()?.parse().ok();
            Some(Pitanje { nivo, kategorija: dva(0)?, broj: dva(3)?, komentar: r[9], ponudjeni: r[10] != 0, odgovor: tekst(&r[11..32]), slovo: if r[10] == 2 { tekst(&r[32..]) } else { String::new() } })
        })
        .collect()
}
fn cp1250(b: u8) -> char {
    match b {
        0x8a => 'Š',
        0x8e => 'Ž',
        0x9a => 'š',
        0x9e => 'ž',
        0xc6 => 'Ć',
        0xc8 => 'Č',
        0xd0 => 'Đ',
        0xe6 => 'ć',
        0xe8 => 'č',
        0xf0 => 'đ',
        _ => b as char,
    }
}
/// Mikser radi na 48 kHz; originali su na 22050 Hz. Kratak sinc sa Hanovim prozorom ne propusta odjek iznad stare granice.
pub fn na_48k(hz: u32, u: Vec<i16>) -> Vec<i16> {
    if hz == 48000 || hz == 0 || u.is_empty() {
        return u;
    }
    const F: usize = 160;
    const R: i64 = 12;
    let tabela: Vec<[f32; 2 * R as usize]> = (0..=F)
        .map(|f| {
            let f = f as f64 / F as f64;
            let mut t = std::array::from_fn(|k| {
                let x = (k as i64 - R + 1) as f64 - f;
                let s = if x.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) };
                (s * (0.5 + 0.5 * (std::f64::consts::PI * x / (R as f64 + 0.5)).cos()).max(0.0)) as f32
            });
            let z: f32 = t.iter().sum();
            t.iter_mut().for_each(|v| *v /= z);
            t
        })
        .collect();
    let n = (u.len() as u64 * 48000 / hz as u64) as usize;
    (0..n)
        .map(|i| {
            let p = i as f64 * hz as f64 / 48000.0;
            let c = p.floor();
            let t = &tabela[((p - c) * F as f64).round() as usize];
            let c = c as i64 - R + 1;
            let v: f32 = t.iter().enumerate().map(|(k, t)| u.get((c + k as i64) as usize).map_or(0.0, |v| *v as f32 * t)).sum();
            v.round().clamp(-32768.0, 32767.0) as i16
        })
        .collect()
}

pub enum Film {
    Klv(Video),
    /// original sa diska; ivica od nekoliko tacaka je smece iz 2002. i ne prikazuje se
    Avi(Box<ms_video::Snimak>, Kadar, usize),
}
impl Film {
    fn avi(d: Vec<u8>) -> Option<Film> {
        let s = ms_video::Snimak::otvori(d)?;
        let (w, h, ..) = s.mere();
        let r = if w == 160 { 4 } else { 0 };
        Some(Film::Avi(Box::new(s), Kadar::new(w - 2 * r, h - 2 * r), r))
    }
    /// sirina, visina, kadrova u sekundi, broj kadrova
    pub fn mere(&self) -> (usize, usize, f32, usize) {
        match self {
            Film::Klv(v) => (v.w, v.h, v.fps as f32, v.kadrova),
            Film::Avi(s, k, _) => (k.w, k.h, s.mere().2, s.mere().3),
        }
    }
    pub fn sledeci(&mut self) -> Option<&Kadar> {
        match self {
            Film::Klv(v) => v.sledeci(),
            Film::Avi(s, k, r) => {
                let iz = s.sledeci()?;
                for c in 0..3 {
                    let d = if c == 0 { 1 } else { 2 };
                    let (sw, w, h, r) = (iz.w.div_ceil(d), k.w.div_ceil(d), k.h.div_ceil(d), *r / d);
                    for y in 0..h {
                        k.p[c][y * w..(y + 1) * w].copy_from_slice(&iz.p[c][(y + r) * sw + r..(y + r) * sw + r + w]);
                    }
                }
                Some(k)
            }
        }
    }
}

const AI_GLAS: &str = "glas/zvuk";

/// Isecak originala i mesto na novoj slici.
struct Isecak {
    ime: String,
    iz: [f32; 4],
    na: [f32; 4],
}
struct Recept {
    w: usize,
    h: usize,
    /// providnost gotove slike dolazi iz slike IME~M
    maska: bool,
    delovi: Vec<Isecak>,
}
pub struct Izvori {
    pub skladiste: Skladiste,
    exe: Vec<u8>,
    recepti: HashMap<String, Recept>,
    /// samo ono cega je bilo i 2002.
    pub remake: bool,
}
/// Na originalnom disku je sve sto stoji na tabli nacrtano i na tirkiznoj i na narandzastoj podlozi. Za sliku bez
/// podloge vraca ta dva imena i mesto (u delovima slike) na kome se vidi samo podloga.
fn par(ime: &str) -> Option<(String, String, (f32, f32))> {
    if ime == "MREZA" {
        return Some(("OKRUZ_SLAKLI1".into(), "OKRUZ_SLAKLI4".into(), (115.0 / 518.0, 85.0 / 390.0)));
    }
    let (vrsta, s) = ime.split_once('_')?;
    let ab = |sta: &dyn Fn(char) -> String| Some((sta('A'), sta('B'), (0.0, 0.0)));
    match vrsta {
        "KLIK" if s.len() == 1 => ab(&|p| format!("OKRUZ_{p}{s}")),
        "KRST" if s.len() == 1 => ab(&|p| format!("OKRUZ_KRST{p}_{s}")),
        "CIF" if s.len() == 2 && !s.ends_with('0') => ab(&|p| format!("OKRUZ_{p}{}PIT{}", &s[..1], &s[1..])),
        _ => None,
    }
}
/// Skida podlogu: gde se dve slike razlikuju koliko i podloge, tu nema nicega, a gde su iste, crtez je neproziran.
fn izdvoji(mut a: Slika, b: &Slika, (mx, my): (f32, f32)) -> Option<Slika> {
    if (a.w, a.h) != (b.w, b.h) || a.px.len() < 4 {
        return None;
    }
    let m = ((my * a.h as f32) as usize * a.w + (mx * a.w as f32) as usize) * 4;
    let pod = [0, 1, 2].map(|c| (a.px[m + c] as f32, b.px[m + c] as f32));
    let svega: f32 = pod.iter().map(|(x, y)| (x - y) * (x - y)).sum::<f32>().max(1.0);
    for (p, q) in a.px.chunks_exact_mut(4).zip(b.px.chunks_exact(4)) {
        let isto: f32 = (0..3).map(|c| (p[c] as f32 - q[c] as f32) * (pod[c].0 - pod[c].1)).sum::<f32>() / svega;
        let n = (1.0 - isto).clamp(0.0, 1.0);
        for c in 0..3 {
            p[c] = if n < 0.03 { 0 } else { ((p[c] as f32 - (1.0 - n) * pod[c].0) / n).clamp(0.0, 255.0) as u8 };
        }
        p[3] = if n < 0.03 { 0 } else { (n * 255.0).round() as u8 };
    }
    Some(a)
}
/// Najpre celobrojno uvecanje pa isecanje bi mutilo ivice, zato se isecak odmah svodi na meru.
type Menjac = fn(&Slika, usize, usize) -> Vec<u8>;
impl Izvori {
    pub fn otvori(dir: &Path) -> Izvori {
        let s = Skladiste::otvori(dir);
        let mut recepti = HashMap::new();
        let mut sad: Option<String> = None;
        for l in s.tekst("nova/recepti.txt").lines() {
            let p: Vec<&str> = l.split_whitespace().collect();
            let br = |i: usize| p.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
            if l.starts_with(' ') && !p.is_empty() {
                if let Some(r) = sad.as_ref().and_then(|s| recepti.get_mut(s)) {
                    let r: &mut Recept = r;
                    r.delovi.push(Isecak { ime: p[0].into(), iz: [br(1), br(2), br(3), br(4)], na: [br(5), br(6), br(7), br(8)] });
                }
            } else if p.len() >= 3 && !l.starts_with('#') {
                recepti.insert(p[0].into(), Recept { w: br(1) as usize, h: br(2) as usize, maska: p.get(3) == Some(&"maska"), delovi: vec![] });
                sad = Some(p[0].into());
            }
        }
        let remake = s.tekst("izdanje.txt").trim() == "original";
        Izvori { exe: s.citaj(&format!("disk/{EXE}")).unwrap_or_default(), skladiste: s, recepti, remake }
    }
    /// Podaci za testove: data/ pored izvornog koda ili fascikla iz KLIKERI_PODACI.
    #[doc(hidden)]
    pub fn za_probu() -> Izvori {
        let d = std::env::var_os("KLIKERI_PODACI").map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("data"), std::path::PathBuf::from);
        let i = Izvori::otvori(&d);
        assert!(i.ima_disk(), "testovima trebaju fajlovi sa originalnog diska u {}/disk (vidi PROCITAJ.md)", d.display());
        i
    }
    pub fn ima_disk(&self) -> bool {
        !self.exe.is_empty()
    }
    pub fn ima(&self, sloj: &str) -> bool {
        !self.skladiste.spisak(sloj).is_empty()
    }
    /// Slike mini igre iz kviza "Imas li kefalo", po njenoj oznaci; imaju ih samo instalacije u koje su prenete.
    pub fn ima_kefalo(&self, oznaka: u8) -> bool {
        self.skladiste.ima(&format!("img/MI{oznaka:02}_EKRAN.png"))
    }
    fn sa_diska(&self, ime: &str) -> Option<String> {
        let (f, i) = ime.split_once('_')?;
        Some(format!("disk/SLIKE/{f}/{i}.BMP"))
    }
    fn original(&self, ime: &str) -> Option<Slika> {
        if let Some((_, o)) = U_EXE.iter().find(|x| x.0 == ime) {
            return bmp(self.exe.get(*o..)?);
        }
        if ime == "CIFRE" {
            return cifre(&self.exe);
        }
        if let Some(p) = par(ime) {
            return izdvoji(self.original(&p.0)?, &self.original(&p.1)?, p.2);
        }
        bmp(&self.skladiste.citaj(&self.sa_diska(ime)?)?)
    }
    /// Slika uvecana AI modelom: kao PNG, ili kao JPEG u paketu za telefon.
    fn ai(&self, ime: &str) -> Option<Slika> {
        if let Some(p) = par(ime) {
            return izdvoji(self.ai(&p.0)?, &self.ai(&p.1)?, p.2);
        }
        self.png("img_ai", ime).or_else(|| jpeg::ucitaj(&self.skladiste.citaj(&format!("img_ai/{ime}.jpg"))?))
    }
    /// Velicina u trostrukim merama igre, bez otvaranja cele slike.
    pub fn velicina(&self, ime: &str) -> Option<(usize, usize)> {
        if let Some(v) = self.skladiste.pocetak(&format!("img/{ime}.png"), 24).and_then(|z| png::velicina(&z)) {
            return Some(v);
        }
        if let Some(r) = self.recepti.get(ime) {
            return Some((r.w, r.h));
        }
        if let Some(v) = self.skladiste.pocetak(&format!("nova/img/{ime}.png"), 24).and_then(|z| png::velicina(&z)) {
            return Some(v);
        }
        if let Some(v) = self.skladiste.citaj(&format!("nova/img/{ime}.jpg")).and_then(|d| jpeg::velicina(&d)) {
            return Some(v);
        }
        if let Some((_, o)) = U_EXE.iter().find(|x| x.0 == ime) {
            return mere_bmp(self.exe.get(*o..)?);
        }
        if ime == "CIFRE" {
            return Some((1260, 150));
        }
        if let Some(p) = par(ime) {
            return self.velicina(&p.0);
        }
        mere_bmp(&self.skladiste.pocetak(&self.sa_diska(ime)?, 26)?)
    }
    fn png(&self, sloj: &str, ime: &str) -> Option<Slika> {
        png::ucitaj(&self.skladiste.citaj(&format!("{sloj}/{ime}.png"))?)
    }
    /// `g`: 0 original iz 2002, 1 izostreno, 2 uvecano AI modelom. Drugi podatak kaze da je slika iz 2002, u izvornoj velicini.
    pub fn slika(&self, ime: &str, g: u8, menjac: Menjac) -> Option<(Slika, bool)> {
        if let Some(s) = match g {
            0 => self.png("img_org", ime).or_else(|| self.original(ime)),
            2 => self.ai(ime),
            _ => None,
        } {
            return Some((s, g == 0));
        }
        if let Some(s) = self.png("img", ime) {
            return Some((s, false));
        }
        if let Some(r) = self.recepti.get(ime) {
            return self.skuvaj(ime, r, g, menjac).map(|s| (s, false));
        }
        let foto = || jpeg::ucitaj(&self.skladiste.citaj(&format!("nova/img/{ime}.jpg"))?);
        self.png("nova/img", ime).or_else(foto).map(|s| (s, false)).or_else(|| self.original(ime).map(|s| (s, true)))
    }
    fn skuvaj(&self, ime: &str, r: &Recept, g: u8, menjac: Menjac) -> Option<Slika> {
        let mut o = Slika { w: r.w, h: r.h, px: vec![0; r.w * r.h * 4] };
        let mut izvori: HashMap<&str, (Slika, f32)> = HashMap::new();
        for d in &r.delovi {
            if !izvori.contains_key(d.ime.as_str()) {
                let s = if g == 2 { self.ai(&d.ime) } else { None }.or_else(|| self.original(&d.ime))?;
                // u receptu su mere originala, a AI slika je tri puta veca
                let k = self.sirina_originala(&d.ime).map_or(1.0, |w| s.w as f32 / w as f32);
                izvori.insert(&d.ime, (s, k));
            }
            let (s, k) = &izvori[d.ime.as_str()];
            let [x, y, w, h] = d.iz.map(|v| (v.max(0.0) * k) as usize);
            let (w, h) = (w.min(s.w - x.min(s.w)), h.min(s.h - y.min(s.h)));
            let [dx, dy, dw, dh] = d.na;
            if w == 0 || h == 0 || dw < 1.0 || dh < 1.0 {
                continue;
            }
            let deo = Slika { w, h, px: (y..y + h).flat_map(|r| s.px[(r * s.w + x) * 4..(r * s.w + x + w) * 4].iter().copied()).collect() };
            let (nw, nh) = (dw.round() as usize, dh.round() as usize);
            stavi(&mut o, &menjac(&deo, nw, nh), nw, nh, dx.round() as i32, dy.round() as i32);
        }
        if let Some(s) = self.png("nova/img", ime) {
            let px = menjac(&s, r.w, r.h);
            stavi(&mut o, &px, r.w, r.h, 0, 0);
        }
        if r.maska {
            let m = self.png("nova/img", &format!("{ime}~M"))?;
            let m = menjac(&m, r.w, r.h);
            o.px.chunks_exact_mut(4).zip(m.chunks_exact(4)).for_each(|(p, m)| p[3] = m[0]);
        }
        Some(o)
    }
    fn sirina_originala(&self, ime: &str) -> Option<usize> {
        if let Some((_, o)) = U_EXE.iter().find(|x| x.0 == ime) {
            return mere_bmp(self.exe.get(*o..)?).map(|m| m.0 / 3);
        }
        mere_bmp(&self.skladiste.pocetak(&self.sa_diska(ime)?, 26)?).map(|m| m.0 / 3)
    }
    /// Imena svih slika koje igra moze da trazi.
    pub fn spisak(&self) -> Vec<String> {
        let mut s: Vec<String> = U_EXE.iter().filter(|_| self.ima_disk()).map(|x| x.0.to_string()).chain(self.recepti.keys().cloned()).collect();
        for d in ["img", "nova/img"] {
            s.extend(["png", "jpg"].iter().flat_map(|n| self.skladiste.sa_nastavkom(d, n)));
        }
        for ime in self.skladiste.spisak("disk/SLIKE") {
            s.extend(self.skladiste.sa_nastavkom(&format!("disk/SLIKE/{ime}"), "BMP").into_iter().map(|i| format!("{ime}_{i}")));
        }
        if self.ima_disk() {
            s.push("MREZA".into());
            s.extend("RGBYMT".chars().flat_map(|b| [format!("KRST_{b}"), format!("KLIK_{b}")]));
            s.extend((1..=9).flat_map(|n| [format!("CIF_U{n}"), format!("CIF_D{n}")]));
        }
        s.sort();
        s.dedup();
        s.retain(|i| !i.contains('~'));
        s
    }
    /// Slika je postojala i 2002.
    pub fn sa_originala(&self, ime: &str) -> bool {
        if self.ima_disk() {
            U_EXE.iter().any(|x| x.0 == ime) || self.sa_diska(ime).is_some_and(|f| self.skladiste.ima(&f))
        } else {
            self.skladiste.ima(&format!("img_org/{ime}.png"))
        }
    }
    fn wav(&self, ime: &str) -> String {
        match ime.split_once('_') {
            // jedini fajl sa pogresnim imenom na disku
            Some(("N3", "A06_04")) => "disk/ZVUK/N3/06_04.WAV".into(),
            Some((n, i)) => format!("disk/ZVUK/{n}/{i}.WAV"),
            None => format!("disk/ZVUK/OKRUZ/{ime}.WAV"),
        }
    }
    /// Zvuk na 48 kHz, mono.
    pub fn zvuk(&self, ime: &str) -> Option<Vec<i16>> {
        for d in ["zvuk", "nova/zvuk", AI_GLAS] {
            if let Some(x) = self.skladiste.citaj(&format!("{d}/{ime}.kla")).and_then(|d| audio_kodek::dekodiraj(&d)) {
                return Some(na_48k(x.0, x.1));
            }
        }
        if let Some(d) = self.skladiste.citaj(&self.wav(ime)) {
            return ms_video::wav(&d).map(|(hz, u)| na_48k(hz, u));
        }
        Avi::otvori(self.skladiste.citaj(&format!("disk/ANIMA/{ime}.AVI"))?)?.zvuk().map(|(hz, u)| na_48k(hz, u))
    }
    /// Snimci iz verzije 1.1.0 koje cita glas napravljen na racunaru.
    pub fn ai_glas(&self) -> Vec<String> {
        self.skladiste.sa_nastavkom(AI_GLAS, "kla").into_iter().collect()
    }
    /// Ime i trajanje svakog zvuka i snimka.
    pub fn trajanja(&self) -> HashMap<String, f64> {
        let mut o = HashMap::new();
        let poc = |f: &str| self.skladiste.pocetak(f, 4096);
        let u = |z: &[u8], i: usize| z.get(i..i + 4).map_or(0.0, |b| u32::from_le_bytes(b.try_into().unwrap()) as f64);
        for i in self.skladiste.sa_nastavkom("disk/ANIMA", "AVI") {
            if let Some(z) = poc(&format!("disk/ANIMA/{i}.AVI")) {
                // avih: mikrosekundi po kadru i broj kadrova
                if let Some(p) = z.windows(4).position(|w| w == b"avih") {
                    o.insert(i, u(&z, p + 8) * u(&z, p + 24) / 1e6);
                }
            }
        }
        for d in ["N1", "N3", "N4", "OKRUZ"] {
            for i in self.skladiste.sa_nastavkom(&format!("disk/ZVUK/{d}"), "WAV") {
                let f = format!("disk/ZVUK/{d}/{i}.WAV");
                let Some(z) = poc(&f) else { continue };
                if let Some(p) = z.windows(4).position(|w| w == b"data") {
                    let ime = match (d, i.as_str()) {
                        ("OKRUZ", _) => i,
                        ("N3", "06_04") => "N3_A06_04".into(),
                        _ => format!("{d}_{i}"),
                    };
                    o.insert(ime, u(&z, p + 4) / u(&z, 28).max(1.0));
                }
            }
        }
        for d in [AI_GLAS, "nova/zvuk", "zvuk"] {
            for i in self.skladiste.sa_nastavkom(d, "kla") {
                if let Some(z) = poc(&format!("{d}/{i}.kla")).filter(|z| z.len() > 12) {
                    o.insert(i, u(&z, 8) / u(&z, 4).max(1.0));
                }
            }
        }
        o
    }
    pub fn film(&self, ime: &str, g: u8) -> Option<Film> {
        let klv = |d: &str| self.skladiste.citaj(&format!("{d}/{ime}.klv")).and_then(Video::otvori).map(Film::Klv);
        let avi = || Film::avi(self.skladiste.citaj(&format!("disk/ANIMA/{ime}.AVI"))?);
        if g == 0 { klv("anim_org").or_else(avi) } else { None }.or_else(|| klv("anim")).or_else(avi)
    }
    pub fn pitanja(&self) -> Vec<Pitanje> {
        let mut o: Vec<Pitanje> = [(1, "N1"), (4, "N4"), (5, "N5")].iter().flat_map(|(n, d)| odgovori(*n, &self.skladiste.citaj(&format!("disk/SLIKE/{d}/PIT{d}.DAT")).unwrap_or_default())).collect();
        if self.remake && !o.is_empty() {
            o.sort_by_key(|p| (p.nivo, p.kategorija, p.broj));
            return o;
        }
        for f in ["pitanja.txt", "nova/pitanja.txt"] {
            for p in ucitaj_pitanja(&self.skladiste.tekst(f)) {
                if !o.iter().any(|q| (q.nivo, q.kategorija) == (p.nivo, p.kategorija) && (p.nivo == 5 || q.broj == p.broj)) {
                    o.push(p);
                }
            }
        }
        o.sort_by_key(|p| (p.nivo, p.kategorija, p.broj));
        o
    }
}
fn mere_bmp(z: &[u8]) -> Option<(usize, usize)> {
    let u = |i: usize| Some(i32::from_le_bytes(z.get(i..i + 4)?.try_into().ok()?).unsigned_abs() as usize);
    (z.get(..2)? == b"BM").then_some((u(18)? * 3, u(22)? * 3))
}
/// Slaze sliku sa premnozenom providnoscu preko neprovidne ili prazne.
fn stavi(o: &mut Slika, px: &[u8], w: usize, h: usize, x: i32, y: i32) {
    for j in 0..h {
        let yy = y + j as i32;
        if yy < 0 || yy as usize >= o.h {
            continue;
        }
        for i in 0..w {
            let xx = x + i as i32;
            if xx < 0 || xx as usize >= o.w {
                continue;
            }
            let (s, d) = (&px[(j * w + i) * 4..][..4], (yy as usize * o.w + xx as usize) * 4);
            let a = s[3] as u32;
            if a == 0 {
                continue;
            }
            // racuna se sa pravom, ne premnozenom bojom, jer slika kasnije opet ide na promenu velicine
            let da = o.px[d + 3] as u32;
            let na = a * 255 + da * (255 - a);
            for c in 0..3 {
                o.px[d + c] = ((s[c] as u32 * 255 * 255 + o.px[d + c] as u32 * da * (255 - a)) / na).min(255) as u8;
            }
            o.px[d + 3] = (na / 255) as u8;
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn novi_i_stari_sadrzaj_se_slazu() {
        let i = Izvori::otvori(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"));
        if !i.ima_disk() {
            eprintln!("preskoceno: nema data/disk");
            return;
        }
        let mut r = Izvori::otvori(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data"));
        r.remake = true;
        let p = r.pitanja();
        assert_eq!([1, 4, 5].map(|n| p.iter().filter(|p| p.nivo == n).count()), [133, 100, 6]);
        assert!(p.iter().any(|p| p.odgovor == "DAMBO"));
        assert_eq!(p.iter().find(|p| p.nivo == 5 && p.kategorija == 2).map(|p| (p.broj, p.odgovor.as_str())), Some((8, "35")));
        // dva puna para fajlova: BMP sa diska i nasa kopija su ista slika
        for ime in ["UI_IMGPOZADINA", "OKRUZ_POCSTA5", "N1_S01_01", "CIFRE"] {
            let s = i.original(ime).unwrap();
            assert_eq!(i.velicina(ime), Some((s.w * 3, s.h * 3)));
        }
        for (z, traje) in i.trajanja().iter().filter(|z| z.0.starts_with("SFX")).take(4) {
            assert!((i.zvuk(z).unwrap().len() as f64 / 48000.0 - traje).abs() < 0.01, "{z}");
        }
    }
    #[test]
    fn promena_ucestanosti_cuva_ton_i_duzinu() {
        let u: Vec<i16> = (0..22050).map(|i| ((i as f64 * 440.0 * std::f64::consts::TAU / 22050.0).sin() * 20000.0) as i16).collect();
        let o = na_48k(22050, u);
        assert_eq!(o.len(), 48000);
        for (i, v) in o.iter().enumerate().skip(200).take(40000) {
            assert!((*v as f64 - (i as f64 * 440.0 * std::f64::consts::TAU / 48000.0).sin() * 20000.0).abs() < 60.0);
        }
    }
}
