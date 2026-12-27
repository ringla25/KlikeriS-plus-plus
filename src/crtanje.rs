//! Pretvara scenu igre u teksture. Slike su sacuvane trostruko vece od originala i pri ucitavanju se
//! svode tacno na velicinu ekrana, pa se crtaju piksel na piksel i ostaju ostre.
use crate::sdl::*;
use klikeri::boje::Boje;
use klikeri::crt::{self, Crt};
use klikeri::igra::{Crtez, Nacin, Pismo};
use klikeri::slova;
use klikeri::png;
use klikeri::disk::Izvori;
use klikeri::projektor::{Gladan, Obrada, Projektor, Stanje};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

pub struct Platno {
    iz: Arc<Izvori>,
    teksture: HashMap<String, Option<Tekstura>>,
    /// ivice cele slike u pikselima ekrana
    ox: f32,
    oy: f32,
    /// razmera prikaza po sirini i visini (prati i suzenje iznad sistemske TV tastature)
    kx: f32,
    ky: f32,
    /// razmera na kojoj su teksture pripremljene (pun ekran, da tastatura ne cisti kes)
    tex_kx: f32,
    tex_ky: f32,
    /// pikseli na dnu ekrana rezervisani za sistemsku Android TV tastaturu
    dole: f32,
    /// koliko su delovi rasporeda uvecani u odnosu na platno
    uv: f32,
    boje: Boje,
    /// prazna ivica, u delovima ekrana
    rub: f32,
    /// linije i tamne ivice preko cele slike
    preko: Option<(u8, i32, i32, Option<Tekstura>, Option<Tekstura>)>,
    dno: Option<f32>,
    /// velicina zamisljenog platna
    mere: (f32, f32),
    /// 0 original, 1 AI, 2 HD
    grafika: u8,
    /// otvoreni snimak je uvodna spica, a ne voditelj
    spica: bool,
    okolina: Option<Tekstura>,
    stize: Option<Receiver<Gotova>>,
    video: Option<Projektor>,
    gladan: Gladan,
    /// slab uredjaj: stari televizor crta kartica, a ne procesor
    pub brzo: bool,
    /// vrsta starog televizora, da snimak odmah dobije pravo svetlo
    pub crt: u8,
    /// velicina, vrsta, maska, sum i njegova jacina, jacina druge slike
    maska: Option<((i32, i32, u8), Tekstura, Option<(Tekstura, f32)>, f32)>,
    slucajan: u32,
    /// koliko je u proseku trajao racun jedne slike starog televizora
    trajanje: f32,
    ekran_v: Option<(Tekstura, bool)>,
    /// slika starog televizora: racun, tekstura i trenutak poslednjeg crtanja
    staklo: Option<(Crt, Tekstura, Instant)>,
    /// poslednji kadar snimka, ako ga staklo jos nije prikazalo
    sirov: ([Vec<u8>; 3], usize, usize),
    nov_kadar: bool,
}
type Gotova = (String, usize, usize, Vec<u8>);

struct Slova {
    ime: &'static str,
    em: f32,
    cel: (f32, f32),
}
const MONO: Slova = Slova { ime: "FONT_MONO", em: 96.0, cel: (105.0, 124.0) };
const RUKA: Slova = Slova { ime: "FONT_RUKA", em: slova::EM, cel: slova::CELIJA };
const STRIP: Slova = Slova { ime: "FONT_STRIP", em: slova::EM, cel: slova::CELIJA };
const OPT: Slova = Slova { ime: "FONT_OPT", em: slova::EM, cel: slova::CELIJA };
const SANS: Slova = Slova { ime: "FONT_SANS", em: 72.0, cel: (79.0, 93.0) };
#[rustfmt::skip]
const SANS_KORAK: [u16; 105] = [1280, 1280, 1636, 2563, 2563, 4097, 3074, 880, 1535, 1535, 1793, 2691, 1280, 1535, 1280, 1280, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 2563, 1280, 1280, 2691, 2691, 2691, 2563, 4678, 3074, 3074, 3328, 3328, 3074, 2815, 3584, 3328, 1280, 2304, 3074, 2563, 3839, 3328, 3584, 3074, 3584, 3328, 3074, 2815, 3328, 3074, 4349, 3074, 3074, 2815, 1280, 1280, 1280, 2162, 2563, 1535, 2563, 2563, 2304, 2563, 2563, 1280, 2563, 2563, 1024, 1024, 2304, 1024, 3839, 2563, 2563, 2563, 2563, 1535, 2304, 1280, 2563, 2304, 3328, 2304, 2304, 2304, 1539, 1197, 1539, 2691, 2304, 2304, 2304, 2563, 2304, 3328, 3328, 3074, 3328, 2815];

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

/// Kao `promeni_velicinu`, ali vraca obicnu sliku, bez premnozene providnosti.
fn smanji(s: &png::Slika, w: usize, h: usize) -> png::Slika {
    let mut px = promeni_velicinu(s, w, h);
    for p in px.chunks_exact_mut(4).filter(|p| p[3] > 0 && p[3] < 255) {
        let a = p[3] as u32;
        (0..3).for_each(|c| p[c] = (p[c] as u32 * 255 / a).min(255) as u8);
    }
    png::Slika { w, h, px }
}
/// U sirokom rasporedu televizor sa panelom je veci, pa mu i slike treba da budu ostrije: `u` kaze koliko.
fn uvecanje(ime: &str, u: f32) -> f32 {
    let i = |p: &str| ime.starts_with(p);
    if i("UI_SIROKO") || i("UI_DUGO") || i("CIFRE") && u < 1.2 || i("KR_POZ") { 1.0 } else if i("KR_BODOVI") || i("KR_VOD") || i("KR_SAT") { u * 1.4 } else { u }
}
/// Nastavak "@4" u imenu trazi cetiri puta manju sliku, za sitan prikaz cilja.
fn pripremi(iz: &Izvori, boje: &Boje, puno: &str, (kx, ky): (f32, f32), uv: f32, g: u8) -> Option<Gotova> {
    let (ime, manje) = puno.split_once('@').map_or((puno, 1.0), |(i, m)| (i, m.parse().unwrap_or(1.0)));
    let pismo = ime.starts_with("FONT");
    // raspored je uvek isti, ma odakle slika dosla
    let (sw, sh) = iz.velicina(ime)?;
    let (mut s, staro) = iz.slika(ime, g, promeni_velicinu)?;
    // sto nije postojalo 2002. svodi se na tadasnju rezoluciju, da se ne razlikuje od ostalog; tekst ostaje citak
    if g == 0 && !staro && !pismo && !["MINI_V", "MINI_D", "UI_PRESKOCI", "ST_", "KR_POZ", "KR_TRAKA"].iter().any(|p| ime.starts_with(p)) {
        s = smanji(&s, (s.w / 3).max(1), (s.h / 3).max(1));
    }
    // slova se crtaju u vise velicina, zato ostaju u punoj rezoluciji
    let u = uvecanje(ime, uv) / 3.0 / manje;
    let (fx, fy) = if pismo { (1.0, 1.0) } else { (kx * u, ky * u) };
    let (w, h) = (((sw as f32 * fx).round() as usize).max(1), ((sh as f32 * fy).round() as usize).max(1));
    let mut px = promeni_velicinu(&s, w, h);
    if g > 0 && staro && w > s.w {
        izostri(&mut px, w, h);
    }
    if !pismo {
        boje.slika(&mut px);
    }
    Some((puno.into(), w, h, px))
}

/// Uvecani originali dobijaju ostrije ivice. Rezultat ne sme da izadje iz raspona okolnih tacaka, pa nema oreola.
fn izostri(px: &mut [u8], w: usize, h: usize) {
    let st = px.to_vec();
    let r = 2usize;
    for y in 0..h {
        for x in 0..w {
            let okolo = [(x.saturating_sub(r), y), ((x + r).min(w - 1), y), (x, y.saturating_sub(r)), (x, (y + r).min(h - 1))].map(|(a, b)| (b * w + a) * 4);
            let i = (y * w + x) * 4;
            for c in 0..3 {
                let v = okolo.map(|o| st[o + c] as i32);
                let s = st[i + c] as i32;
                let (lo, hi) = (v.iter().min().unwrap().min(&s), v.iter().max().unwrap().max(&s));
                px[i + c] = (s + (s * 4 - v.iter().sum::<i32>()) * 3 / 10).clamp(*lo, *hi) as u8;
            }
        }
    }
}

impl Platno {
    pub fn novo(iz: Arc<Izvori>) -> Self {
        Platno {
            iz,
            teksture: HashMap::new(),
            ox: 0.0,
            oy: 0.0,
            kx: 0.0,
            ky: 0.0,
            tex_kx: 0.0,
            tex_ky: 0.0,
            dole: 0.0,
            uv: 1.0,
            boje: Boje::za(0, 0, 0, 0),
            rub: 0.0,
            preko: None,
            dno: None,
            mere: (800.0, 600.0),
            grafika: 2,
            spica: false,
            okolina: None,
            stize: None,
            video: None,
            gladan: Gladan::default(),
            brzo: false,
            crt: 0,
            maska: None,
            slucajan: 1,
            trajanje: 0.0,
            ekran_v: None,
            staklo: None,
            sirov: Default::default(),
            nov_kadar: false,
        }
    }
    /// Filter i prazna ivica; sve slike se posle toga prave iznova, sa novim bojama.
    pub fn izgled(&mut self, boje: Boje, rub: f32) {
        if boje != self.boje || rub != self.rub {
            (self.boje, self.rub) = (boje, rub);
            self.tex_kx = 0.0;
            self.staklo = None;
        }
    }
    /// Posle promene velicine prozora ili prikaza sve slike se prave iznova, tacno po meri.
    pub fn prilagodi(&mut self, e: &Ekran, n: Nacin, (pw, ph): (f32, f32), uv: f32, g: u8) {
        let (w, h) = e.velicina();
        let (w, h) = (w as f32 * (1.0 - 2.0 * self.rub), h as f32 * (1.0 - 2.0 * self.rub));
        let k = (w / pw).min(h / ph);
        let (tkx, tky) = if n == Nacin::Razvuceno { (w / pw, h / ph) } else { (k, k) };
        if (tkx, tky, uv, g) != (self.tex_kx, self.tex_ky, self.uv, self.grafika) {
            (self.tex_kx, self.tex_ky, self.uv, self.grafika) = (tkx, tky, uv, g);
            self.mere = (pw, ph);
            self.teksture.clear();
            self.okolina = None;
            self.pripremi_unapred();
        }
        self.postavi_prikaz(e, n, (pw, ph), self.dno, self.dole);
    }
    /// Prilagodjava raspored prikaza (npr. iznad sistemske Android TV tastature) bez ponovnog ucitavanja tekstura.
    pub fn postavi_prikaz(&mut self, e: &Ekran, n: Nacin, (pw, ph): (f32, f32), dno: Option<f32>, dole: f32) {
        let (w, h) = e.velicina();
        let (w, h) = (w as f32, h as f32);
        let h_vrh = (h - dole).max(160.0);
        let r = 1.0 - 2.0 * self.rub;
        // na uspravnom ekranu tastatura pokrije dno, a slika se ne smanjuje nego se po potrebi podigne
        let visina = if dno.is_some() { h } else { h_vrh };
        let k = (w * r / pw).min(visina * r / ph);
        let (kx, ky) = if n == Nacin::Razvuceno { (w * r / pw, visina * r / ph) } else { (k, k) };
        self.ox = ((w - pw * kx) / 2.0).round();
        self.oy = ((visina - ph * ky) / 2.0).round();
        if let Some(d) = dno.filter(|_| dole > 1.0) {
            self.oy = self.oy.min((h_vrh - d * ky - 6.0).round());
        }
        self.dno = dno;
        if self.mere != (pw, ph) {
            self.okolina = None;
        }
        (self.kx, self.ky, self.mere, self.dole) = (kx, ky, (pw, ph), dole);
    }
    /// Koordinate igre -> pikseli ekrana (za SDL_SetTextInputArea).
    pub fn na_ekran(&self, (x, y, w, h): (f32, f32, f32, f32)) -> Okvir {
        self.okvir(x, y, w, h)
    }
    fn pozadina(&self) -> &'static str {
        if self.uv > 1.2 { "KR_POZ" } else if self.uv == 1.0 { "UI_IMGPOZADINA" } else if self.mere.0 > 1100.0 { "UI_DUGO" } else { "UI_SIROKO" }
    }
    pub fn zaboravi(&mut self) {
        self.kx = 0.0;
        self.tex_kx = 0.0;
        self.preko = None;
        self.ekran_v = None;
        self.staklo = None;
        self.maska = None;
    }
    /// Zajednicke slike se pripremaju u pozadini, najvece prve, da kasnije nista ne zastane.
    fn pripremi_unapred(&mut self) {
        let potrebna = self.pozadina();
        let mut imena: Vec<(usize, String)> = self
            .iz
            .spisak()
            .into_iter()
            .filter(|ime| ["UI_", "OKRUZ_", "KOMENT_", "CIFRE", "FONT_", "ST_", "KR_"].iter().any(|p| ime.starts_with(p)) && (ime == potrebna || !["UI_IMGPOZADINA", "UI_SIROKO", "UI_DUGO", "KR_POZ"].contains(&ime.as_str())))
            .map(|ime| (self.iz.velicina(&ime).map_or(0, |v| v.0 * v.1), ime))
            .collect();
        imena.sort();
        let red = std::sync::Arc::new(std::sync::Mutex::new(imena));
        let (salje, prima) = channel();
        let niti = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
        for _ in 0..niti {
            let gladan = self.gladan.clone();
            let (red, salje, iz, boje, k, n, g) = (red.clone(), salje.clone(), self.iz.clone(), self.boje, (self.tex_kx, self.tex_ky), self.uv, self.grafika);
            std::thread::spawn(move || loop {
                // snimak ima prednost; ipak, ni slike ne smeju da cekaju doveka
                for _ in 0..40 {
                    if !gladan.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                let Some((_, ime)) = red.lock().unwrap().pop() else { break };
                if let Some(g) = pripremi(&iz, &boje, &ime, k, n, g) {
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
            let t = pripremi(&self.iz, &self.boje, ime, (self.tex_kx, self.tex_ky), self.uv, self.grafika).and_then(|(_, w, h, px)| e.slika(w, h, &px));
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

    pub fn otvori_snimak(&mut self, ime: &str) {
        let (svetlo, zasicenje) = if self.brzo { crt::dodatak(self.crt) } else { (1.0, 1.0) };
        self.video = Some(Projektor::pusti(self.iz.clone(), ime.into(), self.grafika, Obrada { boje: self.boje, svetlo, zasicenje }, self.gladan.clone()));
        let spica = ime.ends_with("INTRO");
        if spica != self.spica {
            self.staklo = None;
        }
        self.spica = spica;
    }
    pub fn stani_snimak(&mut self) {
        self.video = None;
    }
    /// Uzima kadar koji odgovara proteklom vremenu, ako je stigao.
    fn osvezi_snimak(&mut self, e: &Ekran, proslo: f64) {
        let k = match self.video.as_mut().map(|v| v.kadar(proslo)) {
            Some(Ok(k)) => k,
            Some(Err(Stanje::Kraj)) => return self.video = None,
            _ => return,
        };
        if self.ekran_v.as_ref().is_none_or(|t| (t.0.w, t.0.h) != (k.w, k.h)) {
            self.ekran_v = e.video(k.w, k.h).map(|t| (t, false));
        }
        if let Some((t, ima)) = &mut self.ekran_v {
            e.kadar(t, &k.p);
            *ima = true;
            self.sirov = (k.p, k.w, k.h);
            self.nov_kadar = true;
        }
    }

    // ------------------------------------------------------------ scena

    pub fn crtaj(&mut self, e: &Ekran, scena: &[Crtez], proslo: f64) {
        self.primi_gotove(e, if self.video.is_some() { 1 } else { 3 });
        self.osvezi_snimak(e, proslo);
        e.ocisti();
        self.crtaj_okolinu(e, scena.len() > 2);
        for c in scena {
            match c {
                Crtez::Slika(ime, x, y, w, h, deo) => {
                    let (tkx, tky) = (self.tex_kx, self.tex_ky);
                    let Some(t) = self.tekstura(e, ime) else { continue };
                    let (tw, th) = (t.w as f32, t.h as f32);
                    if ime == "KR_POZ" {
                        // podloga novog rasporeda ide preko celog prozora, pa nema prazne ivice
                        let (sw, sh) = e.velicina();
                        let src = Okvir { x: 0.0, y: 0.0, w: tw, h: deo[3] * th };
                        e.crtaj(self.teksture[ime].as_ref().unwrap(), Some(src), Okvir { x: 0.0, y: 0.0, w: sw as f32, h: sh as f32 });
                        continue;
                    }
                    let (w, h) = if *w < 0.0 { (tw / tkx, th / tky) } else { (*w, *h) };
                    let src = Okvir { x: deo[0] * tw, y: deo[1] * th, w: (deo[2] - deo[0]) * tw, h: (deo[3] - deo[1]) * th };
                    let gde = self.okvir(*x, *y, w, h);
                    if gde.w >= 1.0 && gde.h >= 1.0 {
                        e.crtaj(self.teksture[ime].as_ref().unwrap(), Some(src), gde);
                    }
                }
                Crtez::Boja(b, x, y, w, h) => {
                    let b = self.boje.boja(*b);
                    e.popuni([b[0], b[1], b[2], 255], self.okvir(*x, *y, *w, *h));
                }
                Crtez::Veo(b, a, x, y, w, h) => {
                    let b = self.boje.boja(*b);
                    e.popuni([b[0], b[1], b[2], (a * 255.0) as u8], self.okvir(*x, *y, *w, *h));
                }
                Crtez::Duh(ime, x, y, w, h, a) => {
                    let gde = self.okvir(*x, *y, *w, *h);
                    if let Some(t) = self.tekstura(e, ime) {
                        e.providnost(t, *a);
                        e.crtaj(t, None, gde);
                        e.providnost(t, 1.0);
                    }
                }
                Crtez::Tekst(s, x, y, v, b, sans, sirina) => self.tekst(e, s, *x, *y, *v, self.boje.boja(*b), match sans {
                    Pismo::Cifre => &MONO,
                    Pismo::Obicno => &SANS,
                    Pismo::Ruka => &RUKA,
                    Pismo::Strip => &STRIP,
                    Pismo::Opt => &OPT,
                }, *sirina),
                Crtez::Snimak(x, y, w, h) => {
                    if let Some((t, true)) = &self.ekran_v {
                        // uvodna spica i voditelj imaju razlicite velicine: ne mesaj ih
                        if self.spica == (*w > 400.0) {
                            e.crtaj(t, None, self.okvir(*x, *y, *w, *h));
                        }
                    }
                }
                Crtez::Staklo(x, y, w, h, j) => self.staklo(e, self.okvir(*x, *y, *w, *h), *w > 400.0, *j),
                Crtez::Mrak(j) => {
                    let (w, h) = e.velicina();
                    e.popuni([0, 0, 0, (j * 255.0) as u8], Okvir { x: 0.0, y: 0.0, w: w as f32, h: h as f32 });
                }
            }
        }
        self.crtaj_preko(e);
        if self.dole > 1.0 {
            let (w, h) = e.velicina();
            let h_vrh = (h as f32 - self.dole).max(0.0);
            e.popuni([14, 10, 24, 255], Okvir { x: 0.0, y: h_vrh, w: w as f32, h: h as f32 - h_vrh });
            e.popuni([90, 62, 140, 255], Okvir { x: 0.0, y: h_vrh, w: w as f32, h: 2.0 });
        }
    }
    /// 0 nista, 1 linije ekrana, 2 zatamnjene ivice, 3 oboje.
    pub fn postavi_preko(&mut self, e: &Ekran, vrsta: u8) {
        let (w, h) = e.velicina();
        if self.preko.as_ref().map_or((0, w, h), |p| (p.0, p.1, p.2)) == (vrsta, w, h) {
            return;
        }
        self.preko = (vrsta > 0).then(|| {
            // red linija svakih oko 4/1080 visine; prelaz je mek, pa nema mustre
            let linije = (vrsta & 1 > 0).then(|| {
                let korak = (h as f32 / 270.0).max(3.0);
                let px: Vec<u8> = (0..h).flat_map(|y| [0, 0, 0, (52.0 * (0.5 - 0.5 * (y as f32 / korak * std::f32::consts::TAU).cos())) as u8]).collect();
                e.slika(1, h as usize, &px)
            });
            let ivice = (vrsta & 2 > 0).then(|| {
                let n = 96;
                let px: Vec<u8> = (0..n * n)
                    .flat_map(|i| {
                        let c = |v: usize| (v as f32 + 0.5) / n as f32 * 2.0 - 1.0;
                        let (x, y) = (c(i % n), c(i / n));
                        let d = ((x * x + y * y).sqrt() - 0.75).max(0.0) / 0.66;
                        [0, 0, 0, (165.0 * (d * d * (3.0 - 2.0 * d)).min(1.0)) as u8]
                    })
                    .collect();
                e.slika(n, n, &px)
            });
            (vrsta, w, h, linije.flatten(), ivice.flatten())
        });
    }
    fn crtaj_preko(&self, e: &Ekran) {
        if let Some((_, w, h, a, b)) = &self.preko {
            for t in [a, b].into_iter().flatten() {
                e.crtaj(t, None, Okvir { x: 0.0, y: 0.0, w: *w as f32, h: *h as f32 });
            }
        }
    }
    fn staklo(&mut self, e: &Ekran, gde: Okvir, spica: bool, j: u8) {
        if self.spica != spica || !matches!(self.ekran_v, Some((_, true))) || self.sirov.1 == 0 || gde.w < 8.0 || gde.h < 8.0 {
            return;
        }
        if self.brzo {
            return self.brzo_staklo(e, gde, j);
        }
        // iznad 1080 redova oko ne vidi razliku, a racun bi trajao predugo
        let deli = (gde.h / 1080.0).ceil().max(1.0);
        let (w, h) = ((gde.w / deli) as usize, (gde.h / deli) as usize);
        if self.staklo.as_ref().is_none_or(|(c, ..)| (c.vrsta, c.w, c.h) != (j, w, h)) {
            let visina = (e.velicina().1 as f32 / deli) as usize;
            self.staklo = e.slika(w, h, &vec![0; w * h * 4]).map(|t| (Crt::novi(j, w, h, visina), t, Instant::now()));
            self.nov_kadar = true;
        }
        if let Some((c, t, kada)) = &mut self.staklo {
            if self.nov_kadar || !spica && Crt::treperi(j) && kada.elapsed() > Duration::from_millis(66) {
                let ((p, sw, sh), poceo) = (&self.sirov, Instant::now());
                e.osvezi(t, c.kadar(p, *sw, *sh));
                self.trajanje += (poceo.elapsed().as_secs_f32() - self.trajanje) * 0.1;
                (self.nov_kadar, *kada) = (false, Instant::now());
            }
            e.crtaj(t, None, gde);
        }
        // racunar koji ne stize da racuna sliku prelazi na laksi nacin
        self.brzo |= self.trajanje > 0.028;
    }
    fn brzo_staklo(&mut self, e: &Ekran, gde: Okvir, j: u8) {
        let kljuc = (gde.w as i32, gde.h as i32, j);
        if self.maska.as_ref().is_none_or(|m| m.0 != kljuc) {
            let (w, h) = (gde.w as usize, gde.h as usize);
            let m = crt::maska(j, w, h, e.velicina().1 as usize);
            let sum = (m.sum > 0.0).then(|| {
                // sivo zrno sa providnoscu; svake slike se uzme drugi isecak
                let px: Vec<u8> = (0..256 * 256)
                    .flat_map(|_| {
                        self.slucajan = self.slucajan.wrapping_mul(1664525).wrapping_add(1013904223);
                        let a = (self.slucajan >> 24) as u8;
                        if self.slucajan & 0x8000 > 0 { [a / 2; 4] } else { [0, 0, 0, a / 2] }
                    })
                    .collect();
                e.slika(256, 256, &px).map(|t| (t, (m.sum * 5.0).min(0.4)))
            });
            self.maska = e.slika_mnozi(w, h, &m.px).map(|t| (kljuc, t, sum.flatten(), m.duh));
        }
        let (Some((_, m, sum, duh)), Some((v, _))) = (&self.maska, &self.ekran_v) else { return };
        e.crtaj(v, None, gde);
        if *duh > 0.0 {
            let d = (gde.w / 28.0).round();
            e.providnost_snimka(v, *duh);
            e.crtaj(v, Some(Okvir { x: 0.0, y: 0.0, w: v.w as f32 * 27.0 / 28.0, h: v.h as f32 }), Okvir { x: gde.x + d, w: gde.w - d, ..gde });
            e.providnost_snimka(v, 1.0);
        }
        if let Some((s, jacina)) = sum {
            self.slucajan = self.slucajan.wrapping_mul(1664525).wrapping_add(1013904223);
            let (a, b) = ((self.slucajan >> 16) % 96, (self.slucajan >> 24) % 96);
            e.providnost(s, *jacina);
            e.crtaj(s, Some(Okvir { x: a as f32, y: b as f32, w: 160.0, h: 120.0 }), gde);
        }
        e.crtaj(m, None, gde);
    }
    #[allow(clippy::too_many_arguments)]
    fn tekst(&mut self, e: &Ekran, s: &str, x: f32, y: f32, v: f32, boja: [u8; 3], p: &Slova, sirina: f32) {
        let f = v / p.em;
        let atlas = match p.ime {
            "FONT_STRIP" => slova::STRIP,
            "FONT_OPT" => slova::OPT,
            _ => slova::RUKA,
        };
        let (ruka, levo) = (p.em == RUKA.em, if p.em == RUKA.em { slova::LEVO } else { 4.0 });
        let korak = |z: usize| if ruka { slova::korak(atlas, z) } else if p.em == SANS.em { SANS_KORAK[z] as f32 / 64.0 } else { 3687.0 / 64.0 } * f;
        // stara dva pisma nemaju dodatne znake
        let znak = |c: char| Some(slova::znak(c)).filter(|z| ruka || *z < SANS_KORAK.len()).unwrap_or(31);
        let ukupno: f32 = s.chars().map(|c| korak(znak(c))).sum();
        let mut x = if sirina > 0.0 { x + (sirina - ukupno) / 2.0 } else { x };
        let (ox, oy, kx, ky) = (self.ox, self.oy, self.kx, self.ky);
        let Some(t) = self.tekstura(e, p.ime) else { return };
        e.oboji(t, boja);
        for c in s.chars() {
            let z = znak(c);
            let deo = Okvir { x: (z % 16) as f32 * p.cel.0, y: (z / 16) as f32 * p.cel.1, w: p.cel.0, h: p.cel.1 };
            let gde = Okvir { x: ox + ((x - levo * f) * kx).round(), y: oy + (y * ky).round(), w: p.cel.0 * f * kx, h: p.cel.1 * f * ky };
            e.crtaj(t, Some(deo), gde);
            x += korak(z);
        }
    }
    /// Sirok ekran: sa strana se nastavlja zamagljena i zatamnjena pozadina igre, kao odsjaj.
    fn crtaj_okolinu(&mut self, e: &Ekran, igra: bool) {
        let (w, h) = e.velicina();
        if !igra || self.uv > 1.2 || self.ox < 1.0 && self.oy < 1.0 {
            return;
        }
        if self.okolina.is_none() {
            let Some((s, _)) = self.iz.slika(self.pozadina(), self.grafika, promeni_velicinu) else { return };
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
                    px.extend(self.boje.boja(z.map(|v| (v / n) as u8)).map(|v| (v as f32 * 0.42) as u8));
                    px.push(255);
                }
            }
            self.okolina = e.slika(3 * mw, 3 * mh, &px);
        }
        if let Some(t) = &self.okolina {
            let (pw, ph) = self.mere;
            let (a, b) = (pw * self.kx, ph * self.ky);
            let h_vrh = (h as f32 - self.dole).max(1.0);
            e.crtaj(t, None, Okvir { x: self.ox - a, y: self.oy - b, w: 3.0 * a, h: 3.0 * b });
            // meka senka uz ivicu slike
            for i in 0..14 {
                let d = (i * 2) as f32;
                let b = [0, 0, 0, (90 - i * 6) as u8];
                if self.ox > d + 2.0 {
                    e.popuni(b, Okvir { x: self.ox - d - 2.0, y: 0.0, w: 2.0, h: h_vrh });
                    e.popuni(b, Okvir { x: w as f32 - self.ox + d, y: 0.0, w: 2.0, h: h_vrh });
                }
                if self.oy > d + 2.0 {
                    e.popuni(b, Okvir { x: 0.0, y: self.oy - d - 2.0, w: w as f32, h: 2.0 });
                    e.popuni(b, Okvir { x: 0.0, y: h_vrh - self.oy + d, w: w as f32, h: 2.0 });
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
