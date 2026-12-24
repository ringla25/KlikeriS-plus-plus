//! Pretvara scenu igre u teksture. Slike su sacuvane trostruko vece od originala i pri ucitavanju se
//! svode tacno na velicinu ekrana, pa se crtaju piksel na piksel i ostaju ostre.
use crate::sdl::*;
use klikeri::igra::{Crtez, Nacin};
use klikeri::png;
use klikeri::video_kodek::Video;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

pub struct Platno {
    dir: PathBuf,
    teksture: HashMap<String, Option<Tekstura>>,
    /// ivice cele slike u pikselima ekrana
    ox: f32,
    oy: f32,
    /// razmera po sirini i visini; razlikuju se samo kod razvucenog prikaza
    kx: f32,
    ky: f32,
    nacin: Nacin,
    okolina: Option<Tekstura>,
    stize: Option<Receiver<Gotova>>,
    video: Option<Video>,
    kadar: usize,
    ekran_v: Option<(Tekstura, bool)>,
}
type Gotova = (String, usize, usize, Vec<u8>);

struct Pismo {
    ime: &'static str,
    em: f32,
    cel: (f32, f32),
}
const MONO: Pismo = Pismo { ime: "FONT_MONO", em: 96.0, cel: (105.0, 124.0) };
const SANS: Pismo = Pismo { ime: "FONT_SANS", em: 72.0, cel: (79.0, 93.0) };
#[rustfmt::skip]
const SANS_KORAK: [u16; 105] = [1280, 1280, 1636, 2563, 2563, 4097, 3074, 880, 1535, 1535, 1793, 2691, 1280, 1535, 1280, 1280, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 1280, 1280, 2691, 2691, 2691, 2563, 4678, 3074, 3074, 3328, 3328, 3074, 2815, 3584, 3328, 1280, 2304, 3074, 2563, 3839, 3328, 3584, 3074, 3584, 3328, 3074, 2815, 3328, 3074, 4349, 3074, 3074, 2815, 1280, 1280, 1280, 2162, 2563, 1535, 2563, 2563, 2304, 2563, 2563, 1280, 2563, 2563, 1024, 1024, 2304, 1024, 3839, 2563, 2563, 2563, 2563, 1535, 2304, 1280, 2563, 2304, 3328, 2304, 2304, 2304, 1539, 1197, 1539, 2691, 2304, 2304, 2304, 2563, 2304, 3328, 3328, 3074, 3328, 2815];
fn znak(c: char) -> usize {
    match c {
        ' '..='~' => c as usize - 32,
        _ => "čćšđžČĆŠĐŽ".chars().position(|x| x == c).map_or('?' as usize - 32, |i| 95 + i),
    }
}

/// Bikubno (Catmull-Rom) smanjivanje sa filterom rasirenim prema odnosu velicina.
/// Radi sa premnozenom providnoscu, inace bi ivice dobile taman rub.
pub fn promeni_velicinu(s: &png::Slika, w: usize, h: usize) -> Vec<u8> {
    let tegovi = |iz: usize, u: usize| -> Vec<(usize, Vec<f32>)> {
        let odnos = iz as f32 / u as f32;
        let r = odnos.max(1.0);
        (0..u)
            .map(|i| {
                let c = (i as f32 + 0.5) * odnos;
                let a = (c - 2.0 * r).floor().max(0.0) as usize;
                let b = ((c + 2.0 * r).ceil() as usize).min(iz);
                let mut t: Vec<f32> = (a..b)
                    .map(|j| {
                        let x = ((j as f32 + 0.5 - c) / r).abs();
                        if x < 1.0 {
                            1.5 * x * x * x - 2.5 * x * x + 1.0
                        } else if x < 2.0 {
                            -0.5 * x * x * x + 2.5 * x * x - 4.0 * x + 2.0
                        } else {
                            0.0
                        }
                    })
                    .collect();
                let z: f32 = t.iter().sum();
                t.iter_mut().for_each(|v| *v /= z);
                (a, t)
            })
            .collect()
    };
    let ulaz: Vec<[f32; 4]> = s
        .px
        .chunks_exact(4)
        .map(|p| {
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
        })
        .collect();
    let (tx, ty) = (tegovi(s.w, w), tegovi(s.h, h));
    let mut m = vec![[0f32; 4]; w * s.h];
    for y in 0..s.h {
        let red = &ulaz[y * s.w..(y + 1) * s.w];
        for (x, (a, t)) in tx.iter().enumerate() {
            let mut z = [0f32; 4];
            for (p, t) in red[*a..].iter().zip(t) {
                (0..4).for_each(|c| z[c] += p[c] * t);
            }
            m[y * w + x] = z;
        }
    }
    let mut o = Vec::with_capacity(w * h * 4);
    let mut red = vec![[0f32; 4]; w];
    for (a, t) in &ty {
        red.fill([0.0; 4]);
        for (j, t) in t.iter().enumerate() {
            let iz = &m[(a + j) * w..(a + j + 1) * w];
            red.iter_mut().zip(iz).for_each(|(z, p)| (0..4).for_each(|c| z[c] += p[c] * t));
        }
        for z in &red {
            let a = z[3].clamp(0.0, 255.0);
            o.extend([0, 1, 2, 3].map(|c| (z[c].clamp(0.0, a) + 0.5) as u8));
        }
    }
    o
}

/// U sirokom rasporedu televizor sa panelom je 15% veci, pa mu i slike treba da budu ostrije.
fn uvecanje(ime: &str, n: Nacin) -> f32 {
    if n != Nacin::Siroko || ime.starts_with("UI_SIROKO") || ime.starts_with("CIFRE") { 1.0 } else { 1.15 }
}
fn pripremi(dir: &Path, ime: &str, (kx, ky): (f32, f32), n: Nacin) -> Option<Gotova> {
    let s = png::ucitaj(&std::fs::read(dir.join(format!("{ime}.png"))).ok()?)?;
    let pismo = ime.starts_with("FONT");
    // slova se crtaju u vise velicina, zato ostaju u punoj rezoluciji
    let u = uvecanje(ime, n) / 3.0;
    let (fx, fy) = if pismo { (1.0, 1.0) } else { (kx * u, ky * u) };
    let (w, h) = (((s.w as f32 * fx).round() as usize).max(1), ((s.h as f32 * fy).round() as usize).max(1));
    let px = promeni_velicinu(&s, w, h);
    Some((ime.into(), w, h, px))
}

impl Platno {
    pub fn novo(podaci: &Path) -> Self {
        Platno { dir: podaci.join("img"), teksture: HashMap::new(), ox: 0.0, oy: 0.0, kx: 0.0, ky: 0.0, nacin: Nacin::Original, okolina: None, stize: None, video: None, kadar: 0, ekran_v: None }
    }
    /// Posle promene velicine prozora ili prikaza sve slike se prave iznova, tacno po meri.
    pub fn prilagodi(&mut self, e: &Ekran, n: Nacin) {
        let (w, h) = e.velicina();
        let (w, h, (pw, ph)) = (w as f32, h as f32, n.platno());
        let k = (w / pw).min(h / ph);
        let (kx, ky) = if n == Nacin::Razvuceno { (w / pw, h / ph) } else { (k, k) };
        self.ox = ((w - pw * kx) / 2.0).round();
        self.oy = ((h - ph * ky) / 2.0).round();
        if (kx, ky, n) == (self.kx, self.ky, self.nacin) {
            return;
        }
        (self.kx, self.ky, self.nacin) = (kx, ky, n);
        self.teksture.clear();
        self.okolina = None;
        self.pripremi_unapred();
    }
    pub fn zaboravi(&mut self) {
        self.kx = 0.0;
        self.ekran_v = None;
    }
    /// Zajednicke slike se pripremaju u pozadini, najvece prve, da kasnije nista ne zastane.
    fn pripremi_unapred(&mut self) {
        let nepotrebna = if self.nacin == Nacin::Siroko { "UI_IMGPOZADINA" } else { "UI_SIROKO" };
        let mut imena: Vec<(u64, String)> = std::fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| {
                let ime = f.file_name().to_string_lossy().trim_end_matches(".png").to_string();
                (["UI_", "OKRUZ_", "KOMENT_", "CIFRE", "FONT_"].iter().any(|p| ime.starts_with(p)) && ime != nepotrebna).then(|| (f.metadata().map_or(0, |m| m.len()), ime))
            })
            .collect();
        imena.sort();
        let red = std::sync::Arc::new(std::sync::Mutex::new(imena));
        let (salje, prima) = channel();
        for _ in 0..4 {
            let (red, salje, dir, k, n) = (red.clone(), salje.clone(), self.dir.clone(), (self.kx, self.ky), self.nacin);
            std::thread::spawn(move || loop {
                let Some((_, ime)) = red.lock().unwrap().pop() else { break };
                if let Some(g) = pripremi(&dir, &ime, k, n) {
                    if salje.send(g).is_err() {
                        break; // velicina se u medjuvremenu opet promenila
                    }
                }
            });
        }
        self.stize = Some(prima);
    }
    fn primi_gotove(&mut self, e: &Ekran, najvise: usize) {
        for _ in 0..najvise {
            let Some(Ok((ime, w, h, px))) = self.stize.as_ref().map(|s| s.try_recv()) else { break };
            self.teksture.entry(ime).or_insert_with(|| e.slika(w, h, &px));
        }
    }
    fn tekstura(&mut self, e: &Ekran, ime: &str) -> Option<&Tekstura> {
        if !self.teksture.contains_key(ime) {
            let t = pripremi(&self.dir, ime, (self.kx, self.ky), self.nacin).and_then(|(_, w, h, px)| e.slika(w, h, &px));
            if t.is_none() {
                eprintln!("nema slike {ime}");
            }
            self.teksture.insert(ime.into(), t);
        }
        self.teksture[ime].as_ref()
    }
    /// Iz delova prozora (0..1) u koordinate igre.
    pub fn u_igru(&self, e: &Ekran, x: f32, y: f32) -> (f32, f32) {
        let (w, h) = e.velicina();
        ((x * w as f32 - self.ox) / self.kx, (y * h as f32 - self.oy) / self.ky)
    }
    fn okvir(&self, x: f32, y: f32, w: f32, h: f32) -> Okvir {
        let (a, b) = ((x * self.kx).round(), (y * self.ky).round());
        Okvir { x: self.ox + a, y: self.oy + b, w: ((x + w) * self.kx).round() - a, h: ((y + h) * self.ky).round() - b }
    }

    // ------------------------------------------------------------ video

    pub fn otvori_snimak(&mut self, podaci: &Path, ime: &str) {
        self.video = std::fs::read(podaci.join(format!("anim/{ime}.klv"))).ok().and_then(Video::otvori);
        self.kadar = 0;
        if self.video.is_none() {
            eprintln!("nema snimka {ime}");
        }
    }
    pub fn stani_snimak(&mut self) {
        self.video = None;
    }
    /// Dekodira do kadra koji odgovara proteklom vremenu.
    fn osvezi_snimak(&mut self, e: &Ekran, proslo: f64) {
        let Some(v) = &mut self.video else { return };
        let treba = ((proslo * v.fps as f64) as usize + 1).min(v.kadrova);
        if self.kadar >= treba {
            return;
        }
        let (w, h) = (v.w, v.h);
        let mut novi = None;
        while self.kadar < treba {
            novi = v.sledeci();
            self.kadar += 1;
            if novi.is_none() {
                self.kadar = usize::MAX;
                break;
            }
            if self.kadar < treba {
                novi = None;
            }
        }
        let Some(k) = novi else { return };
        if self.ekran_v.as_ref().is_none_or(|t| (t.0.w, t.0.h) != (w, h)) {
            self.ekran_v = e.video(w, h).map(|t| (t, false));
        }
        if let Some((t, ima)) = &mut self.ekran_v {
            e.kadar(t, &k.p);
            *ima = true;
        }
    }

    // ------------------------------------------------------------ scena

    pub fn crtaj(&mut self, e: &Ekran, scena: &[Crtez], proslo: f64) {
        self.primi_gotove(e, 3);
        self.osvezi_snimak(e, proslo);
        e.ocisti();
        self.crtaj_okolinu(e, scena.len() > 2);
        for c in scena {
            match c {
                Crtez::Slika(ime, x, y, w, h, deo) => {
                    let (kx, ky) = (self.kx, self.ky);
                    let Some(t) = self.tekstura(e, ime) else { continue };
                    let (tw, th) = (t.w as f32, t.h as f32);
                    let (w, h) = if *w < 0.0 { (tw / kx, th / ky) } else { (*w, *h) };
                    let src = Okvir { x: deo[0] * tw, y: deo[1] * th, w: (deo[2] - deo[0]) * tw, h: (deo[3] - deo[1]) * th };
                    let gde = self.okvir(*x, *y, w, h);
                    if gde.w >= 1.0 && gde.h >= 1.0 {
                        e.crtaj(self.teksture[ime].as_ref().unwrap(), Some(src), gde);
                    }
                }
                Crtez::Boja(b, x, y, w, h) => e.popuni([b[0], b[1], b[2], 255], self.okvir(*x, *y, *w, *h)),
                Crtez::Tekst(s, x, y, v, b, sans, sirina) => self.tekst(e, s, *x, *y, *v, *b, if *sans { &SANS } else { &MONO }, *sirina),
                Crtez::Snimak(x, y, w, h) => {
                    if let Some((t, true)) = &self.ekran_v {
                        // uvodna spica i voditelj imaju razlicite velicine: ne mesaj ih
                        if (t.w > 1000) == (*w > 400.0) {
                            e.crtaj(t, None, self.okvir(*x, *y, *w, *h));
                        }
                    }
                }
                Crtez::Mrak(j) => {
                    let (w, h) = e.velicina();
                    e.popuni([0, 0, 0, (j * 255.0) as u8], Okvir { x: 0.0, y: 0.0, w: w as f32, h: h as f32 });
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn tekst(&mut self, e: &Ekran, s: &str, x: f32, y: f32, v: f32, boja: [u8; 3], p: &Pismo, sirina: f32) {
        let f = v / p.em;
        let korak = |z: usize| if p.em == SANS.em { SANS_KORAK[z] as f32 / 64.0 } else { 3687.0 / 64.0 } * f;
        let ukupno: f32 = s.chars().map(|c| korak(znak(c))).sum();
        let mut x = if sirina > 0.0 { x + (sirina - ukupno) / 2.0 } else { x };
        let (ox, oy, kx, ky) = (self.ox, self.oy, self.kx, self.ky);
        let Some(t) = self.tekstura(e, p.ime) else { return };
        e.oboji(t, boja);
        for c in s.chars() {
            let z = znak(c);
            let deo = Okvir { x: (z % 16) as f32 * p.cel.0, y: (z / 16) as f32 * p.cel.1, w: p.cel.0, h: p.cel.1 };
            let gde = Okvir { x: ox + ((x - 4.0 * f) * kx).round(), y: oy + (y * ky).round(), w: p.cel.0 * f * kx, h: p.cel.1 * f * ky };
            e.crtaj(t, Some(deo), gde);
            x += korak(z);
        }
    }
    /// Sirok ekran: sa strana se nastavlja zamagljena i zatamnjena pozadina igre, kao odsjaj.
    fn crtaj_okolinu(&mut self, e: &Ekran, igra: bool) {
        let (w, h) = e.velicina();
        if !igra || self.ox < 1.0 && self.oy < 1.0 {
            return;
        }
        if self.okolina.is_none() {
            let Some(s) = std::fs::read(self.dir.join(if self.nacin == Nacin::Siroko { "UI_SIROKO.png" } else { "UI_IMGPOZADINA.png" })).ok().and_then(|d| png::ucitaj(&d)) else { return };
            // ogledalski produzetak 3x3, pa vrlo mala slika koju kartica meko razvuce
            let (mw, mh) = (40, 30);
            let mala = promeni_velicinu(&s, mw, mh);
            let mut px = Vec::with_capacity(mw * mh * 36);
            let ogl = |i: usize, n: usize| if i < n { n - 1 - i } else if i < 2 * n { i - n } else { 3 * n - 1 - i };
            for y in 0..3 * mh {
                for x in 0..3 * mw {
                    let (mut z, mut n) = ([0f32; 3], 0.0);
                    for dy in -2i32..=2 {
                        for dx in -2i32..=2 {
                            let (a, b) = ((x as i32 + dx).clamp(0, 3 * mw as i32 - 1) as usize, (y as i32 + dy).clamp(0, 3 * mh as i32 - 1) as usize);
                            let i = (ogl(b, mh) * mw + ogl(a, mw)) * 4;
                            (0..3).for_each(|c| z[c] += mala[i + c] as f32);
                            n += 1.0;
                        }
                    }
                    px.extend(z.map(|v| (v / n * 0.42) as u8));
                    px.push(255);
                }
            }
            self.okolina = e.slika(3 * mw, 3 * mh, &px);
        }
        if let Some(t) = &self.okolina {
            let (pw, ph) = self.nacin.platno();
            let (a, b) = (pw * self.kx, ph * self.ky);
            e.crtaj(t, None, Okvir { x: self.ox - a, y: self.oy - b, w: 3.0 * a, h: 3.0 * b });
            // meka senka uz ivicu slike
            for i in 0..14 {
                let d = (i * 2) as f32;
                let b = [0, 0, 0, (90 - i * 6) as u8];
                if self.ox > d + 2.0 {
                    e.popuni(b, Okvir { x: self.ox - d - 2.0, y: 0.0, w: 2.0, h: h as f32 });
                    e.popuni(b, Okvir { x: w as f32 - self.ox + d, y: 0.0, w: 2.0, h: h as f32 });
                }
                if self.oy > d + 2.0 {
                    e.popuni(b, Okvir { x: 0.0, y: self.oy - d - 2.0, w: w as f32, h: 2.0 });
                    e.popuni(b, Okvir { x: 0.0, y: h as f32 - self.oy + d, w: w as f32, h: 2.0 });
                }
            }
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn smanjivanje_cuva_boju_i_ivice() {
        let s = png::Slika { w: 90, h: 60, px: [200, 100, 50, 255].repeat(90 * 60) };
        for p in promeni_velicinu(&s, 54, 36).chunks(4) {
            assert_eq!(p, [200, 100, 50, 255]);
        }
        // ista velicina = ista slika
        let sum: Vec<u8> = (0..40 * 40).flat_map(|i| [(i * 7) as u8, (i * 13) as u8, (i / 40) as u8, 255]).collect();
        let s = png::Slika { w: 40, h: 40, px: sum.clone() };
        assert_eq!(promeni_velicinu(&s, 40, 40), sum);
        // providno crveno pored neprovidnog belog ne sme da procuri
        let s = png::Slika { w: 30, h: 30, px: (0..900).flat_map(|i| if i % 30 < 15 { [255, 0, 0, 0] } else { [255; 4] }).collect() };
        assert!(promeni_velicinu(&s, 18, 18).chunks(4).all(|p| p[0] == p[1] && p[0] <= p[3]));
    }
}
