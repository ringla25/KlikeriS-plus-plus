//! Igre u krugovima: pitanje, nekoliko ponudjenih odgovora i sat. Svaka igra je samo jedan pisac pitanja.
use crate::igra::{Crtez, Taster};
use crate::ploca::*;
use crate::pravila::Slucaj;
use crate::slova;
use crate::zadatak::{zvuk, Ishod, Zadatak, SIRINA, VISINA};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Vrsta {
    Niz,
    Uljez,
    Figura,
    Papir,
    Boje,
    Poslovice,
    Procena,
    Lazovi,
    Oseti,
    Zagonetke,
    Redosled,
    Sluh,
    Put,
    /// opste znanje
    Znanje,
}
use Vrsta::*;
#[derive(Clone, Debug)]
struct Ponuda {
    p: Polje,
    tekst: String,
    slika: Vec<Crtez>,
}
#[derive(Clone, Debug)]
pub struct Pitanje {
    tekst: String,
    slika: Vec<Crtez>,
    /// posle toliko sekundi slika nestaje, a tek tada se bira; 0 znaci da stoji
    nestaje: f32,
    ponude: Vec<Ponuda>,
    tacan: usize,
    objasnjenje: String,
    /// kad se ponude biraju jedna za drugom: sta dolazi posle `tacan`
    redom: Vec<usize>,
    /// (sekunda, ton) koji se cuju dok slika stoji
    tonovi: Vec<(f32, u8)>,
}
impl Default for Pitanje {
    fn default() -> Self {
        Pitanje { tekst: String::new(), slika: vec![], nestaje: 0.0, ponude: vec![], tacan: 0, objasnjenje: String::new(), redom: vec![], tonovi: vec![] }
    }
}
pub struct Krugovi {
    v: Vrsta,
    r: Slucaj,
    /// odredjuje i odakle krece spisak poslovica i uljeza
    seme: u64,
    /// jedan zadatak u igri vise igraca: bez svog sata, a greska ga prekida
    zadatak: bool,
    q: Pitanje,
    krug: u32,
    bodovi: u32,
    t: f32,
    izbor: Option<usize>,
    pogresni: Vec<usize>,
    /// vec pogodjene ponude u zadatku sa redosledom
    slozeni: Vec<usize>,
    pauza: f32,
    kraj: bool,
    otkriveno: bool,
    nad: Option<usize>,
    zvuk: u8,
}
impl Vrsta {
    fn krugova(self, zadatak: bool) -> u32 {
        match (self, zadatak) {
            (Boje, true) => 8,
            (_, true) => 1,
            (Boje, _) => 20,
            _ => 10,
        }
    }
    /// Sekundi za jedan krug i najvise bodova.
    fn sat(self) -> (f32, u32) {
        match self {
            Boje => (4.0, 5),
            Uljez | Procena => (20.0, 10),
            Niz | Figura | Poslovice => (35.0, 10),
            Papir => (50.0, 10),
            Oseti => (45.0, 10),
            Zagonetke => (40.0, 10),
            Redosled => (60.0, 10),
            Sluh => (15.0, 10),
            Put => (45.0, 10),
            Znanje => (30.0, 10),
            Lazovi => (90.0, 10),
        }
    }
    fn tabla(self) -> &'static str {
        match self {
            Niz | Papir | Zagonetke => "TABLA_P",
            Uljez | Lazovi | Redosled => "TABLA_Z",
            Figura | Poslovice | Oseti => "TABLA_U",
            Boje | Procena | Sluh | Put | Znanje => "TABLA_L",
        }
    }
}
fn tekst(t: &str, p: Polje, v: f32, b: Rgb) -> Crtez {
    let mut o = vec![];
    sredina(&mut o, t, p, v, b);
    o.pop().unwrap()
}
fn slika(i: &str, x: f32, y: f32, w: f32, h: f32) -> Crtez {
    Crtez::Slika(i.into(), x, y, w, h, CELA)
}
/// Redom rasporedjuje `n` polja iste sirine po sredini table.
fn red(n: usize, y: f32, w: f32, h: f32, razmak: f32) -> Vec<Polje> {
    let x0 = (SIRINA - n as f32 * w - (n as f32 - 1.0) * razmak) / 2.0;
    (0..n).map(|i| (x0 + i as f32 * (w + razmak), y, w, h)).collect()
}
/// Mesa ponude: tacna je prva u `v`.
fn izmesaj<T: Clone>(r: &mut Slucaj, v: &[T]) -> (Vec<T>, usize) {
    let mut k: Vec<usize> = (0..v.len()).collect();
    r.promesaj(&mut k);
    (k.iter().map(|i| v[*i].clone()).collect(), k.iter().position(|i| *i == 0).unwrap())
}

// ------------------------------------------------------------ pisci pitanja

fn niz(r: &mut Slucaj, krug: u32) -> Pitanje {
    let b = |r: &mut Slucaj, a: i64, z: i64| a + r.br((z - a + 1) as usize) as i64;
    let tezina = (krug / 3).min(2) as usize;
    let (v, pravilo): (Vec<i64>, String) = match [[0, 1, 2, 3], [2, 4, 5, 6], [5, 7, 8, 9]][tezina][r.br(4)] {
        0 => {
            let (a, d) = (b(r, 1, 20), b(r, 3, 12));
            ((0..7).map(|i| a + i * d).collect(), format!("svaki put se dodaje {d}"))
        }
        1 => {
            let (a, d) = (b(r, 70, 99), b(r, 3, 9));
            ((0..7).map(|i| a - i * d).collect(), format!("svaki put se oduzima {d}"))
        }
        2 => {
            let (a, k) = (b(r, 1, 4), b(r, 2, 3));
            ((0..7).map(|i| a * k.pow(i)).collect(), format!("svaki broj je {k} puta veći"))
        }
        3 => {
            let k = b(r, 0, 4);
            ((1..8).map(|i| (i + k) * (i + k)).collect(), "kvadrati uzastopnih brojeva".into())
        }
        4 => {
            let (a, d) = (b(r, 1, 9), b(r, 1, 4));
            ((0..7).map(|i| a + d * i * (i + 1) / 2).collect(), format!("dodaje se {d}, {}, {}...", 2 * d, 3 * d))
        }
        5 => {
            let (a, c) = (b(r, 1, 4), b(r, 2, 6));
            let mut v = vec![a, c];
            (0..5).for_each(|i| v.push(v[i] + v[i + 1]));
            (v, "svaki broj je zbir prethodna dva".into())
        }
        6 => {
            let (a, d, m) = (b(r, 5, 20), b(r, 5, 11), b(r, 1, 4));
            let mut v = vec![a];
            (0..6).for_each(|i| v.push(v[i] + if i % 2 == 0 { d } else { -m }));
            (v, format!("naizmenično +{d} i -{m}"))
        }
        7 => {
            let (a, c, d, e) = (b(r, 1, 9), b(r, 30, 60), b(r, 2, 7), b(r, 2, 6));
            ((0..7).map(|i| if i % 2 == 0 { a + i / 2 * d } else { c - i / 2 * e }).collect(), format!("dva niza naizmenično: +{d} i -{e}"))
        }
        8 => {
            let (a, k) = (b(r, 1, 5), b(r, 1, 3));
            let mut v = vec![a];
            (0..6).for_each(|i| v.push(v[i] * 2 + k));
            (v, format!("dvaput veći pa +{k}"))
        }
        _ => {
            const P: [i64; 14] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43];
            let k = r.br(8);
            (P[k..k + 7].to_vec(), "prosti brojevi".into())
        }
    };
    let t = v[6];
    let mut o = vec![t];
    let raz = (v[6] - v[5]).abs().max(2);
    while o.len() < 4 {
        let d = [1, 2, raz, raz / 2 + 1, 10, 3][r.br(6)] * if r.br(2) == 0 { 1 } else { -1 };
        if t + d > 0 && !o.contains(&(t + d)) {
            o.push(t + d);
        }
    }
    let (o, tacan) = izmesaj(r, &o);
    let mut s = vec![];
    for (i, p) in red(7, 100.0, 62.0, 62.0, 7.0).into_iter().enumerate() {
        s.push(slika(["KLIK_B", "KLIK_G", "KLIK_M", "KLIK_R", "KLIK_Y", "KLIK_B", "KLIK_T"][i], p.0 - 2.0, p.1 - 24.0, 24.0, 24.0));
        s.push(Crtez::Boja([90, 60, 130], p.0, p.1, p.2, p.3));
        s.push(Crtez::Boja([255, 255, 255], p.0 + 2.0, p.1 + 2.0, p.2 - 4.0, p.3 - 4.0));
        s.push(tekst(&if i < 6 { v[i].to_string() } else { "?".into() }, (p.0 + 4.0, p.1, p.2 - 8.0, p.3), 32.0, if i < 6 { LJUB } else { CRV }));
    }
    let ponude = red(4, 206.0, 100.0, 46.0, 18.0).into_iter().zip(o).map(|(p, x)| Ponuda { p, tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Koji broj nastavlja niz?".into(), slika: s, nestaje: 0.0, ponude, tacan, objasnjenje: format!("Tačno je {t}: {pravilo}."), ..Pitanje::default() }
}

fn uljez(r: &mut Slucaj, koji: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/uljezi.txt").lines().collect();
    let d: Vec<&str> = l[koji % l.len()].split('|').collect();
    let mut c: Vec<&str> = d[1].split(", ").collect();
    let u: Vec<&str> = d[2].split(", ").collect();
    r.promesaj(&mut c);
    let mut v = vec![u[r.br(u.len())]];
    v.extend(&c[..4.min(c.len())]);
    let (o, tacan) = izmesaj(r, &v);
    let mesta: Vec<Polje> = red(3, 88.0, 150.0, 52.0, 14.0).into_iter().chain(red(o.len() - 3, 160.0, 150.0, 52.0, 14.0)).collect();
    let ponude = mesta.into_iter().zip(&o).map(|(p, x)| Ponuda { p, tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Pronađi uljeza: šta ne pripada ostalima?".into(), slika: vec![], nestaje: 0.0, ponude, tacan, objasnjenje: format!("Uljez je „{}“. Ostalo: {}.", v[0], d[0]), ..Pitanje::default() }
}

type Oblik = Vec<(i32, i32)>;
fn sredi(mut o: Oblik) -> Oblik {
    let (x, y) = (o.iter().map(|p| p.0).min().unwrap(), o.iter().map(|p| p.1).min().unwrap());
    o.iter_mut().for_each(|p| *p = (p.0 - x, p.1 - y));
    o.sort();
    o
}
fn okreni(o: &Oblik) -> Oblik {
    sredi(o.iter().map(|p| (-p.1, p.0)).collect())
}
fn ogledalo(o: &Oblik) -> Oblik {
    sredi(o.iter().map(|p| (-p.0, p.1)).collect())
}
fn okretaji(o: &Oblik) -> Vec<Oblik> {
    let mut v = vec![sredi(o.clone())];
    (0..3).for_each(|i| v.push(okreni(&v[i])));
    v
}
fn crtaj_oblik(o: &Oblik, (x, y, w, h): Polje, b: Rgb) -> Vec<Crtez> {
    let (sx, sy) = (o.iter().map(|p| p.0).max().unwrap() + 1, o.iter().map(|p| p.1).max().unwrap() + 1);
    let k = (w / 5.0).min(h / 5.0).floor();
    let (x0, y0) = (x + (w - k * sx as f32) / 2.0, y + (h - k * sy as f32) / 2.0);
    let mut v = vec![];
    for (a, c) in o {
        let (x, y) = (x0 + k * *a as f32, y0 + k * *c as f32);
        v.push(Crtez::Boja([50, 30, 80], x - 1.0, y - 1.0, k + 2.0, k + 2.0));
        v.push(Crtez::Boja(b.map(|c| c.saturating_add(50)), x + 1.0, y + 1.0, k - 2.0, k - 2.0));
        v.push(Crtez::Boja(b, x + 3.0, y + 3.0, k - 4.0, k - 4.0));
    }
    v
}
fn figura(r: &mut Slucaj, krug: u32) -> Pitanje {
    let n = 5 + (krug / 3).min(2) as usize;
    let raste = |r: &mut Slucaj, mut o: Oblik, n: usize| {
        while o.len() < n {
            let (x, y) = o[r.br(o.len())];
            let p = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)][r.br(4)];
            let u = |f: fn(&(i32, i32)) -> i32| {
                let (a, b) = (o.iter().map(f).min().unwrap().min(f(&p)), o.iter().map(f).max().unwrap().max(f(&p)));
                b - a < 4
            };
            if !o.contains(&p) && u(|p| p.0) && u(|p| p.1) {
                o.push(p);
            }
        }
        sredi(o)
    };
    let (o, sve, og) = loop {
        let o = raste(r, vec![(0, 0)], n);
        let (sve, og) = (okretaji(&o), okretaji(&ogledalo(&o)));
        // figura mora da se razlikuje od svog odraza, i svaki njen okretaj od ostalih
        if !sve.contains(&og[0]) && (1..4).all(|i| sve[i] != sve[0]) && og[0] != og[2] {
            break (o, sve, og);
        }
    };
    let mut v = vec![sve[1 + r.br(3)].clone()];
    let k = r.br(2);
    v.extend([og[k].clone(), og[k + 2].clone()]);
    while v.len() < 4 {
        let mut d = o.clone();
        d.remove(r.br(n));
        let povezan = {
            let mut g = vec![d[0]];
            let mut i = 0;
            while i < g.len() {
                let (x, y) = g[i];
                g.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].iter().filter(|p| d.contains(p)).filter(|p| !g.contains(p)).copied().collect::<Vec<_>>());
                i += 1;
            }
            g.len() == d.len()
        };
        let d = if povezan { okretaji(&raste(r, d, n))[r.br(4)].clone() } else { continue };
        if !sve.contains(&d) && !og.contains(&d) {
            v.push(d);
        }
    }
    let (v, tacan) = izmesaj(r, &v);
    let b = [[230, 40, 70], [40, 110, 230], [30, 170, 90], [240, 150, 20]][r.br(4)];
    let ponude = red(4, 168.0, 106.0, 96.0, 14.0).into_iter().zip(&v).map(|(p, o)| Ponuda { p, tekst: String::new(), slika: crtaj_oblik(o, p, b) }).collect();
    Pitanje { tekst: "Koja slika prikazuje istu figuru, samo okrenutu?".into(), slika: crtaj_oblik(&o, (202.0, 46.0, 120.0, 112.0), b), nestaje: 0.0, ponude, tacan, objasnjenje: "Ostale su odraz u ogledalu ili druga figura.".into(), ..Pitanje::default() }
}

/// Kvadrat od 8x8 polja sa rupama; `deo` je beli deo papira posle savijanja.
fn list(rupe: &[(i32, i32)], (a, b, c, d): (i32, i32, i32, i32), (x, y, w, _): Polje) -> Vec<Crtez> {
    let k = w / 8.0;
    let mut v = vec![Crtez::Boja([150, 140, 170], x, y, w, w), Crtez::Boja([214, 206, 226], x + 1.0, y + 1.0, w - 2.0, w - 2.0)];
    v.push(Crtez::Boja([90, 60, 130], x + k * a as f32, y + k * b as f32, k * c as f32, k * d as f32));
    v.push(Crtez::Boja([255, 252, 235], x + k * a as f32 + 1.5, y + k * b as f32 + 1.5, k * c as f32 - 3.0, k * d as f32 - 3.0));
    v.extend(rupe.iter().map(|p| slika("TACKA", x + k * p.0 as f32 + 0.5, y + k * p.1 as f32 + 0.5, k - 1.0, k - 1.0)));
    v
}
fn papir(r: &mut Slucaj, krug: u32) -> Pitanje {
    let n = 1 + (krug as usize + 1) / 3;
    let n = n.min(3);
    loop {
        // svako savijanje prepolovi vidljivi deo; pamti se osa preko koje se posle otvara
        let mut d = (0, 0, 8, 8);
        let (mut koraci, mut ose) = (vec![d], vec![]);
        for _ in 0..n {
            let uspravno = if d.2 == d.3 { r.br(2) == 0 } else { d.2 > d.3 };
            let prvi = r.br(2) == 0;
            if uspravno {
                let s = d.0 + d.2 / 2;
                ose.push((true, s));
                d = (if prvi { d.0 } else { s }, d.1, d.2 / 2, d.3);
            } else {
                let s = d.1 + d.3 / 2;
                ose.push((false, s));
                d = (d.0, if prvi { d.1 } else { s }, d.2, d.3 / 2);
            }
            koraci.push(d);
        }
        let mut rupe: Vec<(i32, i32)> = vec![];
        for _ in 0..if n == 3 { 1 } else { 1 + r.br(2) } {
            let p = (d.0 + r.br(d.2 as usize) as i32, d.1 + r.br(d.3 as usize) as i32);
            if !rupe.contains(&p) {
                rupe.push(p);
            }
        }
        let otvori = |izuzev: Option<usize>, pomak: bool| {
            let mut v = rupe.clone();
            for (i, (u, s)) in ose.iter().enumerate().rev() {
                if izuzev == Some(i) && !pomak {
                    continue;
                }
                let dalje: Vec<_> = v
                    .iter()
                    .map(|(x, y)| {
                        let m = |a: i32| if izuzev == Some(i) { a + if a < *s { koraci[i + 1].2.min(koraci[i + 1].3).max(1) } else { -koraci[i + 1].2.min(koraci[i + 1].3).max(1) } } else { 2 * s - 1 - a };
                        if *u { (m(*x), *y) } else { (*x, m(*y)) }
                    })
                    .collect();
                v.extend(dalje);
            }
            v.retain(|p| (0..8).contains(&p.0) && (0..8).contains(&p.1));
            v.sort();
            v.dedup();
            v
        };
        let mut v = vec![otvori(None, false)];
        let mut moguci: Vec<_> = (0..n).flat_map(|i| [otvori(Some(i), true), otvori(Some(i), false)]).collect();
        for _ in 0..6 {
            // jedna rupa na pogresnom mestu
            let mut p = v[0].clone();
            let i = r.br(p.len());
            let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][r.br(4)];
            p[i] = ((p[i].0 + dx).clamp(0, 7), (p[i].1 + dy).clamp(0, 7));
            p.sort();
            p.dedup();
            moguci.push(p);
        }
        for m in moguci {
            if v.len() < 4 && !v.contains(&m) {
                v.push(m);
            }
        }
        if v.len() < 4 {
            continue;
        }
        let (v, tacan) = izmesaj(r, &v);
        let mut s = vec![];
        for (i, p) in red(n + 1, 52.0, 84.0, 84.0, 40.0).into_iter().enumerate() {
            s.extend(list(if i == n { &rupe } else { &[] }, koraci[i], p));
            if i < n {
                s.push(slika("STRELICA", p.0 + p.2 + 8.0, p.1 + 30.0, 24.0, 24.0));
            }
        }
        let ponude = red(4, 168.0, 96.0, 96.0, 20.0).into_iter().zip(&v).map(|(p, o)| Ponuda { p, tekst: String::new(), slika: list(o, (0, 0, 8, 8), (p.0 + 4.0, p.1 + 4.0, 88.0, 88.0)) }).collect();
        return Pitanje { tekst: "Papir je presavijen pa probušen. Kako izgleda kad se otvori?".into(), slika: s, nestaje: 0.0, ponude, tacan, objasnjenje: "Pri otvaranju se rupe preslikavaju preko svakog prevoja.".into(), ..Pitanje::default() };
    }
}

fn boje(r: &mut Slucaj) -> Pitanje {
    const B: [(&str, Rgb); 5] = [("CRVENA", [255, 70, 70]), ("PLAVA", [90, 150, 255]), ("ZELENA", [70, 225, 100]), ("ŽUTA", [255, 228, 70]), ("LJUBIČASTA", [205, 110, 255])];
    let rec = r.br(5);
    let boja = if r.br(5) == 0 { rec } else { (rec + 1 + r.br(4)) % 5 };
    let pita_boju = r.br(3) > 0;
    let mut k: Vec<usize> = (0..5).collect();
    r.promesaj(&mut k);
    let t = if pita_boju { boja } else { rec };
    let s = vec![Crtez::Boja([44, 24, 66], 92.0, 76.0, 341.0, 96.0), tekst(B[rec].0, (100.0, 76.0, 325.0, 96.0), 64.0, B[boja].1)];
    let ponude = red(5, 204.0, 92.0, 44.0, 6.0).into_iter().zip(&k).map(|(p, i)| Ponuda { p, tekst: B[*i].0.to_lowercase(), slika: vec![] }).collect();
    Pitanje { tekst: if pita_boju { "Kojom BOJOM su slova?" } else { "Šta PIŠE?" }.into(), slika: s, nestaje: 0.0, ponude, tacan: k.iter().position(|i| *i == t).unwrap(), objasnjenje: String::new(), ..Pitanje::default() }
}

fn poslovice(r: &mut Slucaj, koja: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/poslovice.txt").lines().collect();
    let d: Vec<&str> = l[koja % l.len()].split('|').collect();
    let (o, tacan) = izmesaj(r, &d[1..]);
    let ponude = o.iter().enumerate().map(|(i, x)| Ponuda { p: (62.0, 124.0 + 48.0 * i as f32, 401.0, 40.0), tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Šta znači ova poslovica?".into(), slika: vec![tekst(&format!("„{}“", d[0]), (20.0, 58.0, 485.0, 44.0), 31.0, CRV)], nestaje: 0.0, ponude, tacan, objasnjenje: String::new(), ..Pitanje::default() }
}

/// Oblast, pitanje, tacan odgovor, dva pogresna i objasnjenje.
fn znanje(r: &mut Slucaj, koja: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/znanje.txt").lines().collect();
    let d: Vec<&str> = l[koja % l.len()].split('|').collect();
    let (o, tacan) = izmesaj(r, &d[2..5]);
    let ponude = o.iter().enumerate().map(|(i, x)| Ponuda { p: (46.0, 112.0 + 51.0 * i as f32, 433.0, 44.0), tekst: x.to_string(), slika: vec![] }).collect();
    let naslov = match d[0] { "bot" => "Bašta i šuma", "geo" => "Zemlja i svemir", "koje" => "Slavni junaci", "mito" => "Stari mitovi", _ => "Životinje" };
    let mut slika = vec![];
    let redovi = slova::redovi(slova::RUKA, d[1], 27.0, 480.0);
    for (i, r) in redovi.iter().enumerate() {
        slika.push(tekst(r, (18.0, 62.0 - 15.0 * (redovi.len() - 1) as f32 + 30.0 * i as f32, 489.0, 30.0), 27.0, CRV));
    }
    Pitanje { tekst: naslov.into(), slika, ponude, tacan, objasnjenje: d[5].into(), ..Pitanje::default() }
}

fn procena(r: &mut Slucaj, krug: u32) -> Pitanje {
    let n = 9 + krug as usize * 3 + r.br(8 + 3 * krug as usize);
    let mut v: Vec<(f32, f32)> = vec![];
    let vel = if n > 40 { 21.0 } else { 27.0 };
    while v.len() < n {
        let p = (24.0 + r.br(4510) as f32 / 10.0, 48.0 + r.br(1980) as f32 / 10.0);
        if v.iter().all(|q| (p.0 - q.0).hypot(p.1 - q.1) > vel * 0.93) {
            v.push(p);
        }
    }
    let s = v.iter().map(|p| slika(["KLIK_B", "KLIK_G", "KLIK_M", "KLIK_R", "KLIK_Y"][r.br(5)], p.0, p.1, vel, vel)).collect();
    let korak = (n / 5).max(2);
    let dole = r.br(4);
    let o: Vec<usize> = (0..4).map(|i| n + i * korak - dole * korak).collect();
    let ponude = red(4, 140.0, 100.0, 50.0, 18.0).into_iter().zip(&o).map(|(p, x)| Ponuda { p, tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Koliko klikera vidiš?".into(), slika: s, nestaje: 2.2, ponude, tacan: dole, objasnjenje: format!("Bilo ih je {n}."), ..Pitanje::default() }
}

/// Prica od jednog ili dva reda, pitanje i cetiri odgovora; prvi u spisku je tacan.
fn oseti(r: &mut Slucaj, koja: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/oseti.txt").lines().collect();
    let d: Vec<&str> = l[koja % l.len()].split('|').collect();
    let (o, tacan) = izmesaj(r, &d[2..]);
    let ko = r.br(4);
    let mut s = vec![slika(LJUDI[ko].1, 20.0, 44.0, 60.0, 60.0)];
    pasus_u(&mut s, d[0], (92.0, 46.0, 410.0, 58.0), 24.0, LJUB);
    let ponude = o.iter().enumerate().map(|(i, x)| Ponuda { p: (52.0, 110.0 + 39.5 * i as f32, 421.0, 35.0), tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: d[1].into(), slika: s, ponude, tacan, ..Pitanje::default() }
}
fn zagonetke(r: &mut Slucaj, koja: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/zagonetke.txt").lines().collect();
    let d: Vec<&str> = l[koja % l.len()].split('|').collect();
    let (o, tacan) = izmesaj(r, &d[1..]);
    let mut s = vec![];
    let redova = slova::redovi(slova::RUKA, d[0], 29.0, 440.0);
    let y = 88.0 - redova.len() as f32 * 16.0;
    redova.iter().enumerate().for_each(|(i, t)| sredina(&mut s, t, (30.0, y + 32.0 * i as f32, 465.0, 32.0), 29.0, CRV));
    let mesta = red(2, 146.0, 210.0, 48.0, 24.0).into_iter().chain(red(2, 208.0, 210.0, 48.0, 24.0));
    let ponude = mesta.zip(&o).map(|(p, x)| Ponuda { p, tekst: x.to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Odgonetni zagonetku!".into(), slika: s, ponude, tacan, ..Pitanje::default() }
}
fn redosled(r: &mut Slucaj, koji: usize) -> Pitanje {
    let l: Vec<&str> = include_str!("podaci/redosled.txt").lines().collect();
    let d: Vec<&str> = l[koji % l.len()].split('|').collect();
    let mut k: Vec<usize> = (0..5).collect();
    while k.windows(2).all(|w| w[0] < w[1]) {
        r.promesaj(&mut k);
    }
    let ponude = k.iter().enumerate().map(|(i, j)| Ponuda { p: (112.0, 48.0 + 44.0 * i as f32, 301.0, 38.0), tekst: d[1 + j].into(), slika: vec![] }).collect();
    let mut redom: Vec<usize> = (0..5).map(|j| k.iter().position(|i| *i == j).unwrap()).collect();
    let tacan = redom.remove(0);
    Pitanje { tekst: format!("Klikni redom: {}", malo_prvo(d[0])), ponude, tacan, redom, objasnjenje: d[1..].join(" – "), ..Pitanje::default() }
}
fn malo_prvo(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |p| p.to_lowercase().chain(c).collect())
}
/// Ista melodija dvaput, a drugi put je jedan ton promenjen.
fn sluh(r: &mut Slucaj, krug: u32) -> Pitanje {
    let n = 4 + (krug / 4) as usize;
    let korak = 0.48;
    let mut a: Vec<usize> = vec![r.br(6)];
    while a.len() < n {
        let t = r.br(6);
        if t != a[a.len() - 1] {
            a.push(t);
        }
    }
    let tacan = r.br(n);
    // u prvim krugovima razlika je velika, a kasnije samo jedan ton
    let mut b = a.clone();
    while b[tacan].abs_diff(a[tacan]) < if krug < 4 { 2 } else { 1 } {
        b[tacan] = r.br(6);
    }
    let druga = 0.6 + n as f32 * korak + 0.9;
    let tonovi: Vec<(f32, u8)> = a.iter().enumerate().map(|(i, t)| (0.6 + i as f32 * korak, *t as u8)).chain(b.iter().enumerate().map(|(i, t)| (druga + i as f32 * korak, *t as u8))).collect();
    let mesta = red(n, 116.0, 62.0, 62.0, 14.0);
    let s = mesta.iter().map(|p| slika("KLIK_T", p.0, p.1, p.2, p.3)).collect();
    let ponude = mesta.iter().enumerate().map(|(i, p)| Ponuda { p: *p, tekst: (i + 1).to_string(), slika: vec![] }).collect();
    Pitanje { tekst: "Koji ton je drugi put drugačiji?".into(), slika: s, nestaje: druga + n as f32 * korak + 0.2, ponude, tacan, objasnjenje: format!("Promenjen je {}. ton.", tacan + 1), tonovi, ..Pitanje::default() }
}
/// Uputstvo se prati u glavi: kreni od strelice, idi pravo, skreni... gde se stize?
fn put(r: &mut Slucaj, krug: u32) -> Pitanje {
    const SMER: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
    let (sir, vis, k) = (9, 6, 33.0);
    let u_polju = |p: (i32, i32)| (0..sir).contains(&p.0) && (0..vis).contains(&p.1);
    let koraka = 3 + (krug / 3).min(3) as usize;
    let (start, prvi, uputstvo, staze) = loop {
        let (start, prvi) = ((r.br(9) as i32, r.br(6) as i32), r.br(4));
        let ide = |v: &[(i32, usize)]| {
            let (mut p, mut s) = (start, prvi);
            for (d, skreni) in v {
                s = (s + skreni) % 4;
                p = (p.0 + SMER[s].0 * d, p.1 + SMER[s].1 * d);
                if !u_polju(p) {
                    return None;
                }
            }
            Some(p)
        };
        let v: Vec<(i32, usize)> = (0..koraka).map(|i| (1 + r.br(4) as i32, if i == 0 { 0 } else { [1, 3][r.br(2)] })).collect();
        let Some(cilj) = ide(&v) else { continue };
        // pogresni ciljevi: jedno skretanje na drugu stranu ili korak vise ili manje
        let mut c = vec![cilj];
        let mut moguci = vec![];
        for i in 0..koraka {
            for (d, o) in [(0, 2), (1, 0), (-1, 0)] {
                let mut w = v.clone();
                w[i] = (w[i].0 + d, (w[i].1 + if i > 0 { o } else { 0 }) % 4);
                moguci.extend(ide(&w));
            }
        }
        r.promesaj(&mut moguci);
        moguci.iter().for_each(|m| {
            if c.len() < 4 && !c.contains(m) && *m != start {
                c.push(*m);
            }
        });
        if c.len() == 4 && cilj != start {
            break (start, prvi, v, c);
        }
    };
    let (x0, y0) = (16.0, 62.0);
    let polje = |p: (i32, i32)| (x0 + p.0 as f32 * k, y0 + p.1 as f32 * k, k, k);
    let mut s = vec![Crtez::Boja([90, 60, 130], x0 - 3.0, y0 - 3.0, sir as f32 * k + 5.0, vis as f32 * k + 5.0)];
    for y in 0..vis {
        for x in 0..sir {
            let p = polje((x, y));
            s.push(Crtez::Boja(if (x + y) % 2 == 0 { [255, 250, 226] } else { [232, 222, 246] }, p.0, p.1, p.2 - 1.0, p.3 - 1.0));
        }
    }
    let p = polje(start);
    s.push(Crtez::Boja([255, 205, 40], p.0, p.1, p.2 - 1.0, p.3 - 1.0));
    s.push(slika(["PUT_GORE", "PUT_DESNO", "PUT_DOLE", "PUT_LEVO"][prvi], p.0 + 3.0, p.1 + 3.0, k - 7.0, k - 7.0));
    for (i, (d, skreni)) in uputstvo.iter().enumerate() {
        let t = match skreni {
            1 => format!("{}. desno pa {d}", i + 1),
            3 => format!("{}. levo pa {d}", i + 1),
            _ => format!("{}. pravo {d}", i + 1),
        };
        natpis(&mut s, &t, 332.0, 62.0 + 32.0 * i as f32, 27.0, CRV);
    }
    let (o, tacan) = izmesaj(r, &staze);
    let ponude = o.iter().enumerate().map(|(i, c)| {
        let p = polje(*c);
        let p = (p.0 + 2.0, p.1 + 2.0, k - 5.0, k - 5.0);
        let mut v = vec![];
        sredina(&mut v, ["A", "B", "C", "D"][i], p, 27.0, LJUB);
        Ponuda { p, tekst: String::new(), slika: v }
    }).collect();
    Pitanje { tekst: "Prati uputstvo od strelice. Gde stižeš?".into(), slika: s, ponude, tacan, objasnjenje: format!("Stiže se na polje {}. Levo i desno su iz ugla strelice.", ["A", "B", "C", "D"][tacan]), ..Pitanje::default() }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Izjava {
    NisamJa,
    Kriv(usize),
    NijeKriv(usize),
    Laze(usize),
    Istina(usize),
}
/// Ime, slika i da li je zensko, zbog oblika reci.
const LJUDI: [(&str, &str, bool); 4] = [("Goran", "LIK_M1", false), ("Ana", "LIK_Z1", true), ("Marko", "LIK_M2", false), ("Jelena", "LIK_Z2", true)];
/// Svi moguci krivci ako tacno `lazova` osoba laze.
fn krivci(s: &[Izjava; 4], lazova: u32) -> Vec<usize> {
    (0..4)
        .filter(|k| {
            (0..16u32).any(|ist| {
                4 - ist.count_ones() == lazova
                    && (0..4).all(|i| {
                        let t = |j: usize| ist >> j & 1 == 1;
                        let tvrdi = match s[i] {
                            Izjava::NisamJa => *k != i,
                            Izjava::Kriv(j) => *k == j,
                            Izjava::NijeKriv(j) => *k != j,
                            Izjava::Laze(j) => !t(j),
                            Izjava::Istina(j) => t(j),
                        };
                        tvrdi == t(i)
                    })
            })
        })
        .collect()
}
fn lazovi(r: &mut Slucaj, krug: u32) -> Pitanje {
    let (s, lazova, krivac) = loop {
        let s: [Izjava; 4] = std::array::from_fn(|i| {
            let j = (i + 1 + r.br(3)) % 4;
            match r.br(if krug < 3 { 5 } else { 8 }) {
                0 => Izjava::NisamJa,
                1 | 2 => Izjava::Kriv(j),
                3 | 4 => Izjava::NijeKriv(j),
                5 | 6 => Izjava::Laze(j),
                _ => Izjava::Istina(j),
            }
        });
        let lazova = if r.br(2) == 0 { 1 } else { 3 };
        let k = krivci(&s, lazova);
        let razlicite = (0..4).all(|i| (0..i).all(|j| s[i] != s[j] || s[i] == Izjava::NisamJa)) && s.iter().filter(|x| **x == Izjava::NisamJa).count() < 3;
        if k.len() == 1 && razlicite {
            break (s, lazova, k[0]);
        }
    };
    let kaze = |i: usize| {
        let (kriv, l) = (|j: usize| if LJUDI[j].2 { "uzela" } else { "uzeo" }, |j: usize| LJUDI[j].0);
        match s[i] {
            Izjava::NisamJa => format!("Ja nisam {} kliker!", kriv(i)),
            Izjava::Kriv(j) => format!("Kliker je {} {}.", kriv(j), l(j)),
            Izjava::NijeKriv(j) => format!("{} nije {} kliker.", l(j), kriv(j)),
            Izjava::Laze(j) => format!("{} laže.", l(j)),
            Izjava::Istina(j) => format!("{} govori istinu.", l(j)),
        }
    };
    let ponude = (0..4)
        .map(|i| {
            let p = (40.0, 62.0 + 51.0 * i as f32, 445.0, 46.0);
            let mut v = vec![slika(LJUDI[i].1, p.0 + 8.0, p.1 + 3.0, 40.0, 40.0)];
            natpis(&mut v, LJUDI[i].0, p.0 + 60.0, p.1 + 10.0, 23.0, CRV);
            natpis(&mut v, &format!("„{}“", kaze(i)), p.0 + 140.0, p.1 + 10.0, 23.0, LJUB);
            Ponuda { p, tekst: String::new(), slika: v }
        })
        .collect();
    let t = if lazova == 1 { "Samo jedna osoba laže. Ko je uzeo kliker?" } else { "Samo jedna osoba govori istinu. Ko je uzeo kliker?" };
    Pitanje { tekst: t.into(), slika: vec![], nestaje: 0.0, ponude, tacan: krivac, objasnjenje: format!("Kliker je kod osobe {}.", LJUDI[krivac].0), ..Pitanje::default() }
}

// ------------------------------------------------------------ tok igre

impl Krugovi {
    pub fn nova(v: Vrsta, seme: u64, zadatak: bool) -> Self {
        let mut r = Slucaj::new(seme);
        // u jednom zadatku tezina je nasumicna
        let krug = if zadatak { r.br(8) as u32 } else { 0 };
        let q = Self::pitanje(v, &mut r, seme, krug);
        Krugovi { v, r, seme, zadatak, q, krug: 0, bodovi: 0, t: 0.0, izbor: None, pogresni: vec![], slozeni: vec![], pauza: 0.0, kraj: false, otkriveno: false, nad: None, zvuk: 0 }
    }
    fn pitanje(v: Vrsta, r: &mut Slucaj, seme: u64, krug: u32) -> Pitanje {
        // uzastopni krugovi idu kroz spisak redom, da se nista ne ponovi u istoj igri
        let koji = (seme % 1009) as usize + krug as usize;
        match v {
            Niz => niz(r, krug),
            Uljez => uljez(r, koji * 23),
            Figura => figura(r, krug),
            Papir => papir(r, krug),
            Boje => boje(r),
            Poslovice => poslovice(r, koji * 17),
            Procena => procena(r, krug),
            Lazovi => lazovi(r, krug),
            Oseti => oseti(r, koji * 7),
            Zagonetke => zagonetke(r, koji * 7),
            Redosled => redosled(r, koji * 7),
            Sluh => sluh(r, krug),
            Put => put(r, krug),
            Znanje => znanje(r, koji * 17),
        }
    }
    fn vidi_sliku(&self) -> bool {
        self.q.nestaje == 0.0 || self.t < self.q.nestaje || self.pauza > 0.0
    }
    fn bira(&self) -> bool {
        !self.kraj && self.pauza <= 0.0 && (self.q.nestaje == 0.0 || self.t >= self.q.nestaje)
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        self.bira().then(|| (0..self.q.ponude.len()).find(|i| !self.pogresni.contains(i) && !self.slozeni.contains(i) && u(self.q.ponude[*i].p, x, y))).flatten()
    }
    fn dalje(&mut self) -> Ishod {
        self.krug += 1;
        if self.krug >= self.v.krugova(self.zadatak) {
            self.kraj = true;
            self.krug -= 1;
            return Ishod::Reseno;
        }
        self.q = Self::pitanje(self.v, &mut self.r, self.seme, self.krug);
        (self.izbor, self.t, self.nad) = (None, 0.0, None);
        self.pogresni.clear();
        self.slozeni.clear();
        Ishod::Nista
    }
    fn izaberi(&mut self, i: usize) -> Ishod {
        self.izbor = Some(i);
        let (sat, naj) = self.v.sat();
        if i == self.q.tacan && !self.q.redom.is_empty() {
            self.slozeni.push(i);
            self.pogresni.clear();
            self.q.tacan = self.q.redom.remove(0);
            (self.izbor, self.zvuk) = (None, zvuk::PLOCICA);
            return Ishod::Potez;
        }
        if i == self.q.tacan {
            let udeo = 1.0 - ((self.t - self.q.nestaje) / sat).clamp(0.0, 1.0);
            self.bodovi += (naj + 1) / 2 + ((naj / 2) as f32 * (udeo * 1.25).min(1.0)).round() as u32;
            self.zvuk = zvuk::TACNO;
            if self.zadatak {
                return self.dalje_odmah();
            }
            self.pauza = if self.v == Boje { 0.25 } else { 1.0 };
            return Ishod::Potez;
        }
        self.zvuk = zvuk::NETACNO;
        if self.zadatak {
            self.pogresni.push(i);
            self.kraj = true;
            return Ishod::Propalo;
        }
        self.pauza = if self.v == Boje { 0.7 } else { 2.6 };
        Ishod::NeMoze
    }
    fn dalje_odmah(&mut self) -> Ishod {
        match self.dalje() {
            Ishod::Nista => Ishod::Potez,
            i => i,
        }
    }
}
impl Zadatak for Krugovi {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        vec![(K::Strelice, "biraj odgovor"), (K::Ok, "odgovori")]
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        self.nadji(x, y).map_or(Ishod::Nista, |i| self.izaberi(i))
    }
    fn mis(&mut self, x: f32, y: f32) {
        self.nad = self.nadji(x, y);
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.nadji(x, y).is_some()
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        if !self.bira() {
            return Ishod::Nista;
        }
        let dostupne: Vec<(usize, Polje)> = self
            .q
            .ponude
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.pogresni.contains(i) && !self.slozeni.contains(i))
            .map(|(i, p)| (i, p.p))
            .collect();
        match t {
            Taster::Slovo(c @ '1'..='9') => {
                let i = c as usize - '1' as usize;
                if dostupne.iter().any(|(d, _)| *d == i) { self.izaberi(i) } else { Ishod::Nista }
            }
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.nad = pomeri_fokus(&dostupne, self.nad, dx, dy);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => {
                let i = self.nad.filter(|n| dostupne.iter().any(|(d, _)| d == n)).or_else(|| dostupne.first().map(|x| x.0));
                match i {
                    Some(i) => self.izaberi(i),
                    None => Ishod::Nista,
                }
            }
            _ => Ishod::Nista,
        }
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        if self.kraj {
            return Ishod::Nista;
        }
        if self.pauza > 0.0 {
            self.pauza -= dt;
            if self.pauza <= 0.0 {
                self.zvuk = 0;
                return self.dalje();
            }
            return Ishod::Nista;
        }
        let pre = self.t;
        self.t += dt;
        if let Some((_, ton)) = self.q.tonovi.iter().find(|(s, _)| pre < *s && *s <= self.t) {
            self.zvuk = zvuk::TON + ton;
            return Ishod::Izbor;
        }
        if !self.zadatak && self.t > self.v.sat().0 + self.q.nestaje {
            self.pauza = if self.v == Boje { 0.7 } else { 2.6 };
            self.zvuk = zvuk::NETACNO;
            return Ishod::NeMoze;
        }
        Ishod::Nista
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        if self.pauza > 0.0 {
            return match self.izbor {
                Some(i) if i == self.q.tacan => "Tačno!".into(),
                Some(_) => "Nije tačno.".into(),
                None => "Vreme je isteklo.".into(),
            };
        }
        if let Some((_, _)) = self.q.tonovi.first().filter(|_| !self.bira() && !self.kraj) {
            return if self.t < self.q.tonovi[self.q.ponude.len()].0 - 0.4 { "Slušaj prvi put...".into() } else { "Slušaj drugi put...".into() };
        }
        if self.zadatak && self.v.krugova(true) == 1 { String::new() } else { format!("Pitanje {} od {}", self.krug + 1, self.v.krugova(self.zadatak)) }
    }
    fn reseno(&self) -> bool {
        self.kraj && (!self.zadatak || self.izbor == Some(self.q.tacan))
    }
    fn rezultat(&self) -> u32 {
        self.bodovi
    }
    fn nastavi(&mut self) {
        (self.kraj, self.izbor, self.t) = (false, None, 0.0);
    }
    fn otkrij(&mut self) {
        (self.otkriveno, self.kraj) = (true, true);
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        m.slika(o, self.v.tabla(), (0.0, 0.0, SIRINA, VISINA));
        m.tekst(o, &self.q.tekst, (14.0, 12.0, 497.0, 30.0), 25.0, LJUB);
        if self.vidi_sliku() || self.otkriveno {
            m.nacrtaj(o, &self.q.slika);
        }
        if let Some(i) = self.q.tonovi.iter().position(|(s, _)| self.t >= *s && self.t < s + 0.36).filter(|_| self.pauza <= 0.0 && !self.kraj) {
            let n = self.q.ponude.len();
            let p = self.q.ponude[i % n].p;
            m.slika(o, "SJAJ", (p.0 - 18.0, p.1 - 18.0, p.2 + 36.0, p.3 + 36.0));
            m.slika(o, if i < n { "KLIK_B" } else { "KLIK_Y" }, (p.0 - 3.0, p.1 - 3.0, p.2 + 6.0, p.3 + 6.0));
        }
        let kaze = self.otkriveno || !self.zadatak && (self.pauza > 0.0 || self.kraj);
        if self.bira() || kaze {
            for (i, p) in self.q.ponude.iter().enumerate() {
                let tacna = kaze && i == self.q.tacan || self.slozeni.contains(&i);
                let losa = self.pogresni.contains(&i) || kaze && self.izbor == Some(i) && !tacna;
                if p.tekst.is_empty() {
                    let b = if tacna { [30, 190, 80] } else if losa { [220, 40, 60] } else if self.nad == Some(i) { [255, 200, 0] } else { [90, 60, 130] };
                    let d = if tacna || losa || self.nad == Some(i) { 4.0 } else { 1.5 };
                    m.boja(o, b, (p.p.0 - d, p.p.1 - d, p.p.2 + 2.0 * d, p.p.3 + 2.0 * d));
                    m.boja(o, [255, 253, 244], p.p);
                    m.nacrtaj(o, &p.slika);
                } else {
                    let b = if tacna { "ZEL" } else if losa { "CRV" } else if self.nad == Some(i) { "ZUT" } else { "PLA" };
                    m.dugme(o, p.p, &p.tekst, (p.p.3 * 0.56).min(26.0), b);
                }
                if losa {
                    m.slika(o, "KRSTIC", (p.p.0 + p.p.2 - 24.0, p.p.1 - 6.0, 30.0, 30.0));
                }
            }
        }
        if kaze && !self.q.objasnjenje.is_empty() {
            m.boja(o, [255, 252, 240], (8.0, 270.0, 509.0, 24.0));
            m.tekst(o, &self.q.objasnjenje, (14.0, 270.0, 497.0, 24.0), 18.0, CRV);
        } else if !self.zadatak && !self.kraj && self.pauza <= 0.0 {
            // sat ovog kruga
            let d = 1.0 - ((self.t - self.q.nestaje).max(0.0) / self.v.sat().0).clamp(0.0, 1.0);
            m.boja(o, [120, 100, 150], (30.0, 282.0, 465.0, 7.0));
            m.boja(o, if d > 0.3 { [40, 190, 90] } else { [235, 50, 60] }, (31.0, 283.0, 463.0 * d, 5.0));
        }
        if self.kraj && !self.zadatak {
            m.boja(o, [60, 30, 90], (130.0, 100.0, 265.0, 92.0));
            m.boja(o, [255, 252, 240], (133.0, 103.0, 259.0, 86.0));
            m.tekst(o, "Kraj igre", (133.0, 108.0, 259.0, 36.0), 30.0, CRV);
            m.tekst(o, &format!("Osvojeno bodova: {}", self.bodovi), (133.0, 148.0, 259.0, 32.0), 25.0, LJUB);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    pub const SVE: [Vrsta; 14] = [Niz, Uljez, Figura, Papir, Boje, Poslovice, Procena, Lazovi, Oseti, Zagonetke, Redosled, Sluh, Put, Znanje];
    #[test]
    fn pitanja_su_ispravna() {
        for v in SVE {
            for seme in 0..400u64 {
                let q = Krugovi::pitanje(v, &mut Slucaj::new(seme), seme, seme as u32 % 10);
                assert!(q.tacan < q.ponude.len() && q.ponude.len() >= 3, "{v:?} {seme}");
                for (i, a) in q.ponude.iter().enumerate() {
                    assert!(a.p.0 >= 4.0 && a.p.0 + a.p.2 <= 521.0 && a.p.1 + a.p.3 <= 270.0, "{v:?} {:?}", a.p);
                    assert!(q.ponude[..i].iter().all(|b| a.p != b.p));
                    // crteze poredimo bez polozaja, jer je svaki u svom polju
                    let oblik = |p: &Ponuda| p.slika.iter().map(|c| { let mut c = c.clone(); c.pomeri(-p.p.0, -p.p.1); format!("{c:?}") }).collect::<Vec<_>>();
                    assert!(q.ponude[..i].iter().all(|b| a.tekst != b.tekst || oblik(a) != oblik(b)), "{v:?} {seme}: dve iste ponude");
                }
            }
        }
    }
    #[test]
    fn lazovi_imaju_jedno_resenje() {
        // Ana: kriv je Goran; Goran: nisam ja; Marko: Ana laze; Jelena: Marko nije kriv. Laze samo Ana -> kriv je neko drugi, vise mogucnosti
        let s = [Izjava::NisamJa, Izjava::Kriv(0), Izjava::Laze(1), Izjava::NijeKriv(2)];
        assert_eq!(krivci(&s, 1), [1, 3]);
        assert_eq!(krivci(&[Izjava::Kriv(2), Izjava::NisamJa, Izjava::NisamJa, Izjava::NisamJa], 1), [0, 2]);
    }
    #[test]
    fn cela_igra_i_jedan_zadatak() {
        for v in SVE {
            let mut k = Krugovi::nova(v, 7, false);
            let mut n = 0;
            loop {
                n += 1;
                assert!(n < 5000);
                if k.bira() {
                    let p = k.q.ponude[k.q.tacan].p;
                    assert!(k.moze(p.0 + 5.0, p.1 + 5.0));
                    k.klik(p.0 + 5.0, p.1 + 5.0);
                }
                if k.napred(0.1) == Ishod::Reseno {
                    break;
                }
            }
            assert!(k.reseno() && k.rezultat() >= 95, "{v:?} {}", k.rezultat());
            // u igri vise igraca greska prekida zadatak, a sledeci igrac nema vise tu ponudu
            let mut z = Krugovi::nova(v, 8, true);
            z.napred(12.0);
            if v == Sluh {
                (0..80).for_each(|_| _ = z.napred(0.1));
            }
            let los = (z.q.tacan + 1) % z.q.ponude.len();
            let p = z.q.ponude[los].p;
            assert_eq!(z.klik(p.0 + 5.0, p.1 + 5.0), Ishod::Propalo);
            assert!(!z.reseno() && !z.moze(p.0 + 5.0, p.1 + 5.0));
            z.nastavi();
            z.napred(12.0);
            assert!(!z.moze(p.0 + 5.0, p.1 + 5.0));
            for _ in 0..v.krugova(true) + z.q.redom.len() as u32 {
                let p = z.q.ponude[z.q.tacan].p;
                z.klik(p.0 + 5.0, p.1 + 5.0);
            }
            assert!(z.reseno(), "{v:?}");
        }
    }
    #[test]
    fn sluh_ima_tacno_jedan_promenjen_ton() {
        for seme in 0..300 {
            let q = sluh(&mut Slucaj::new(seme), seme as u32 % 10);
            let n = q.ponude.len();
            let v: Vec<usize> = (0..n).filter(|i| q.tonovi[*i].1 != q.tonovi[n + i].1).collect();
            assert_eq!(v, [q.tacan]);
        }
        // svaki ton se zaista cuje
        let mut k = Krugovi::nova(Sluh, 5, false);
        let n = k.q.tonovi.len();
        assert_eq!((0..600).filter(|_| !k.bira() && k.napred(1.0 / 60.0) == Ishod::Izbor).count(), n);
    }
    #[test]
    fn stoji_i_na_vreme() {
        let mut k = Krugovi::nova(Uljez, 3, false);
        (0..400).for_each(|_| { k.napred(0.6); });
        assert!(k.reseno() && k.rezultat() == 0);
    }
}
