//! Slika starog televizora, racunata kao kod pravog uredjaja: prvo signal (razlivanje boje, sum, drhtanje),
//! pa cev (zrak koji pise linije, maska fosfora, zakrivljeno staklo, odsjaj i dogorevanje).
//! Racuna se u linearnom svetlu, jednom po kadru snimka.

/// Koliko vrsta slike postoji, zajedno sa iskljucenom.
pub const VRSTA: u8 = 7;

#[derive(Clone, Copy, PartialEq)]
enum Maska {
    Nema,
    /// uspravne trake fosfora i dve vodoravne zice koje ih drze
    Trake,
    /// proreza u redovima pomerenim za pola koraka
    Prorezi,
    /// tackice u trouglovima
    Tacke,
}
#[derive(Clone, Copy)]
struct Osobine {
    maska: Maska,
    /// koliko maska zatamni tudju boju, 0..1
    jacina_maske: f32,
    /// dubina tamnog razmaka izmedju linija, 0..1
    linije: f32,
    /// izbocenost stakla
    krivina: f32,
    /// svetlost koja se rasprsi po staklu
    odsjaj: f32,
    /// deo prethodne slike koji jos svetli (crvena, zelena, plava)
    trag: [f32; 3],
    /// koliko su ivice tamnije
    vinjeta: f32,
    /// razmak crvene i plave slike ka ivicama, u delovima sirine
    razmak_boja: f32,
    /// zamucenje boje i svetline u signalu, u delovima sirine
    boja: f32,
    svetlina: f32,
    /// tackice koje puze uz ostre prelaze boje
    puzanje: f32,
    sum: f32,
    /// drhtanje linija u delovima sirine
    drhtanje: f32,
    /// slaba slika pomerena udesno, od odbijenog talasa
    duh: f32,
    zasicenje: f32,
    traka: bool,
}
const CISTO: Osobine = Osobine { maska: Maska::Nema, jacina_maske: 0.0, linije: 0.0, krivina: 0.0, odsjaj: 0.0, trag: [0.0; 3], vinjeta: 0.0, razmak_boja: 0.0, boja: 0.0, svetlina: 0.0, puzanje: 0.0, sum: 0.0, drhtanje: 0.0, duh: 0.0, zasicenje: 1.0, traka: false };
fn osobine(vrsta: u8) -> Osobine {
    match vrsta {
        // blago
        1 => Osobine { maska: Maska::Prorezi, jacina_maske: 0.16, linije: 0.28, krivina: 0.012, odsjaj: 0.05, vinjeta: 0.12, ..CISTO },
        // trinitron: ravna po visini, ostra, sa uspravnim trakama
        2 => Osobine { maska: Maska::Trake, jacina_maske: 0.42, linije: 0.62, krivina: 0.018, odsjaj: 0.10, trag: [0.10, 0.12, 0.06], vinjeta: 0.16, boja: 0.006, ..CISTO },
        // stari televizor iz dnevne sobe na antenski ulaz
        3 => Osobine { maska: Maska::Prorezi, jacina_maske: 0.40, linije: 0.50, krivina: 0.055, odsjaj: 0.18, trag: [0.18, 0.22, 0.10], vinjeta: 0.34, razmak_boja: 0.0022, boja: 0.014, svetlina: 0.0022, puzanje: 0.045, sum: 0.012, zasicenje: 1.12, ..CISTO },
        // studijski monitor: vrlo ostre linije
        4 => Osobine { maska: Maska::Tacke, jacina_maske: 0.26, linije: 0.88, krivina: 0.010, odsjaj: 0.07, trag: [0.05, 0.06, 0.03], vinjeta: 0.08, ..CISTO },
        // losa antena
        5 => Osobine { maska: Maska::Prorezi, jacina_maske: 0.36, linije: 0.46, krivina: 0.055, odsjaj: 0.18, trag: [0.18, 0.22, 0.10], vinjeta: 0.36, razmak_boja: 0.0026, boja: 0.022, svetlina: 0.004, puzanje: 0.08, sum: 0.085, drhtanje: 0.0035, duh: 0.16, zasicenje: 0.82, ..CISTO },
        // vhs kaseta
        6 => Osobine { maska: Maska::Prorezi, jacina_maske: 0.32, linije: 0.42, krivina: 0.040, odsjaj: 0.16, trag: [0.16, 0.20, 0.10], vinjeta: 0.28, razmak_boja: 0.0016, boja: 0.034, svetlina: 0.0055, puzanje: 0.0, sum: 0.030, drhtanje: 0.0022, zasicenje: 0.92, traka: true, ..CISTO },
        _ => CISTO,
    }
}

/// Brz slucajan broj 0..1 iz tri broja; isti ulaz daje isti izlaz.
fn sum(a: u32, b: u32, c: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA77) ^ c.wrapping_mul(0xC2B2AE3D);
    x = (x ^ x >> 15).wrapping_mul(0x2C1B3C6D);
    x = (x ^ x >> 12).wrapping_mul(0x297A2D39);
    (x ^ x >> 15) as f32 / u32::MAX as f32
}
/// Pokretni prosek duz reda, dva prolaza: priblizno Gausovo zamucenje. Posledica je i pomeraj udesno za `kasni`.
fn zamuti_red(r: &mut [f32], radi: &mut Vec<f32>, sirina: f32, kasni: f32) {
    let n = r.len();
    let p = (sirina * n as f32 / 2.0).round() as usize;
    let k = (kasni * n as f32).round() as usize;
    if p == 0 && k == 0 {
        return;
    }
    for prolaz in 0..2 {
        radi.clear();
        let mut z = 0.0;
        radi.push(0.0);
        radi.extend(r.iter().map(|v| {
            z += v;
            z
        }));
        let pomak = if prolaz == 0 { k } else { 0 };
        for (x, v) in r.iter_mut().enumerate() {
            let c = x.saturating_sub(pomak);
            let (a, b) = (c.saturating_sub(p), (c + p + 1).min(n));
            *v = (radi[b] - radi[a]) / (b - a) as f32;
        }
    }
}

pub struct Crt {
    pub vrsta: u8,
    pub w: usize,
    pub h: usize,
    /// visina jednog reda fosfora u pikselima ekrana
    zrno: usize,
    kadar: u32,
    /// slika koja jos dogoreva
    trag: Vec<f32>,
    /// linearno svetlo signala, pa njegova sitna zamucena verzija za odsjaj
    signal: Vec<[f32; 3]>,
    izlaz: Vec<u8>,
    u_svetlo: Vec<f32>,
    u_bajt: Vec<u8>,
    /// za svaki piksel: polozaj na slici (0..1) i zatamnjenje ka ivici
    mapa: Vec<[f32; 3]>,
    /// sjaj linije po udaljenosti od njene sredine i svetlini
    zrak: Vec<f32>,
}
/// Isti televizor za slabije uredjaje: umesto racuna za svaku tacku kartica pomnozi snimak ovom slikom.
pub struct Maska2 {
    /// neprovidna slika kojom se mnozi, velicine prikaza
    pub px: Vec<u8>,
    /// koliko snimak treba posvetliti da ne potamni
    pub svetlo: f32,
    pub zasicenje: f32,
    /// jacina suma i druge, pomerene slike
    pub sum: f32,
    pub duh: f32,
}
/// Koliko snimak treba posvetliti i zasititi uz masku ove vrste.
pub fn dodatak(vrsta: u8) -> (f32, f32) {
    let o = osobine(vrsta);
    if vrsta == 0 { (1.0, 1.0) } else { (1.0 + 0.30 * o.linije + 0.34 * o.jacina_maske, o.zasicenje) }
}
pub fn maska(vrsta: u8, w: usize, h: usize, visina_ekrana: usize) -> Maska2 {
    let o = osobine(vrsta);
    let zrno = ((visina_ekrana as f32 / 1080.0).round() as usize).max(1);
    let korak = (h as f32 / 240.0).max(3.0 * zrno as f32);
    let korak = h as f32 / (h as f32 / korak).round().max(1.0);
    let nizak = 1.0 - o.jacina_maske;
    let mut px = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let faza = (y as f32 + 0.5) / korak;
        let d = (faza - faza.floor() - 0.5).abs() * 2.0;
        let linija = 1.0 - o.linije * (1.0 - (-(d / 0.72).powi(2) * 1.6).exp());
        let ny = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
        for x in 0..w {
            let nx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
            let (kx, ky) = (nx * (1.0 + o.krivina * ny * ny), ny * (1.0 + o.krivina * 1.25 * nx * nx));
            let r = (kx * kx).powi(8) + (ky * ky).powi(8);
            let unutra = if vrsta == 0 { 1.0 } else { ((1.0 - r) * 14.0).clamp(0.0, 1.0) };
            let tama = unutra * (1.0 - o.vinjeta * 0.5 * (kx * kx + ky * ky) * (0.35 + 0.65 * (kx * kx).max(ky * ky)));
            let (mx, my) = (x / zrno, y / zrno);
            let boja = if o.maska == Maska::Tacke { (mx + (my / 2 % 2)) % 3 } else { mx % 3 };
            let zazor = o.maska == Maska::Prorezi && (my + if mx % 6 >= 3 { 3 } else { 0 }) % 6 == 5;
            for c in 0..3 {
                let m = if o.maska == Maska::Nema || c == boja { 1.0 } else { nizak } * if zazor { 1.0 - 0.7 * o.jacina_maske } else { 1.0 };
                px.push(((m * linija * tama).max(0.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8);
            }
            px.push(255);
        }
    }
    let (svetlo, zasicenje) = dodatak(vrsta);
    Maska2 { px, svetlo, zasicenje, sum: o.sum, duh: o.duh }
}

const FAZA: usize = 64;
const SVETLINA: usize = 128;
const ODSJAJ: (usize, usize) = (40, 30);

impl Crt {
    /// Sum i drhtanje se vide i dok snimak stoji, pa takve vrste traze novu sliku i bez novog kadra.
    pub fn treperi(vrsta: u8) -> bool {
        osobine(vrsta).drhtanje > 0.0
    }
    /// `visina_ekrana` odredjuje krupnocu fosfora: na 4K ekranu je zrno duplo vece.
    pub fn novi(vrsta: u8, w: usize, h: usize, visina_ekrana: usize) -> Crt {
        let u_svetlo = (0..1024).map(|i| (i as f32 / 1023.0).powf(2.4)).collect();
        let u_bajt = (0..4096).map(|i| ((i as f32 / 4095.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8).collect();
        let o = osobine(vrsta);
        let mut mapa = Vec::with_capacity(w * h);
        for y in 0..h {
            let ny = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
            for x in 0..w {
                let nx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
                // izboceno staklo: ivice slike beze ka uglovima
                let (kx, ky) = (nx * (1.0 + o.krivina * ny * ny), ny * (1.0 + o.krivina * 1.25 * nx * nx));
                // superelipsa zaobli uglove
                let r = (kx * kx).powi(8) + (ky * ky).powi(8);
                let unutra = if vrsta == 0 { 1.0 } else { ((1.0 - r) * 14.0).clamp(0.0, 1.0) };
                let tama = unutra * (1.0 - o.vinjeta * 0.5 * (kx * kx + ky * ky) * (0.35 + 0.65 * (kx * kx).max(ky * ky)));
                mapa.push([(kx + 1.0) * 0.5, (ky + 1.0) * 0.5, tama.max(0.0)]);
            }
        }
        // svetao zrak je siri i skoro popuni razmak; prosek po liniji ostaje tacno 1
        let mut zrak = vec![0f32; FAZA * SVETLINA];
        for (i, red) in zrak.chunks_mut(FAZA).enumerate() {
            let sir = 0.42 + 0.50 * (i as f32 / (SVETLINA - 1) as f32).sqrt();
            red.iter_mut().enumerate().for_each(|(j, v)| *v = 1.0 - o.linije + o.linije * (-(j as f32 / (FAZA - 1) as f32 / sir).powi(2) * 1.6).exp());
            let srednji = red.iter().sum::<f32>() / FAZA as f32;
            red.iter_mut().for_each(|v| *v /= srednji);
        }
        Crt { vrsta, w, h, mapa, zrak, zrno: ((visina_ekrana as f32 / 1080.0).round() as usize).max(1), kadar: 0, trag: vec![0.0; w * h * 3], signal: vec![], izlaz: vec![255; w * h * 4], u_svetlo, u_bajt }
    }
    /// Prima kadar kao Y, U i V (BT.601) i vraca RGBA sliku velicine `w` x `h`.
    pub fn kadar(&mut self, p: &[Vec<u8>; 3], sw: usize, sh: usize) -> &[u8] {
        self.kadar = self.kadar.wrapping_add(1);
        // mutan signal nema toliko sitnih delova, pa je za veliku spicu dovoljna svaka druga tacka
        if osobine(self.vrsta).svetlina > 0.0 && sw > 640 {
            let (w, h) = (sw / 4 * 2, sh / 4 * 2);
            let upola = |i: &[u8], iw: usize, w: usize, h: usize| (0..w * h).map(|k| { let q = k / w * 2 * iw + k % w * 2; ((i[q] as u16 + i[q + 1] as u16 + i[q + iw] as u16 + i[q + iw + 1] as u16 + 2) / 4) as u8 }).collect::<Vec<u8>>();
            let q = [upola(&p[0], sw, w, h), upola(&p[1], sw / 2, w / 2, h / 2), upola(&p[2], sw / 2, w / 2, h / 2)];
            self.napravi_signal(&q, w, h);
            self.napravi_sliku(w, h);
            return &self.izlaz;
        }
        self.napravi_signal(p, sw, sh);
        self.napravi_sliku(sw, sh);
        &self.izlaz
    }
    fn napravi_signal(&mut self, p: &[Vec<u8>; 3], sw: usize, sh: usize) {
        let o = osobine(self.vrsta);
        let k = self.kadar;
        let svetlo = &self.u_svetlo;
        self.signal.resize(sw * sh, [0.0; 3]);
        // antenski sum i trake na kaseti vezani su za linije slike, a ne za piksele snimka
        let linija = (sh as f32 / 240.0).max(1.0);
        let zrno = (sw as f32 / 320.0).max(1.0);
        let tacaka = (sw as f32 / 320.0).max(1.0) * 1.5;
        let niti = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 12);
        let po = sh.div_ceil(niti);
        std::thread::scope(|sc| {
            for (d, komad) in self.signal.chunks_mut(po * sw).enumerate() {
                sc.spawn(move || {
                    let (mut yr, mut ur, mut vr, mut radi) = (vec![0f32; sw], vec![0f32; sw], vec![0f32; sw], vec![]);
                    for (j, red) in komad.chunks_mut(sw).enumerate() {
                        let y = d * po + j;
                        let l = (y as f32 / linija) as u32;
                        let visina = y as f32 / sh as f32;
                        let mut pomak = 0.0;
                        if o.drhtanje > 0.0 {
                            let talas = (visina * 9.0 + k as f32 * 0.21).sin() * 0.45 + (visina * 31.0 - k as f32 * 0.37).sin() * 0.2;
                            pomak = o.drhtanje * (talas + (sum(l, k, 7) - 0.5) * 0.9);
                        }
                        // pri dnu kasete glava menja stranu, pa se slika izvitoperi
                        let glava = if o.traka { ((visina - 0.955) / 0.045).clamp(0.0, 1.0) } else { 0.0 };
                        pomak += glava * glava * (0.05 + 0.03 * sum(l, k, 9));
                        let pomak = (pomak * sw as f32).round() as i32;
                        let (ry, ruv) = (y * sw, y / 2 * (sw / 2));
                        for x in 0..sw {
                            let q = (x as i32 - pomak).clamp(0, sw as i32 - 1) as usize;
                            yr[x] = (p[0][ry + q] as f32 - 16.0) / 219.0;
                            ur[x] = (p[1][ruv + (q / 2).min(sw / 2 - 1)] as f32 - 128.0) / 224.0;
                            vr[x] = (p[2][ruv + (q / 2).min(sw / 2 - 1)] as f32 - 128.0) / 224.0;
                        }
                        if o.duh > 0.0 {
                            let r = sw / 28;
                            for x in (r..sw).rev() {
                                yr[x] += o.duh * (yr[x - r] - yr[x]);
                            }
                        }
                        let ostro = if o.svetlina > 0.0 { yr.clone() } else { vec![] };
                        zamuti_red(&mut yr, &mut radi, o.svetlina, 0.0);
                        if !ostro.is_empty() {
                            // televizor iza zamucenog signala pojacava ivice, pa ostane svetao obris
                            let meko = yr.clone();
                            let mut sire = yr.clone();
                            zamuti_red(&mut sire, &mut radi, o.svetlina * 3.0, o.svetlina);
                            yr.iter_mut().zip(meko.iter().zip(&sire)).for_each(|(v, (a, b))| *v = a + 0.55 * (a - b));
                        }
                        zamuti_red(&mut ur, &mut radi, o.boja, o.boja * 0.35);
                        zamuti_red(&mut vr, &mut radi, o.boja, o.boja * 0.35);
                        // na kaseti povremeno proleti bela crtica gde je sloj ostecen
                        let rupa = o.traka && sum(l, k, 21) > 0.9965;
                        let (rx, rs) = (sum(l, k, 22) * sw as f32, sw as f32 * (0.05 + 0.2 * sum(l, k, 23)));
                        for (x, izlaz) in red.iter_mut().enumerate() {
                            let (mut c, u, v) = (yr[x], ur[x] * o.zasicenje, vr[x] * o.zasicenje);
                            if o.puzanje > 0.0 && x > 1 {
                                let prelaz = (ur[x] - ur[x - 2]).abs() + (vr[x] - vr[x - 2]).abs();
                                let faza = x as f32 / tacaka + (l as f32 + k as f32) * std::f32::consts::PI * 0.5;
                                c += o.puzanje * (prelaz * 26.0).min(1.0) * faza.sin();
                            }
                            if o.sum > 0.0 {
                                let n = sum((x as f32 / zrno) as u32, l, k) - 0.5;
                                c += o.sum * n * (1.0 + 5.0 * glava);
                            }
                            if rupa && x as f32 > rx && (x as f32) < rx + rs {
                                c += 0.5 * (1.0 - (x as f32 - rx) / rs);
                            }
                            let rgb = [c + 1.402 * v, c - 0.344 * u - 0.714 * v, c + 1.772 * u];
                            *izlaz = rgb.map(|q| svetlo[(q.clamp(0.0, 1.0) * 1023.0) as usize]);
                        }
                    }
                });
            }
        });
    }
    fn napravi_sliku(&mut self, sw: usize, sh: usize) {
        let o = osobine(self.vrsta);
        let (w, h, zrno) = (self.w, self.h, self.zrno);
        let signal = &self.signal;
        // sitna zamucena slika: svetlost koja se odbija u debelom staklu
        let (mw, mh) = ODSJAJ;
        let mut mala = vec![[0f32; 3]; mw * mh];
        if o.odsjaj > 0.0 {
            for (i, m) in mala.iter_mut().enumerate() {
                let (x0, y0) = (i % mw * sw / mw, i / mw * sh / mh);
                let (x1, y1) = (((i % mw + 1) * sw / mw).max(x0 + 1), ((i / mw + 1) * sh / mh).max(y0 + 1));
                let mut n = 0.0;
                for y in (y0..y1).step_by(2) {
                    for x in (x0..x1).step_by(2) {
                        (0..3).for_each(|c| m[c] += signal[y * sw + x][c]);
                        n += 1.0;
                    }
                }
                m.iter_mut().for_each(|v| *v /= n);
            }
            for _ in 0..2 {
                let s = mala.clone();
                for (i, m) in mala.iter_mut().enumerate() {
                    let (x, y) = ((i % mw) as i32, (i / mw) as i32);
                    let (mut z, mut n) = ([0f32; 3], 0.0);
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            if (0..mw as i32).contains(&(x + dx)) && (0..mh as i32).contains(&(y + dy)) {
                                let t = 1.0 / (1.0 + (dx * dx + dy * dy) as f32);
                                (0..3).for_each(|c| z[c] += t * s[((y + dy) * mw as i32 + x + dx) as usize][c]);
                                n += t;
                            }
                        }
                    }
                    *m = z.map(|v| v / n);
                }
            }
        }
        let mala = &mala;
        // linija je bar tri piksela, inace bi se umesto pruga videle mrlje
        let linija = (h as f32 / 240.0).max(3.0 * zrno as f32);
        let linija_u_izvoru = sh as f32 / (h as f32 / linija).round().max(1.0);
        let uzmi = |x: f32, y: f32| -> [f32; 3] {
            let (x, y) = (x.clamp(0.0, sw as f32 - 1.001), y.clamp(0.0, sh as f32 - 1.001));
            let (a, b) = (x as usize, y as usize);
            let (fx, fy) = (x - a as f32, y - b as f32);
            let (g, d) = (&signal[b * sw + a..b * sw + a + 2], &signal[(b + 1) * sw + a..(b + 1) * sw + a + 2]);
            let (t0, t1, t2, t3) = ((1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy);
            [0, 1, 2].map(|c| g[0][c] * t0 + g[1][c] * t1 + d[0][c] * t2 + d[1][c] * t3)
        };
        // maska se ponavlja, pa se jednom izracuna mala plocica
        let (kol, red) = match o.maska {
            Maska::Nema => (1, 1),
            Maska::Trake => (3, 1),
            Maska::Prorezi => (6, 6),
            Maska::Tacke => (6, 4),
        };
        let nizak = 1.0 - o.jacina_maske;
        let mut plocica = vec![[1f32; 3]; kol * red];
        for (i, m) in plocica.iter_mut().enumerate() {
            let (x, y) = (i % kol, i / kol);
            let boja = match o.maska {
                Maska::Tacke => (x + if y / 2 % 2 == 1 { 1 } else { 0 }) % 3,
                _ => x % 3,
            };
            let zazor = o.maska == Maska::Prorezi && (y + if x >= 3 { 3 } else { 0 }) % 6 == 5;
            for (c, v) in m.iter_mut().enumerate() {
                *v = if c == boja { 1.0 } else { nizak } * if zazor { 1.0 - 0.7 * o.jacina_maske } else { 1.0 };
            }
        }
        let prosek = plocica.iter().flatten().sum::<f32>() / (3 * kol * red) as f32;
        plocica.iter_mut().flatten().for_each(|v| *v /= prosek);
        let plocica = &plocica;
        let (u_bajt, mapa, zrak, w3) = (&self.u_bajt, &self.mapa, &self.zrak, w * 3);
        let niti = std::thread::available_parallelism().map_or(2, |n| n.get()).clamp(1, 12);
        let po = h.div_ceil(niti);
        let raz = o.razmak_boja * sw as f32;
        std::thread::scope(|sc| {
            for (d, (izlaz, trag)) in self.izlaz.chunks_mut(po * w * 4).zip(self.trag.chunks_mut(po * w3)).enumerate() {
                sc.spawn(move || {
                    for (j, (izlaz, trag)) in izlaz.chunks_mut(w * 4).zip(trag.chunks_mut(w3)).enumerate() {
                        let y = d * po + j;
                        let zica = o.maska == Maska::Trake && (y == h / 3 || y == h * 2 / 3);
                        let maska = &plocica[y / zrno % red * kol..][..kol];
                        for (x, ((izlaz, trag), m)) in izlaz.chunks_exact_mut(4).zip(trag.chunks_exact_mut(3)).zip(&mapa[y * w..]).enumerate() {
                            let [mx, my, tama] = *m;
                            if tama == 0.0 {
                                izlaz[..3].fill(0);
                                continue;
                            }
                            let (u, v) = (mx * sw as f32 - 0.5, my * sh as f32 - 0.5);
                            let mut b = uzmi(u, v);
                            if raz > 0.0 {
                                let k = raz * (mx * 2.0 - 1.0);
                                (b[0], b[2]) = (uzmi(u - k, v)[0], uzmi(u + k, v)[2]);
                            }
                            if o.linije > 0.0 {
                                let faza = (v + 0.5) / linija_u_izvoru;
                                let j = ((faza - faza.floor() - 0.5).abs() * 2.0 * (FAZA - 1) as f32 + 0.5) as usize;
                                b = b.map(|q| q * zrak[(q.clamp(0.0, 1.0) * (SVETLINA - 1) as f32) as usize * FAZA + j]);
                            }
                            let m = &maska[x / zrno % kol];
                            (0..3).for_each(|c| b[c] *= m[c]);
                            if zica {
                                b = b.map(|q| q * 0.72);
                            }
                            if o.odsjaj > 0.0 {
                                let (gx, gy) = ((mx * mw as f32 - 0.5).clamp(0.0, mw as f32 - 1.01), (my * mh as f32 - 0.5).clamp(0.0, mh as f32 - 1.01));
                                let (a, e) = (gx as usize, gy as usize);
                                let (fx, fy) = (gx - a as f32, gy - e as f32);
                                let i = e * mw + a;
                                for c in 0..3 {
                                    let g = mala[i][c] * (1.0 - fx) + mala[i + 1][c] * fx;
                                    let s = mala[i + mw][c] * (1.0 - fx) + mala[i + mw + 1][c] * fx;
                                    b[c] = b[c] * (1.0 - o.odsjaj * 0.4) + o.odsjaj * (g * (1.0 - fy) + s * fy);
                                }
                            }
                            for c in 0..3 {
                                let s = (b[c] * tama).max(trag[c] * o.trag[c]);
                                trag[c] = s;
                                // jaka svetla se meko zasite umesto da se odseku
                                let s = if s > 0.8 { 0.8 + 0.2 * (1.0 - (-(s - 0.8) * 5.0).exp()) } else { s };
                                izlaz[c] = u_bajt[(s * 4095.0).clamp(0.0, 4095.0) as usize];
                            }
                        }
                    }
                });
            }
        });
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn siva(w: usize, h: usize, y: u8) -> [Vec<u8>; 3] {
        [vec![y; w * h], vec![128; w * h / 4], vec![128; w * h / 4]]
    }
    fn prosek(o: &[u8]) -> f32 {
        o.chunks(4).map(|p| (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0).sum::<f32>() / (o.len() / 4) as f32
    }
    #[test]
    fn slika_ne_potamni_i_ostaje_siva() {
        let cisto = |y| prosek(Crt::novi(0, 300, 240, 1080).kadar(&siva(160, 128, y), 160, 128));
        for v in 1..VRSTA {
            for y in [60, 120, 190] {
                let mut c = Crt::novi(v, 300, 240, 1080);
                (0..3).for_each(|_| {
                    c.kadar(&siva(160, 128, y), 160, 128);
                });
                let o = c.kadar(&siva(160, 128, y), 160, 128);
                let (a, b) = (prosek(o), cisto(y));
                assert!(a > b * 0.80 && a < b * 1.12, "vrsta {v} svetlina {y}: {a} prema {b}");
                let zbir = |k: usize| o.chunks(4).map(|p| p[k] as f32).sum::<f32>() / (o.len() / 4) as f32;
                assert!((zbir(0) - zbir(2)).abs() < 6.0, "vrsta {v} boji sivu: {} {}", zbir(0), zbir(2));
            }
        }
    }
    #[test]
    fn brza_maska_ne_potamni_sliku_i_ne_boji_je() {
        for v in 1..VRSTA {
            let m = maska(v, 600, 480, 1080);
            // sredina slike, bez zatamnjenih ivica; srednja siva
            let (mut z, mut n) = ([0f32; 3], 0.0);
            for y in 120..360 {
                for x in 150..450 {
                    (0..3).for_each(|c| z[c] += m.px[(y * 600 + x) * 4 + c] as f32 / 255.0);
                    n += 1.0;
                }
            }
            let z = z.map(|q| q / n * m.svetlo);
            assert!(z.iter().all(|q| (0.86..1.12).contains(q)), "vrsta {v}: {z:?}");
            assert!((z[0] - z[2]).abs() < 0.03, "vrsta {v}: {z:?}");
            assert_eq!(m.px[..4], [0, 0, 0, 255], "ugao cevi je taman");
        }
        assert!(maska(0, 9, 7, 1080).px.iter().all(|p| *p == 255));
    }
    #[test]
    fn sve_velicine_rade() {
        for v in 0..VRSTA {
            for (w, h) in [(1, 1), (9, 8), (161, 129), (613, 491)] {
                assert_eq!(Crt::novi(v, w, h, 2160).kadar(&siva(480, 384, 235), 480, 384).len(), w * h * 4);
            }
        }
    }
    /// Pregled za oko: KLIKERI_CRT=folder KLIKERI_SNIMAK=fajl.klv cargo test --release --lib -- --ignored crt_za_pregled
    #[test]
    #[ignore]
    fn crt_za_pregled() {
        let f = std::env::var("KLIKERI_SNIMAK").expect("KLIKERI_SNIMAK=fajl.klv");
        let dir = std::env::var("KLIKERI_CRT").expect("KLIKERI_CRT=folder");
        let (w, h) = std::env::var("KLIKERI_CRT_V").ok().and_then(|v| v.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((461, 369));
        for v in 0..VRSTA {
            let mut s = crate::video_kodek::Video::otvori(std::fs::read(&f).unwrap()).unwrap();
            let mut c = Crt::novi(v, w, h, 1080);
            let mut t = std::time::Duration::ZERO;
            for i in 0..45 {
                let k = s.sledeci().unwrap();
                if i < 30 {
                    continue;
                }
                let p = std::time::Instant::now();
                let o = c.kadar(&k.p, k.w, k.h);
                t += p.elapsed();
                let mut d = format!("P6 {w} {h} 255\n").into_bytes();
                d.extend(o.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
                std::fs::write(format!("{dir}/{v}.ppm"), d).unwrap();
            }
            println!("vrsta {v}: {:?} po kadru", t / 15);
        }
    }
}
