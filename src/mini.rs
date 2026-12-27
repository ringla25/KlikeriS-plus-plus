//! Mini igre iz igre "Imas li kefalo" istog izdavaca: pravila, klikovi i crtanje.
//! Koordinate polja su na njenoj tabli od 525x300. Meni, brojac i pravila oko table su u igraonica.rs.
use crate::igra::{Crtez, Taster};
use crate::ploca::{u, Mesto};
use crate::pravila::Slucaj;
pub use crate::zadatak::Ishod;
use crate::zadatak::{Zadatak, SIRINA, VISINA};

pub const BROJ: usize = 20;
/// Oznake slika u originalu (MI01_..., MI20_...). Rekordi se cuvaju po rednom broju, pa se nove igre dodaju na kraj.
pub const OZNAKA: [u8; BROJ] = [1, 2, 3, 5, 6, 7, 11, 12, 13, 14, 15, 20, 4, 8, 9, 10, 16, 17, 18, 19];
/// Najmanji moguci broj poteza (izracunat pretragom u testovima); 0 gde se ne zna.
pub const NAJMANJE: [u32; BROJ] = [31, 63, 127, 30, 0, 0, 49, 0, 24, 42, 46, 8, 49, 20, 10, 16, 16, 0, 0, 10];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Vrsta {
    /// broj koturova
    Kula(usize),
    /// broj polja u redu, velicina plocice, gornji levi ugao
    Klizanje(usize, f32, f32, f32),
    /// duzina reda (tri udubljenja iznad), x i y reda, prvo polje sa udubljenjem
    Rov(usize, f32, f32, usize),
    Kuglice,
    KugliceBrojevi,
    Viktorija,
    Cev,
    /// petnaest zetona na sest polja
    Zetoni,
    Namestaj,
    Vozovi,
    Lokomotiva,
    Camac,
    /// broj polja u redu, velicina polja, gornji levi ugao, pocetno polje
    Krstarica(usize, f32, f32, f32, usize),
    Mostovi,
}
use Vrsta::*;
const NEMOGUC: &str = "Nemoguć potez!";
/// Brojevi originalnih zvukova igre "Imas li kefalo" u data/zvuk/SFXnn.
mod zvuk {
    pub const DIGNI: u8 = 20;
    pub const SPUSTI: u8 = 21;
    pub const PLOCICA: u8 = 22;
    pub const KUGLICA: u8 = 23;
    pub const PREMESTI: u8 = 24;
    pub const KUKA: u8 = 25;
    pub const LJUBOMORA: u8 = 30;
    pub const VOZ: u8 = 26;
    pub const PUN_CAMAC: u8 = 30;
    pub const ISKRCAJ: u8 = 27;
    pub const UKRCAJ: u8 = 28;
}
const VRSTE: [Vrsta; BROJ] = [
    Kula(5),
    Kula(6),
    Kula(7),
    Klizanje(3, 50.0, 185.0, 84.0),
    Klizanje(4, 45.0, 170.0, 67.0),
    Klizanje(5, 40.0, 166.0, 55.0),
    Rov(8, 100.0, 152.0, 2),
    Rov(10, 62.0, 150.0, 3),
    Kuglice,
    KugliceBrojevi,
    Viktorija,
    Cev,
    Zetoni,
    Namestaj,
    Vozovi,
    Lokomotiva,
    Camac,
    Krstarica(6, 40.0, 146.0, 30.0, 12),
    Krstarica(8, 30.0, 142.0, 30.0, 24),
    Mostovi,
];
const POLJA_ZETONA: [f32; 6] = [36., 112., 188., 268., 344., 420.];
const KOLOSECI: [(f32, f32); 6] = [(16., 153.), (96., 153.), (225., 98.), (225., 153.), (356., 153.), (436., 153.)];
/// Polja pruge 1-24: gore 1-8, desno (uski prolaz) 9-12, dole 13-20, levo 21-24. Lokomotiva uvek gleda ka vecem broju.
#[rustfmt::skip]
const PRUGA: [(f32, f32); 24] = [
    (40., 29.), (80., 29.), (120., 29.), (160., 29.), (272., 29.), (312., 29.), (352., 29.), (392., 29.),
    (458., 78.), (458., 118.), (458., 158.), (458., 198.),
    (400., 252.), (360., 252.), (320., 252.), (280., 252.), (160., 253.), (120., 253.), (80., 253.), (40., 253.),
    (223., 190.), (223., 150.), (223., 110.), (223., 70.),
];
const KUKE: [(f32, f32); 2] = [(318., 156.), (363., 156.)];
/// Vozila koja spaja svaki bit u `s[3]`: lokomotiva 0, zeleni vagon 1, narandzasti 2.
const PAROVI: [(usize, usize); 3] = [(0, 1), (0, 2), (1, 2)];
const PRISTANI: [f32; 3] = [119., 226., 336.];
const MOSTOVI: [(f32, f32, f32, f32, u8, u8); 8] = [
    (132., 17., 102., 43., 1, 4),
    (144., 104., 84., 41., 1, 5),
    (41., 132., 44., 61., 1, 2),
    (211., 183., 48., 71., 5, 2),
    (385., 185., 53., 84., 3, 2),
    (317., 152., 91., 35., 5, 3),
    (349., 35., 86., 65., 4, 3),
    (249., 75., 39., 57., 4, 5),
];
const LJUDI: [(f32, f32); 5] = [(79., 83.), (196., 253.), (413., 138.), (271., 41.), (245., 140.)];
/// Gornji levi uglovi tri kule i velicina njihove slike.
const KULE: [([(f32, f32); 3], f32, f32); 3] = [
    ([(24., 135.), (190., 95.), (356., 135.)], 152., 135.),
    ([(26., 111.), (192., 73.), (358., 111.)], 142., 160.),
    ([(22., 104.), (188., 66.), (354., 104.)], 148., 170.),
];
#[rustfmt::skip]
const RUPE: [(f32, f32); 17] = [
    (137., 141.), (165., 113.), (165., 169.), (193., 85.), (193., 141.), (193., 197.), (221., 113.), (221., 169.),
    (249., 141.),
    (276., 113.), (276., 169.), (304., 85.), (304., 141.), (304., 197.), (332., 113.), (332., 169.), (360., 141.),
];
const CEV: [(f32, f32); 10] = [(108., 166.), (135., 159.), (162., 152.), (189., 145.), (216., 138.), (243., 131.), (270., 124.), (297., 117.), (324., 110.), (351., 103.)];
const OTVORI: [usize; 3] = [0, 2, 5];
/// Koliko dugo krstarica stoji na svakom polju preko kog prelazi.
const KORAK_KRSTARICE: f32 = 0.13;

#[derive(Clone, Default)]
pub struct Mini {
    /// None dok se bira igra
    pub igra: Option<usize>,
    pub s: Vec<u8>,
    /// raspored koji treba napraviti, i najmanji broj poteza do njega (0 gde se ne zna)
    kraj: Vec<u8>,
    pub najmanje: u32,
    /// gde je krstarica krenula
    pocetak: usize,
    /// raspored je slucajan: kula onda mora bas na desni stub
    slucajan: bool,
    pub izabrano: Option<usize>,
    pub potezi: u32,
    pub reseno: bool,
    /// zvuk poslednjeg poteza (0 je tisina) i recenica ispod table
    pub zvuk: u8,
    pub poruka: &'static str,
    /// zene koje bi ostale sa tudjim muzem u odbijenom potezu
    krstici: u8,
    nad: Option<usize>,
    /// krstarica u pokretu: tabla pre poteza, polja koja jos prelazi i proteklo vreme
    plovi: Option<(Vec<u8>, Vec<usize>, f32)>,
}

// ------------------------------------------------------------ pruga za lokomotivu

/// Veze polja pruge: pozitivan broj je polje ka vecem broju, negativan ka manjem.
#[rustfmt::skip]
const VEZE: [&[i8]; 25] = [
    &[], &[2], &[-1, 3], &[-2, 4], &[-3, 5], &[-4, -24, 6], &[-5, 7], &[-6, 8], &[-7, 9], &[-8, 10], &[-9, 11], &[-10, 12],
    &[-11, 13], &[-12, 14], &[-13, 15], &[-14, 16], &[-15, 17, 21], &[-16, 18], &[-17, 19], &[-18, 20], &[-19], &[-16, 22], &[-21, 23], &[-22, 24], &[-23, 5],
];
/// Pruga ima sest delova po cetiri polja; ceo voz uvek stoji na jednom delu. Treci je uski prolaz.
fn deo(p: i8) -> i8 {
    if (1..=24).contains(&p) { (p - 1) / 4 } else { -1 }
}
fn spojeno(s: &[u8], a: usize, b: usize) -> bool {
    PAROVI.iter().position(|p| *p == (a.min(b), a.max(b))).is_some_and(|i| s[3] >> i & 1 == 1)
}
/// Sva polja na koja lokomotiva moze da ode u jednom potezu i polozaj posle toga.
/// Ispred sebe gura i nezakacene vagone, a vuce samo zakacene, kao u originalu. Original je umeo i da
/// "pregazi" vagon kad bi obisla ceo krug i vratila se na isti deo pruge, pa bi vagon nestao; ovde ne moze.
fn voznje(s: &[u8]) -> Vec<(u8, Vec<u8>)> {
    let lok = s[0] as i8;
    let na = |p: i8| (0..3).find(|v| s[*v] as i8 == p);
    let mut direktno: Vec<(u8, Vec<u8>)> = vec![];
    let mut okolo: Vec<(u8, Vec<u8>)> = vec![];
    for prvo in VEZE[lok as usize] {
        let d = prvo.signum();
        let ispred: Vec<usize> = (1..4).filter(|i| deo(lok + d * i) == deo(lok)).filter_map(|i| na(lok + d * i)).collect();
        let mut iza = vec![];
        for i in 1..4 {
            match na(lok - d * i) {
                Some(v) if deo(lok - d * i) == deo(lok) && spojeno(s, v, *iza.last().unwrap_or(&0)) => iza.push(v),
                _ => break,
            }
        }
        let (n, m) = (ispred.len() as i8, iza.len() as i8);
        let mut vidjeno = vec![lok];
        let mut red = vec![prvo.abs()];
        while let Some(k) = red.pop() {
            if vidjeno.contains(&k) || deo(k) != deo(lok) && na(k).is_some() {
                continue;
            }
            vidjeno.push(k);
            let mut c = s.to_vec();
            c[0] = k as u8;
            iza.iter().zip(1..).for_each(|(v, i)| c[*v] = (k - d * i) as u8);
            let mut dalje = true;
            if deo(k) == deo(lok) && (k - lok) * d > 0 {
                if deo(k + d * n) == deo(k) {
                    let mut kraj = k;
                    for v in &ispred {
                        if (c[*v] as i8 - kraj) * d > 0 {
                            break;
                        }
                        kraj += d;
                        c[*v] = kraj as u8;
                    }
                    direktno.push((k as u8, c));
                }
            } else if deo(k) == deo(lok) {
                dalje = na(k).is_none();
                if dalje && n + m == 0 {
                    okolo.push((k as u8, c));
                }
            } else {
                let (pocetak, kraj) = if d > 0 { (deo(k) * 4 + 1, deo(k) * 4 + 4) } else { (deo(k) * 4 + 4, deo(k) * 4 + 1) };
                let celo = if deo(k + d * n) == deo(k) { k + d * n } else { kraj };
                dalje = (0..=(celo - pocetak).abs()).all(|i| na(pocetak + d * i).is_none()) && (deo(k) != 2 || n + m == 0);
                if dalje && deo(k + d * n) == deo(k) && deo(k - d * m) == deo(k) {
                    ispred.iter().zip(1..).for_each(|(v, i)| c[*v] = (k + d * i) as u8);
                    direktno.retain(|x| x.0 != k as u8);
                    direktno.push((k as u8, c));
                }
            }
            if dalje {
                red.extend(VEZE[k as usize].iter().filter(|z| z.signum() == d).map(|z| z.abs()).rev());
            }
        }
    }
    okolo.retain(|x| direktno.iter().all(|y| y.0 != x.0));
    direktno.extend(okolo);
    direktno
}
/// Parovi vozila koja stoje jedno do drugog na delu pruge gde je lokomotiva: mogu da se spoje ili odvoje.
fn kuke(s: &[u8]) -> Vec<usize> {
    let p = deo(s[0] as i8) as u8 * 4;
    let na = |p: u8| (0..3).find(|v| s[*v] == p);
    (p + 1..p + 4).filter_map(|p| Some((na(p)?, na(p + 1)?))).filter_map(|(a, b)| PAROVI.iter().position(|x| *x == (a.min(b), a.max(b)))).collect()
}
/// Zene (bitovi) koje su u drustvu tudjeg muza bez svog; osobe 0-3 su muzevi, 4-7 njihove zene.
fn ljubomora(g: &[usize]) -> u8 {
    g.iter().filter(|z| **z > 3 && !g.contains(&(**z - 4)) && g.iter().any(|m| *m < 4)).fold(0, |b, z| b | 1 << (z - 4))
}

/// Parnost permutacije govori da li klizaljka sa toliko polja u redu uopste moze da se slozi.
fn resiva_klizaljka(s: &[u8], n: usize) -> bool {
    let z: Vec<u8> = s.iter().copied().filter(|x| *x > 0).collect();
    let obrnutih: usize = (0..z.len()).map(|a| z[a..].iter().filter(|b| **b < z[a]).count()).sum();
    let red = n - 1 - s.iter().position(|x| *x == 0).unwrap_or(0) / n;
    (obrnutih + if n % 2 == 0 { red } else { 0 }) % 2 == 0
}

impl Mini {
    pub fn otvori(&mut self, i: usize) {
        self.igra = Some(i);
        self.s = match VRSTE[i] {
            Kula(n) => vec![0; n],
            Klizanje(3, ..) => vec![8, 7, 6, 5, 4, 3, 2, 1, 0],
            Klizanje(4, ..) => vec![1, 3, 7, 4, 8, 12, 2, 6, 5, 15, 10, 11, 13, 9, 14, 0],
            Klizanje(..) => vec![2, 1, 4, 7, 6, 3, 5, 8, 9, 11, 10, 12, 0, 14, 16, 13, 15, 18, 19, 21, 20, 17, 22, 23, 24],
            Rov(n, ..) => (0..n as u8 + 3).map(|k| if k == 0 || k as usize >= n { 0 } else if k as usize == n - 1 { 1 } else { k + 1 }).collect(),
            // zute su 1, crvene ili zelene 2
            Kuglice => vec![1, 1, 1, 1, 0, 2, 2, 2, 2],
            KugliceBrojevi => vec![14, 13, 12, 11, 0, 21, 22, 23, 24],
            Viktorija => (0..17).map(|k| [1, 0, 2][(k >= 8) as usize + (k > 8) as usize]).collect(),
            Cev => vec![3, 9, 7, 4, 0, 6, 1, 8, 5, 2],
            Zetoni => vec![0; 15],
            Namestaj => vec![1, 2, 3, 4, 0, 5],
            Vozovi => vec![1, 2, 0, 0, 3, 4],
            // polja lokomotive i dva vagona, pa spojevi
            Lokomotiva => vec![3, 7, 14, 0],
            // gde je ko: 0 leva obala, 1 ostrvo, 2 desna obala, 3 u camcu; poslednji je camac
            Camac => vec![0; 9],
            // 0 pojedeno, 1 brodic, 2 krstarica
            Krstarica(n, _, _, _, p) => {
                self.pocetak = p;
                (0..n * n).map(|k| 1 + (k == p) as u8).collect()
            }
            // predjeni mostovi, pa mesto na kom stoji covek
            Mostovi => vec![0, 0, 0, 0, 0, 0, 0, 0, 5],
        };
        self.kraj = Self::kraj_originala(i);
        (self.najmanje, self.slucajan) = (NAJMANJE[i], false);
        self.pocni();
    }
    /// Isto kao `otvori`, ali svako seme daje drugi pocetni raspored. Uvek postoji resenje, a tezina je kao u originalu.
    pub fn otvori_slucajno(&mut self, i: usize, seme: u64) {
        self.otvori(i);
        self.slucajan = true;
        let mut r = Slucaj::new(seme);
        match VRSTE[i] {
            // od najveceg kotura: ko nije na svom stubu salje sve manje na treci, pa put uvek ima svih 2^n - 1 poteza
            Kula(n) => {
                let mut cilj = 2;
                for d in (0..n).rev() {
                    let na = (cilj + 1 + r.br(2)) % 3;
                    self.s[d] = na as u8;
                    cilj = 3 - cilj - na;
                }
            }
            Klizanje(n, ..) if n > 3 => loop {
                r.promesaj(&mut self.s);
                if resiva_klizaljka(&self.s, n) && !self.slozeno() {
                    break;
                }
            },
            Rov(n, ..) if n > 8 => loop {
                r.promesaj(&mut self.s[1..n]);
                let v = &self.s[1..n];
                let obrnutih: usize = (0..v.len()).map(|a| v[a..].iter().filter(|b| **b < v[a]).count()).sum();
                if (n - 2..n + 4).contains(&obrnutih) {
                    break;
                }
            },
            // po tri zetona na prvih pet polja
            Zetoni => {
                for (k, p) in self.s.iter_mut().enumerate() {
                    *p = (k / 3) as u8;
                }
                r.promesaj(&mut self.s);
            }
            // drugo pocetno mesto i nekoliko praznih polja
            Krstarica(n, ..) => {
                self.pocetak = r.br(n * n);
                let mut redom: Vec<usize> = (0..n * n).filter(|k| *k != self.pocetak).collect();
                r.promesaj(&mut redom);
                self.s = (0..n * n).map(|k| 1 + (k == self.pocetak) as u8).collect();
                redom.iter().take(n * n / 5).for_each(|k| self.s[*k] = 0);
            }
            // ostale su unapred izracunate, pa im se zna i najmanji broj poteza
            _ => {
                let svi: Vec<&str> = include_str!("podaci/rasporedi.txt").lines().filter(|l| l.split(' ').next().and_then(|x| x.parse().ok()) == Some(i)).collect();
                if svi.is_empty() {
                    return self.otvori(i);
                }
                let d: Vec<&str> = svi[r.br(svi.len())].split(' ').collect();
                let niz = |t: &str| t.bytes().map(|b| b - b'A').collect();
                (self.najmanje, self.s, self.kraj) = (d[1].parse().unwrap_or(0), niz(d[2]), niz(d[3]));
            }
        }
        if matches!(VRSTE[i], Rov(..) | Zetoni) && !matches!(VRSTE[i], Rov(8, ..)) {
            self.najmanje = 0;
        }
        self.pocni();
    }
    fn pocni(&mut self) {
        self.krstici = 0;
        (self.izabrano, self.potezi, self.reseno, self.nad, self.plovi) = (None, 0, false, None, None);
        (self.zvuk, self.poruka) = (0, self.pitanje());
    }
    pub fn slozeno(&self) -> bool {
        let Some(i) = self.igra else { return false };
        match VRSTE[i] {
            // u originalu je dovoljno preneti celu kulu, na sredinu ili desno
            Kula(_) if !self.slucajan => self.s[0] != 0 && self.s.iter().all(|k| *k == self.s[0]),
            Lokomotiva => self.s[..3] == self.kraj[..3],
            Camac => self.s[..8] == self.kraj[..8],
            Krstarica(..) => !self.s.contains(&1),
            _ => self.s == self.kraj,
        }
    }
    /// Polje sa table: gornji levi ugao i velicina.
    fn polje(&self, k: usize) -> Option<(f32, f32, f32, f32)> {
        let v = VRSTE[self.igra?];
        match v {
            Kula(n) => {
                let (m, w, h) = KULE[n - 5];
                m.get(k).map(|p| (p.0, p.1, w, h))
            }
            Klizanje(n, d, x, y) => (k < n * n).then_some((x + d * (k % n) as f32, y + d * (k / n) as f32, d, d)),
            Rov(n, x, _, _) if k < n => Some((x + 40.0 * k as f32, Self::rov_y(v), 40.0, 40.0)),
            Rov(n, x, _, p) if k < n + 3 => Some((x - 1.0 + 40.0 * (p + 2 * (k - n)) as f32, Self::rov_y(v) - 40.0, 40.0, 40.0)),
            Rov(..) => None,
            Kuglice | KugliceBrojevi => (k < 9).then_some((91.0 + 40.0 * k as f32 - (k == 4) as u8 as f32 + (v == KugliceBrojevi) as u8 as f32, if v == Kuglice { 137.0 } else { 135.0 }, 24.0, 24.0)),
            Viktorija => RUPE.get(k).map(|p| (p.0 - (k == 8) as u8 as f32, p.1, 24.0, 24.0)),
            Cev => CEV.get(k).map(|p| (p.0, p.1, 24.0, 24.0)),
            Zetoni => POLJA_ZETONA.get(k).map(|x| (*x, 63.0, 58.0, 139.0)),
            Namestaj => (k < 6).then_some((120.0 + 100.0 * (k % 3) as f32, 61.0 + 98.0 * (k / 3) as f32, 80.0, 80.0)),
            Vozovi => KOLOSECI.get(k).map(|p| (p.0, p.1, 79.0, 40.0)),
            Lokomotiva if k < 24 => {
                let uspravno = matches!(k, 8..12 | 20..24);
                Some((PRUGA[k].0, PRUGA[k].1, if uspravno { 32.0 } else { 40.0 }, if uspravno { 40.0 } else { 32.0 }))
            }
            Lokomotiva => KUKE.get(k - 24).map(|p| (p.0, p.1, 33.0, 21.0)),
            // osobe gde god da su, pa tri pristana
            Camac if k < 8 => {
                let (zena, i) = (k > 3, (k % 4) as f32);
                let (x, y) = match self.s[k] {
                    0 => (if zena { 52.0 } else { 22.0 }, 110.0 + 30.0 * i),
                    1 => (224.0 + 30.0 * i, if zena { 87.0 } else { 57.0 }),
                    2 => (if zena { 452.0 } else { 482.0 }, 113.0 + 30.0 * i),
                    _ => (PRISTANI[self.s[8] as usize] + if self.s[..k].contains(&3) { 53.0 } else { 19.0 }, 161.0),
                };
                Some((x, y, 28.0, 28.0))
            }
            Camac => PRISTANI.get(k - 8).map(|x| (*x, 156.0, 99.0, 44.0)),
            Krstarica(n, d, x, y, _) => (k < n * n).then_some((x + d * (k % n) as f32, y + d * (k / n) as f32, d, d)),
            Mostovi if k < 8 => Some((MOSTOVI[k].0, MOSTOVI[k].1, MOSTOVI[k].2, MOSTOVI[k].3)),
            Mostovi => LJUDI.get(k - 8).map(|p| (p.0, p.1, 35.0, 35.0)),
        }
    }
    fn rov_y(v: Vrsta) -> f32 {
        if let Rov(_, _, y, _) = v { y } else { 0.0 }
    }
    fn nadji(&self, x: f32, y: f32) -> Option<usize> {
        let v = VRSTE[self.igra?];
        // kuglice su male, pa se priznaje i klik malo pored
        let r = if matches!(v, Kuglice | KugliceBrojevi | Viktorija | Cev) { 2.0 } else { 0.0 };
        (0..64).find(|k| self.polje(*k).is_some_and(|p| u((p.0 - r, p.1 - r, p.2 + 2.0 * r, p.3 + 2.0 * r), x, y)))
    }
    /// Polja na koja plocica ili kuglica sa polja `k` sme da se pomeri.
    fn susedi(v: Vrsta, a: usize, b: usize) -> bool {
        match v {
            Klizanje(n, ..) => (a / n).abs_diff(b / n) + (a % n).abs_diff(b % n) == 1,
            Rov(n, _, _, p) => {
                let (a, b) = (a.min(b), a.max(b));
                if b < n { b - a == 1 } else { a < n && a == p + 2 * (b - n) }
            }
            Kuglice | KugliceBrojevi => (1..=2).contains(&a.abs_diff(b)),
            Viktorija => {
                let (d, e) = (RUPE[a].0 - RUPE[b].0, RUPE[a].1 - RUPE[b].1);
                // preko sredine razmak nije tacno 28, pa se zaokruzuje
                let (d, e) = ((d.abs() / 28.0).round(), (e.abs() / 28.0).round());
                let pravac = d == e && (d == 1.0 || d == 2.0);
                pravac && (d == 1.0 || (0..17).any(|m| (RUPE[m].0 * 2.0 - RUPE[a].0 - RUPE[b].0).abs() < 5.0 && RUPE[m].1 * 2.0 == RUPE[a].1 + RUPE[b].1))
            }
            Namestaj => (a / 3).abs_diff(b / 3) + (a % 3).abs_diff(b % 3) == 1,
            // skretnice su izmedju drugog i petog koloseka
            Vozovi => matches!((a.min(b), a.max(b)), (0, 1) | (1, 2) | (1, 3) | (2, 4) | (3, 4) | (4, 5)),
            _ => false,
        }
    }
    /// Slobodna polja do kojih plocica, kuglica ili voz sa polja `a` moze u jednom potezu.
    fn slobodna(&self, a: usize) -> Vec<usize> {
        let Some(i) = self.igra else { return vec![] };
        let v = VRSTE[i];
        let mut o: Vec<usize> = (0..self.s.len()).filter(|b| self.s[*b] == 0 && Self::susedi(v, a, *b)).collect();
        if v == Vozovi {
            // voz u jednom smeru sme da prodje i vise slobodnih koloseka
            let mut n = 0;
            while n < o.len() {
                let c = o[n];
                let jos: Vec<usize> = (0..6).filter(|b| self.s[*b] == 0 && Self::susedi(v, c, *b) && (*b > c) == (c > a) && !o.contains(b)).collect();
                o.extend(jos);
                n += 1;
            }
        }
        o
    }
    /// Klik na polje `k`; vraca sta se desilo.
    pub fn potez(&mut self, k: usize) -> Ishod {
        let Some(i) = self.igra else { return Ishod::Nista };
        (self.zvuk, self.poruka) = (0, "");
        if self.reseno {
            return Ishod::Nista;
        }
        let v = VRSTE[i];
        self.krstici = 0;
        self.plovi = None;
        let uradjeno = match v {
            Kula(_) | Zetoni => {
                let vrh = |p: usize, s: &[u8]| s.iter().position(|x| *x as usize == p);
                match self.izabrano {
                    None if vrh(k, &self.s).is_some() => {
                        self.izabrano = Some(k);
                        return self.javi(Ishod::Izbor, zvuk::DIGNI, if v == Zetoni { "Na koje polje?" } else { "Na koju kulu?" });
                    }
                    Some(p) if p == k => {
                        self.izabrano = None;
                        return self.javi(Ishod::Izbor, zvuk::SPUSTI, self.pitanje());
                    }
                    Some(p) => {
                        let d = vrh(p, &self.s).unwrap();
                        let moze = vrh(k, &self.s).is_none_or(|z| z > d);
                        if moze {
                            self.s[d] = k as u8;
                            self.izabrano = None;
                        }
                        moze
                    }
                    None => false,
                }
            }
            Cev => {
                let moze = OTVORI.contains(&k);
                if moze {
                    let x = self.s.remove(k);
                    self.s.push(x);
                }
                moze
            }
            Lokomotiva if k >= 24 => {
                let Some(p) = kuke(&self.s).get(k - 24).copied() else { return self.javi(Ishod::Nista, 0, "") };
                self.s[3] ^= 1 << p;
                return self.javi(Ishod::Izbor, zvuk::KUKA, self.pitanje());
            }
            Lokomotiva => match voznje(&self.s).into_iter().find(|x| x.0 as usize == k + 1) {
                Some((_, n)) => {
                    self.s = n;
                    true
                }
                None => false,
            },
            Camac if k < 8 => {
                let c = self.s[8];
                let iz = self.s[k] == 3;
                if !iz && self.s[k] != c {
                    return self.javi(Ishod::NeMoze, 0, NEMOGUC);
                }
                if !iz && self.s[..8].iter().filter(|x| **x == 3).count() == 2 {
                    return self.javi(Ishod::NeMoze, zvuk::PUN_CAMAC, "Nema više mesta!");
                }
                let pre = std::mem::replace(&mut self.s[k], if iz { c } else { 3 });
                self.krstici = (0..4).fold(0, |b, m| b | ljubomora(&self.grupa(&[m])));
                if self.krstici > 0 {
                    self.s[k] = pre;
                    return self.javi(Ishod::NeMoze, zvuk::LJUBOMORA, "Nemoguće, žena bez muža pored drugog muškarca!");
                }
                self.reseno = self.slozeno();
                if self.reseno {
                    return self.javi(Ishod::Reseno, zvuk::ISKRCAJ, "");
                }
                return self.javi(Ishod::Izbor, if iz { zvuk::ISKRCAJ } else { zvuk::UKRCAJ }, self.pitanje());
            }
            Camac => {
                let (od, ka) = (self.s[8], k as u8 - 8);
                if self.grupa(&[3]).is_empty() {
                    return self.javi(Ishod::NeMoze, zvuk::PUN_CAMAC, "A ko će da vozi čamac?");
                }
                if od == ka {
                    return self.javi(Ishod::Nista, 0, "");
                }
                self.krstici = ljubomora(&self.grupa(&[3, ka]));
                if self.krstici > 0 {
                    return self.javi(Ishod::NeMoze, zvuk::LJUBOMORA, "Ne može tamo: sama žena pored tuđih muževa!");
                }
                self.s[8] = ka;
                true
            }
            Krstarica(n, ..) => {
                let p = self.s.iter().position(|x| *x == 2).unwrap();
                let (dx, dy) = ((k % n) as i32 - (p % n) as i32, (k / n) as i32 - (p / n) as i32);
                let moze = k != p && (dx == 0 || dy == 0 || dx.abs() == dy.abs());
                if moze {
                    let put: Vec<usize> = (0..=dx.abs().max(dy.abs())).map(|i| (p as i32 + i * (dx.signum() + dy.signum() * n as i32)) as usize).collect();
                    self.plovi = Some((self.s.clone(), put.clone(), 0.0));
                    put.iter().for_each(|i| self.s[*i] = 0);
                    self.s[k] = 2;
                }
                moze
            }
            Mostovi => {
                let c = self.s[8];
                let most = |m: usize, ka: Option<u8>| {
                    let (a, b) = (MOSTOVI[m].4, MOSTOVI[m].5);
                    (a == c || b == c) && ka.is_none_or(|x| x == a + b - c)
                };
                let m = if k < 8 { Some(k).filter(|m| most(*m, None)) } else { (0..8).find(|m| most(*m, Some(k as u8 - 7))) };
                if let Some(m) = m {
                    self.s[m] = 1;
                    self.s[8] = MOSTOVI[m].4 + MOSTOVI[m].5 - c;
                }
                m.is_some()
            }
            _ if self.s[k] == 0 => match self.izabrano.take() {
                Some(p) if self.slobodna(p).contains(&k) => {
                    self.s.swap(p, k);
                    true
                }
                _ => false,
            },
            _ => {
                let c = self.slobodna(k);
                match c[..] {
                    [] => false,
                    // voz se uvek prvo izabere, pa mu se pokaze zeleni semafor
                    [b] if v != Vozovi => {
                        self.s.swap(k, b);
                        self.izabrano = None;
                        true
                    }
                    // vise slobodnih polja: igrac bira na koje
                    _ => {
                        self.izabrano = Some(k);
                        let voz = v == Vozovi;
                        return self.javi(Ishod::Izbor, if voz { zvuk::KUKA } else { 0 }, if voz { "Na koje mesto? Pazi na zeleni semafor!" } else { "Na koje polje?" });
                    }
                }
            }
        };
        if !uradjeno {
            return self.javi(Ishod::NeMoze, 0, NEMOGUC);
        }
        self.potezi += 1;
        let zv = match v {
            Kula(_) | Zetoni => zvuk::SPUSTI,
            Klizanje(..) | Rov(..) => zvuk::PLOCICA,
            Namestaj | Camac => zvuk::PREMESTI,
            Vozovi | Lokomotiva => zvuk::VOZ,
            // brodici se cuju jedan po jedan, dok krstarica ide
            Krstarica(..) => 0,
            _ => zvuk::KUGLICA,
        };
        self.reseno = self.slozeno();
        if !self.reseno {
            return self.javi(Ishod::Potez, zv, self.pitanje());
        }
        self.javi(Ishod::Reseno, zv, "")
    }
    fn javi(&mut self, i: Ishod, zvuk: u8, poruka: &'static str) -> Ishod {
        (self.zvuk, self.poruka) = (zvuk, poruka);
        i
    }
    fn grupa(&self, m: &[u8]) -> Vec<usize> {
        (0..8).filter(|i| m.contains(&self.s[*i])).collect()
    }
    /// Sta igra pita igraca dok ceka potez; recenice su iz originala.
    fn pitanje(&self) -> &'static str {
        let Some(i) = self.igra else { return "" };
        match VRSTE[i] {
            Kula(_) => "Koji prsten premeštaš?",
            Zetoni => "Koji žeton pomeraš?",
            Klizanje(..) | Rov(..) => "Pomeri željenu pločicu",
            Kuglice | KugliceBrojevi | Viktorija => "Pomeri željenu kuglicu",
            Namestaj => "Koju sobu prazniš?",
            Vozovi => "Koji voz pokrećeš?",
            Lokomotiva => match kuke(&self.s)[..] {
                [] => "Gde pomeraš lokomotivu?",
                [p, ..] if self.s[3] >> p & 1 == 1 => "Gde pomeraš kompoziciju?",
                _ => "Spajaš li vagon?",
            },
            Camac => match self.grupa(&[3]).len() {
                0 => "Koga smeštaš u čamac?",
                1 => "I još? Ili kuda ide čamac?",
                _ => "Kuda ide čamac?",
            },
            Krstarica(..) => "Odaberi pravac kretanja krstarice",
            Mostovi => "Preko kojeg mosta prelaziš?",
            Cev => "Koju kuglu izvlačiš?",
        }
    }
    /// Da li klik na polje nesto radi; samo takva polja su se u originalu mogla kliknuti.
    pub fn moze(&self, k: usize) -> bool {
        let Some(i) = self.igra else { return false };
        if VRSTE[i] == Camac {
            let c = self.s.get(8).copied().unwrap_or(0);
            return !self.reseno && if k < 8 { self.s.get(k).is_some_and(|x| *x == 3 || *x == c) } else { k < 11 && k as u8 - 8 != c && self.s[..8].contains(&3) };
        }
        self.polje(k).is_some() && matches!(self.clone().potez(k), Ishod::Potez | Ishod::Izbor | Ishod::Reseno)
    }

    /// Raspored koji treba napraviti.
    pub fn cilj(&self) -> Mini {
        Mini { igra: self.igra, s: self.kraj.clone(), kraj: self.kraj.clone(), pocetak: self.pocetak, slucajan: self.slucajan, ..Mini::default() }
    }
    fn kraj_originala(i: usize) -> Vec<u8> {
        match VRSTE[i] {
            Kula(n) => vec![2; n],
            Klizanje(n, ..) => (0..(n * n) as u8).map(|k| (k + 1) % (n * n) as u8).collect(),
            Rov(n, ..) => (0..n as u8 + 3).map(|k| if (k as usize) < n - 1 { k + 1 } else { 0 }).collect(),
            Kuglice => vec![2, 2, 2, 2, 0, 1, 1, 1, 1],
            KugliceBrojevi => vec![24, 23, 22, 21, 0, 11, 12, 13, 14],
            Viktorija => (0..17).map(|k| [2, 0, 1][(k >= 8) as usize + (k > 8) as usize]).collect(),
            Cev => (0..10).collect(),
            Zetoni => vec![5; 15],
            Namestaj => vec![4, 2, 5, 1, 0, 3],
            Vozovi => vec![3, 4, 0, 0, 1, 2],
            Lokomotiva => vec![1, 14, 7, 0],
            Camac => vec![2; 9],
            Krstarica(n, ..) => (0..n * n).map(|k| 2 * (k == n * n - 1) as u8).collect(),
            Mostovi => vec![1, 1, 1, 1, 1, 1, 1, 1, 5],
        }
    }

    // ------------------------------------------------------------ mis i tastatura (koordinate table 525x300)

    pub fn klik(&mut self, x: f32, y: f32) -> Ishod {
        self.nadji(x, y).map_or(Ishod::Nista, |k| self.potez(k))
    }
    pub fn mis(&mut self, x: f32, y: f32) {
        self.nad = self.nadji(x, y);
    }
    pub fn napred(&mut self, dt: f32) -> Ishod {
        let Some((pre, put, t)) = &mut self.plovi else { return Ishod::Nista };
        *t += dt;
        if *t < KORAK_KRSTARICE {
            return Ishod::Nista;
        }
        *t -= KORAK_KRSTARICE;
        let p = put.remove(0);
        pre[p] = 0;
        let pojeo = pre[put[0]] == 1;
        pre[put[0]] = 2;
        if put.len() == 1 {
            self.plovi = None;
        }
        self.zvuk = if pojeo { zvuk::UKRCAJ } else { 0 };
        if pojeo { Ishod::Izbor } else { Ishod::Nista }
    }
    pub fn taster(&mut self, t: Taster) -> Ishod {
        let Some(i) = self.igra else { return Ishod::Nista };
        if matches!(VRSTE[i], Klizanje(..) | Namestaj) {
            let (n, redova) = match VRSTE[i] {
                Klizanje(n, ..) => (n, n),
                _ => (3, 2),
            };
            // strelica gura plocicu u prazno polje
            let p = self.s.iter().position(|x| *x == 0).unwrap();
            let k = match t {
                Taster::Levo if p % n + 1 < n => p + 1,
                Taster::Desno if p % n > 0 => p - 1,
                Taster::Gore if p / n + 1 < redova => p + n,
                Taster::Dole if p / n > 0 => p - n,
                _ => return Ishod::Nista,
            };
            return self.potez(k);
        }
        let polja: Vec<(usize, (f32, f32, f32, f32))> = (0..64).filter_map(|k| Some((k, self.polje(k)?))).collect();
        match t {
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.nad = crate::ploca::pomeri_fokus(&polja, self.nad, dx, dy);
                self.zvuk = 0;
                Ishod::Izbor
            }
            Taster::Potvrda | Taster::Razmak => match self.nad.or_else(|| polja.first().map(|x| x.0)) {
                Some(k) => self.potez(k),
                None => Ishod::Nista,
            },
            _ => Ishod::Nista,
        }
    }

    // ------------------------------------------------------------ slika

    pub fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        let Some(i) = self.igra else { return };
        if let Some((pre, ..)) = &self.plovi {
            return Mini { igra: self.igra, s: pre.clone(), pocetak: self.pocetak, ..Mini::default() }.scena(o, m);
        }
        let (v, oz) = (VRSTE[i], OZNAKA[i]);
        m.slika(o, &format!("MI{oz:02}_EKRAN"), (0.0, 0.0, SIRINA, VISINA));
        let tacka = |o: &mut Vec<Crtez>, k: usize| {
            let p = self.polje(k).unwrap();
            m.boja(o, [255, 0, 60], (p.0 + p.2 / 2.0 - 5.0, p.1 + p.3 / 2.0 - 5.0, 10.0, 10.0));
        };
        let mut s = |ime: String, p: (f32, f32, f32, f32)| m.slika(o, &format!("MI{oz:02}_{ime}"), p);
        for k in [1, 0, 2, 3, 4, 5, 6, 7, 8].into_iter().chain(9..64) {
            let Some(p) = self.polje(k) else { continue };
            let sv = self.nad == Some(k) && !self.reseno;
            match v {
                Kula(n) => {
                    let na: String = (0..n).filter(|d| self.s[*d] as usize == k).map(|d| char::from(b'1' + d as u8)).collect();
                    s(format!("{na:0>n$}"), p);
                }
                Klizanje(..) => s(format!("P{:02}", self.s[k]), p),
                Rov(n, _, _, prvo) => {
                    let ime = match self.s[k] {
                        0 if k >= n => "P0G".into(),
                        0 if k == 0 => "P0L".into(),
                        0 if k == n - 1 => "P0D".into(),
                        0 => format!("P0S{}", if k >= prvo && k < prvo + 6 && (k - prvo) % 2 == 0 { 2 } else { 1 }),
                        b => format!("P{b}{}", if sv || self.izabrano == Some(k) { "L" } else { "" }),
                    };
                    s(ime, p)
                }
                Kuglice => s(format!("K{}{}0", ["C", "P", "Z"][(k >= 4) as usize + (k > 4) as usize], self.s[k]), p),
                KugliceBrojevi => s(format!("K{}{:02}", ["G", "R", "Y"][(k >= 4) as usize + (k > 4) as usize], self.s[k]), p),
                Viktorija => s(format!("V{}{}", ["R", "M", "B"][(k >= 8) as usize + (k > 8) as usize], self.s[k]), p),
                Cev => s(format!("{}{}", if OTVORI.contains(&k) { "A" } else { "B" }, self.s[k]), p),
                Zetoni => {
                    let na: Vec<usize> = (0..15).filter(|d| self.s[*d] as usize == k).collect();
                    s(format!("{:02}_{:02}", na.len(), na.first().map_or(0, |d| d + 1)), p)
                }
                // srednja soba dole je ulaz i ima tamniji pod
                Namestaj => s(format!("NAM{}{}", self.s[k], if k == 4 { "H" } else { "" }), p),
                Vozovi if self.s[k] > 0 => s(format!("VOZ{}{}", self.s[k], if sv || self.izabrano == Some(k) { "L" } else { "" }), p),
                Vozovi => {}
                Lokomotiva if k >= 24 => {
                    if let Some(i) = kuke(&self.s).get(k - 24) {
                        s(format!("{}{}", if self.s[3] >> i & 1 == 1 { "Z" } else { "O" }, i + 3), p)
                    }
                }
                Lokomotiva => {
                    let uspravno = p.3 > p.2;
                    if let Some(j) = (0..3).find(|j| self.s[*j] as usize == k + 1) {
                        s(if j == 0 { format!("VOZ1{}", [0, 1, 2, 3][(k >= 8) as usize + (k >= 12) as usize + (k >= 20) as usize]) } else { format!("VOZ{}{}", j + 1, uspravno as u8) }, p)
                    }
                }
                Camac => {}
                Krstarica(n, ..) => {
                    let boja = if (k / n + k % n) % 2 == 0 { "Y" } else { "C" };
                    s(if self.s[k] == 0 && k == self.pocetak { "SK".into() } else { format!("{boja}{}", ["P", "B", "K"][self.s[k] as usize]) }, p)
                }
                Mostovi if k < 8 && self.s[k] == 1 => s(format!("MOST{}", k + 1), p),
                Mostovi => {}
            }
        }
        if v == Camac {
            let c = self.s[8] as usize;
            s("CAMAC".into(), self.polje(8 + c).unwrap());
            for q in (0..3).filter(|q| *q != c) {
                let p = self.polje(8 + q).unwrap();
                s(format!("STREL{}{}", if q < c { 1 } else { 3 }, if self.nad == Some(8 + q) { "D" } else { "U" }), (p.0 + 33.0, 162.0, 32.0, 32.0));
            }
            for k in 0..8 {
                let krst = if k > 3 && self.krstici >> (k - 4) & 1 == 1 { "_C" } else { "" };
                s(format!("{}{}{krst}", if k < 4 { "M" } else { "Z" }, k % 4 + 1), self.polje(k).unwrap());
            }
        }
        if v == Mostovi {
            s(format!("COVEK{}", self.s[8]), self.polje(7 + self.s[8] as usize).unwrap());
        }
        if let (Vozovi, Some(a)) = (v, self.izabrano) {
            self.slobodna(a).into_iter().for_each(|b| tacka(o, b));
        }
        if let Some(k) = self.izabrano {
            let p = self.polje(k).unwrap();
            let (d, y) = if matches!(v, Kula(_) | Zetoni) { (0.25, p.1 + p.3 + 4.0) } else { (0.1, p.1 + p.3 - 4.0) };
            m.boja(o, [255, 0, 60], (p.0 + p.2 * d, y, p.2 * (1.0 - 2.0 * d), 5.0));
        }
        if let Some(k) = self.nad.filter(|_| !self.reseno) {
            if let Some(p) = self.polje(k) {
                m.okvir(o, [255, 200, 0], p, 2.5);
            }
        }
    }
    /// Imena svih slika koje mini igre mogu da zatraze za trenutno stanje (za testove).
    pub fn slike(&self) -> Vec<String> {
        let mut o = vec![];
        self.scena(&mut o, &Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" });
        o.into_iter().filter_map(|c| if let Crtez::Slika(i, ..) = c { Some(i) } else { None }).collect()
    }
}

impl Zadatak for Mini {
    fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        let Some(i) = self.igra else { return vec![] };
        let drzi = self.izabrano.is_some();
        match VRSTE[i] {
            Klizanje(..) => vec![(K::Strelice, "guraj pločicu na prazno mesto")],
            Namestaj => vec![(K::Strelice, "guraj nameštaj u praznu sobu")],
            Kula(_) => vec![(K::LevoDesno, "biraj kulu"), (K::Ok, if drzi { "spusti kotur" } else { "uzmi kotur" })],
            Zetoni => vec![(K::LevoDesno, "biraj polje"), (K::Ok, if drzi { "spusti žeton" } else { "uzmi žeton" })],
            Vozovi => vec![(K::Strelice, "biraj"), (K::Ok, if drzi { "pošalji voz ovde" } else { "izaberi voz" })],
            Cev => vec![(K::Strelice, "biraj otvor"), (K::Ok, "izvuci kuglicu")],
            Camac => vec![(K::Strelice, "biraj osobu ili obalu"), (K::Ok, "ukrcaj, iskrcaj ili plovi")],
            Lokomotiva => vec![(K::Strelice, "biraj mesto ili kuku"), (K::Ok, "vozi ili spoji")],
            Krstarica(..) => vec![(K::Strelice, "biraj polje"), (K::Ok, "plovi dotle")],
            Mostovi => vec![(K::Strelice, "biraj most"), (K::Ok, "pređi ga")],
            _ => vec![(K::Strelice, "biraj kuglicu"), (K::Ok, "pomeri je")],
        }
    }
    fn klik(&mut self, x: f32, y: f32) -> Ishod {
        self.klik(x, y)
    }
    fn mis(&mut self, x: f32, y: f32) {
        self.mis(x, y)
    }
    fn moze(&self, x: f32, y: f32) -> bool {
        self.nadji(x, y).is_some_and(|k| self.moze(k))
    }
    fn taster(&mut self, t: Taster) -> Ishod {
        self.taster(t)
    }
    fn napred(&mut self, dt: f32) -> Ishod {
        self.napred(dt)
    }
    fn zvuk(&self) -> u8 {
        self.zvuk
    }
    fn poruka(&self) -> String {
        self.poruka.into()
    }
    fn reseno(&self) -> bool {
        self.reseno && self.plovi.is_none()
    }
    fn rezultat(&self) -> u32 {
        self.potezi
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto) {
        self.scena(o, m)
    }
    fn najmanje(&self) -> Option<u32> {
        (self.najmanje > 0).then_some(self.najmanje)
    }
    fn cilj(&self, o: &mut Vec<Crtez>, m: &Mesto) -> bool {
        self.cilj().scena(o, m);
        true
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use std::collections::{HashMap, HashSet, VecDeque};
    fn nova(i: usize) -> Mini {
        let mut m = Mini::default();
        m.otvori(i);
        m
    }
    /// Pretraga sa oba kraja: potezi su povratni, pa se dva talasa sretnu na pola puta.
    fn najkrace(i: usize) -> u32 {
        let m = nova(i);
        let n = m.s.len();
        let cilj = m.cilj();
        assert!(cilj.slozeno() && cilj.s.len() == n);
        // stanja su mala: umesto cele igre pamti se samo raspored
        let sve = |s: &Vec<u8>| -> Vec<Vec<u8>> {
            let v = VRSTE[i];
            if let Kula(_) = v {
                let vrh = |p: usize| s.iter().position(|x| *x as usize == p);
                return (0..3).flat_map(|a| (0..3).map(move |b| (a, b))).filter_map(|(a, b)| {
                    let d = vrh(a)?;
                    (a != b && vrh(b).is_none_or(|z| z > d)).then(|| {
                        let mut t = s.clone();
                        t[d] = b as u8;
                        t
                    })
                }).collect();
            }
            let prazna: Vec<usize> = (0..n).filter(|k| s[*k] == 0).collect();
            (0..n).filter(|k| s[*k] != 0).flat_map(|k| prazna.iter().map(move |p| (k, *p))).filter(|(k, p)| Mini::susedi(v, *k, *p)).map(|(k, p)| {
                let mut t = s.clone();
                t.swap(k, p);
                t
            }).collect()
        };
        let kljuc = |s: &Vec<u8>| s.iter().fold(0u128, |k, x| k << 5 | *x as u128);
        let mut vid = [HashSet::from([kljuc(&m.s)]), HashSet::from([kljuc(&cilj.s)])];
        let mut talas = [vec![m.s.clone()], vec![cilj.s.clone()]];
        for d in 1.. {
            let c = (talas[1].len() < talas[0].len()) as usize;
            let mut novi = vec![];
            for t in talas[c].iter().flat_map(|s| sve(s)) {
                let k = kljuc(&t);
                if vid[1 - c].contains(&k) {
                    return d;
                }
                if vid[c].insert(k) {
                    novi.push(t);
                }
            }
            assert!(!novi.is_empty(), "igra {i} nema resenje");
            talas[c] = novi;
        }
        unreachable!()
    }
    #[test]
    fn najmanji_broj_poteza() {
        let r: Vec<(usize, u32)> = std::thread::scope(|s| [0, 1, 2, 3, 6, 8, 9, 10].map(|i| s.spawn(move || (i, najkrace(i)))).map(|h| h.join().unwrap()).to_vec());
        println!("{r:?}");
        for (i, n) in r {
            assert_eq!(n, NAJMANJE[i], "igra {i}");
        }
    }
    /// Najmanji broj poteza kroz prave klikove, za igre u kojima neki klikovi nisu potez.
    fn potezima(m: Mini) -> Option<u32> {
        let mut cena = HashMap::from([((m.s.clone(), None), 0)]);
        let mut red = VecDeque::from([m]);
        while let Some(m) = red.pop_front() {
            if m.reseno {
                return Some(m.potezi);
            }
            if cena[&(m.s.clone(), m.izabrano)] < m.potezi {
                continue;
            }
            for k in (0..64).filter(|k| m.polje(*k).is_some()) {
                let mut x = m.clone();
                x.potez(k);
                let c = cena.entry((x.s.clone(), x.izabrano)).or_insert(u32::MAX);
                if x.potezi < *c {
                    *c = x.potezi;
                    if x.potezi == m.potezi { red.push_front(x) } else { red.push_back(x) }
                }
            }
        }
        None
    }
    /// Nove igre: svaki klik koji moze igrac, s tim da spajanje i ukrcavanje ne kostaju potez.
    #[test]
    fn najmanji_broj_poteza_novih() {
        for i in [13, 14, 15, 16, 19] {
            let najm = potezima(nova(i)).unwrap_or_else(|| panic!("igra {i} nema resenje"));
            println!("igra {i}: {najm}");
            assert!(NAJMANJE[i] == najm, "igra {i}: {najm}");
        }
    }
    /// tests/kefalo.txt: nasumicne partije snimljene iz koda originala. Svaki red je jedna partija:
    /// broj igre pa koraci "polje:polja koja se mogu kliknuti:potezi:reseno".
    #[test]
    fn isto_kao_original() {
        let mut losih = vec![];
        // snimak nije u javnom kodu, pa se bez njega test preskace
        let Ok(snimak) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/kefalo.txt")) else { return println!("nema tests/kefalo.txt, preskacem") };
        for (red, l) in snimak.lines().enumerate() {
            let mut d = l.split(' ');
            let br: u8 = d.next().unwrap()[1..].parse().unwrap();
            let mut m = nova(OZNAKA.iter().position(|o| *o == br).unwrap());
            for (n, x) in d.enumerate() {
                let p: Vec<&str> = x.split(':').collect();
                let k: usize = p[0].parse().unwrap();
                // port dozvoljava i vise: klik na coveka kraj mosta i promenu vec izabranog voza ili plocice
                let samo = |k: &usize| match (VRSTE[m.igra.unwrap()], m.izabrano) {
                    (Mostovi, _) => *k < 8,
                    (Vozovi | Rov(..), Some(_)) => m.s[*k] == 0,
                    _ => true,
                };
                let nase: Vec<String> = (0..64).filter(|k| m.moze(*k)).filter(samo).map(|k| k.to_string()).collect();
                let njihova: Vec<&str> = p[1].split(',').filter(|k| samo(&k.parse().unwrap())).collect();
                let (pre, i) = (m.s.clone(), m.potez(k));
                if nase != njihova || m.potezi.to_string() != p[2] || (m.reseno as u8).to_string() != p[3] {
                    losih.push(format!("igra {br} red {red} korak {n}: {pre:?} klik {k} {i:?}; mi {} {} original {} {}", nase.join(","), m.potezi, p[1], p[2]));
                    break;
                }
            }
        }
        assert!(losih.is_empty(), "{} losih\n{}", losih.len(), losih.join("\n"));
    }
    /// Zetoni: gomila se deli na tri dela preko cetiri pomocna polja, sto daje 49 poteza.
    #[test]
    fn zetoni_u_49_poteza() {
        fn cena(n: usize, p: usize) -> (u32, usize) {
            match (n, p) {
                (0, _) => (0, 0),
                (1, _) => (1, 0),
                (_, 2) => (9999, 0),
                _ => (1..n).map(|k| (2 * cena(k, p).0 + cena(n - k, p - 1).0, k)).min().unwrap(),
            }
        }
        fn prenesi(m: &mut Mini, n: usize, polja: &[usize]) {
            if n == 0 {
                return;
            }
            let (od, ka) = (polja[0], polja[1]);
            if n == 1 {
                m.potez(od);
                assert!(matches!(m.potez(ka), Ishod::Potez | Ishod::Reseno));
                return;
            }
            let k = cena(n, polja.len()).1;
            let mut a = polja.to_vec();
            a.swap(1, 2);
            prenesi(m, k, &a);
            let bez: Vec<usize> = polja.iter().copied().filter(|x| *x != polja[2]).collect();
            prenesi(m, n - k, &bez);
            let mut b = polja.to_vec();
            (b[0], b[2]) = (polja[2], polja[0]);
            prenesi(m, k, &b);
        }
        let mut m = nova(12);
        prenesi(&mut m, 15, &[0, 5, 1, 2, 3, 4]);
        assert!(m.reseno);
        assert_eq!(m.potezi, NAJMANJE[12]);
    }
    /// Cev: pretraga sa oba kraja, jer polozaja ima preko tri miliona.
    #[test]
    fn cev_je_resiva() {
        let m = nova(11);
        let cilj: Vec<u8> = (0..10).collect();
        let napred = |s: &Vec<u8>, k: usize| {
            let mut s = s.clone();
            let x = s.remove(k);
            s.push(x);
            s
        };
        let nazad = |s: &Vec<u8>, k: usize| {
            let mut s = s.clone();
            let x = s.pop().unwrap();
            s.insert(k, x);
            s
        };
        let mut a = HashMap::from([(m.s.clone(), 0u32)]);
        let mut b = HashMap::from([(cilj.clone(), 0u32)]);
        let (mut fa, mut fb) = (vec![m.s.clone()], vec![cilj]);
        for d in 1..20 {
            let mut n = vec![];
            for s in &fa {
                for k in OTVORI {
                    let x = napred(s, k);
                    if let Some(e) = b.get(&x) {
                        assert_eq!(d + e, NAJMANJE[11]);
                        return;
                    }
                    if !a.contains_key(&x) {
                        a.insert(x.clone(), d);
                        n.push(x);
                    }
                }
            }
            fa = n;
            let mut n = vec![];
            for s in &fb {
                for k in OTVORI {
                    let x = nazad(s, k);
                    if let Some(e) = a.get(&x) {
                        assert_eq!(d + e, NAJMANJE[11]);
                        return;
                    }
                    if !b.contains_key(&x) {
                        b.insert(x.clone(), d);
                        n.push(x);
                    }
                }
            }
            fb = n;
        }
        panic!("nema resenja");
    }
    /// Parnost permutacije govori da li se klizaljka uopste moze sloziti.
    #[test]
    fn klizaljke_su_resive() {
        for i in 3..6 {
            let m = nova(i);
            let Klizanje(n, ..) = VRSTE[i] else { panic!() };
            let mut v = m.s.clone();
            v.sort();
            assert_eq!(v, (0..(n * n) as u8).collect::<Vec<_>>());
            let z: Vec<u8> = m.s.iter().copied().filter(|x| *x > 0).collect();
            let inv: usize = (0..z.len()).map(|a| z[a..].iter().filter(|b| **b < z[a]).count()).sum();
            let red = n - 1 - m.s.iter().position(|x| *x == 0).unwrap() / n;
            assert_eq!((inv + if n % 2 == 0 { red } else { 0 }) % 2, 0, "igra {i}");
        }
    }
    #[test]
    fn nasumicni_klikovi_i_slike() {
        let iz = crate::disk::Izvori::za_probu();
        let mut r = crate::pravila::Slucaj::new(3);
        let mut ime = HashSet::new();
        for i in (0..BROJ).filter(|i| iz.ima_kefalo(OZNAKA[*i])) {
            let mut m = nova(i);
            let mut a = m.s.clone();
            a.sort();
            for _ in 0..4000 {
                let (x, y) = (r.br(525) as f32, r.br(300) as f32);
                m.mis(x, y);
                m.klik(x, y);
                if r.br(4) == 0 {
                    m.taster([Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole][r.br(4)]);
                }
                ime.extend(m.slike());
            }
            if !matches!(VRSTE[i], Kula(_) | Zetoni | Lokomotiva | Camac | Krstarica(..) | Mostovi) {
                let mut b = m.s.clone();
                b.sort();
                assert_eq!(a, b, "igra {i} je izgubila plocicu");
            }
        }
        assert!((0..BROJ).all(|i| nova(i).cilj().slozeno()));
        for i in ime {
            assert!(iz.velicina(&i).is_some(), "nema slike {i}");
        }
    }
    /// Svi rasporedi do kojih se stize iz `s`, po talasima; potezi ovih igara su povratni.
    fn talasi(i: usize, s: &[u8], najdalje: usize) -> Vec<Vec<Vec<u8>>> {
        let m0 = Mini { igra: Some(i), kraj: vec![99; s.len()], ..Mini::default() };
        let mut vid = HashSet::from([s.to_vec()]);
        let mut o = vec![vec![s.to_vec()]];
        while o.len() <= najdalje {
            let mut novi = vec![];
            for s in o.last().unwrap() {
                let m = Mini { s: s.clone(), ..m0.clone() };
                for a in (0..s.len()).filter(|a| s[*a] > 0) {
                    for b in m.slobodna(a) {
                        let mut t = s.clone();
                        t.swap(a, b);
                        if vid.insert(t.clone()) {
                            novi.push(t);
                        }
                    }
                }
            }
            if novi.is_empty() {
                break;
            }
            o.push(novi);
        }
        o
    }
    /// Pravi src/podaci/rasporedi.txt: igra, najmanje poteza, pocetak i kraj. KLIKERI_RASPOREDI=fajl
    #[test]
    #[ignore]
    fn napravi_rasporede() {
        const KOLIKO: usize = 300;
        let red = |i: usize, n: u32, a: &[u8], b: &[u8]| {
            let t = |s: &[u8]| s.iter().map(|x| char::from(b'A' + x)).collect::<String>();
            format!("{i} {n} {} {}\n", t(a), t(b))
        };
        let slucajan = |i: usize, s: Vec<u8>, kraj: Vec<u8>| {
            let mut m = nova(i);
            (m.s, m.kraj) = (s, kraj);
            m
        };
        let svi: Vec<Vec<String>> = std::thread::scope(|sc| {
            [3usize, 6, 8, 9, 10, 11, 13, 14, 15, 16, 19]
                .map(|i| {
                    let red = &red;
                    let slucajan = &slucajan;
                    sc.spawn(move || {
                        let mut r = Slucaj::new(77 + i as u64);
                        let kraj = Mini::kraj_originala(i);
                        let mut o: Vec<String> = vec![];
                        match i {
                            3 | 6 | 8 | 9 | 10 => {
                                let (a, b) = [(26, 26), (45, 45), (17, 22), (34, 34), (36, 36)][[3, 6, 8, 9, 10].iter().position(|x| *x == i).unwrap()];
                                let v = talasi(i, &kraj, b);
                                for (d, s) in v.iter().enumerate().skip(a) {
                                    o.extend(s.iter().map(|s| red(i, d as u32, s, &kraj)));
                                }
                            }
                            // potezi unazad, pa provera da nema kraceg puta
                            11 => {
                                while o.len() < KOLIKO {
                                    let mut s = kraj.clone();
                                    for _ in 0..8 {
                                        let x = s.pop().unwrap();
                                        s.insert(OTVORI[r.br(3)], x);
                                    }
                                    if potezima(slucajan(i, s.clone(), kraj.clone())) == Some(8) {
                                        o.push(red(i, 8, &s, &kraj));
                                    }
                                }
                            }
                            13 | 14 => {
                                while o.len() < KOLIKO {
                                    let mut c: Vec<u8> = (1..if i == 13 { 6 } else { 5 }).collect();
                                    r.promesaj(&mut c);
                                    if i == 13 { c.insert(4, 0) } else { c.splice(2..2, [0, 0]); }
                                    let v = talasi(i, &c, 21);
                                    let dobri: Vec<(usize, &Vec<u8>)> = v.iter().enumerate().skip(if i == 13 { 16 } else { 8 }).flat_map(|(d, s)| s.iter().map(move |s| (d, s))).filter(|(_, s)| if i == 13 { s[4] == 0 } else { s[2] == 0 && s[3] == 0 }).collect();
                                    if !dobri.is_empty() {
                                        let (d, s) = dobri[r.br(dobri.len())];
                                        o.push(red(i, d as u32, s, &c));
                                    }
                                }
                            }
                            15 => {
                                for (z, n) in (0..32).map(|k| (5 + k % 4, 13 + k / 4 % 4)) .collect::<HashSet<(u8, u8)>>() {
                                    for lok in [1, 2, 3, 4, 17, 18, 19, 20] {
                                        for (a, b) in [(z, n), (n, z)] {
                                            // vagoni treba da zamene strane, a lokomotiva da se vrati odakle je krenula
                                            let (s, k) = (vec![lok, a, b, 0], vec![lok, if a < 9 { a + 8 } else { a - 8 }, if b < 9 { b + 8 } else { b - 8 }, 0]);
                                            if let Some(d) = potezima(slucajan(i, s.clone(), k.clone())).filter(|d| *d >= 12) {
                                                o.push(red(i, d, &s, &k));
                                            }
                                        }
                                    }
                                }
                            }
                            16 => {
                                while o.len() < 120 {
                                    let mut s: Vec<u8> = (0..9).map(|_| r.br(4) as u8 / 3).collect();
                                    s[8] = r.br(2) as u8;
                                    let m = slucajan(i, s.clone(), kraj.clone());
                                    if ljubomora(&m.grupa(&[0])) + ljubomora(&m.grupa(&[1])) > 0 || m.grupa(&[s[8]]).is_empty() {
                                        continue;
                                    }
                                    if let Some(d) = potezima(m).filter(|d| *d >= 10) {
                                        o.push(red(i, d, &s, &kraj));
                                    }
                                }
                            }
                            _ => {
                                for (a, b) in (0..25).map(|k| (k / 5 + 1, k % 5 + 1)) {
                                    let (mut s, mut k) = (vec![0; 9], vec![1; 9]);
                                    (s[8], k[8]) = (a, b);
                                    if let Some(d) = potezima(slucajan(i, s.clone(), k.clone())).filter(|d| *d >= 9) {
                                        o.push(red(i, d, &s, &k));
                                    }
                                }
                            }
                        }
                        o.sort();
                        o.dedup();
                        r.promesaj(&mut o);
                        o.truncate(KOLIKO);
                        println!("igra {i}: {}", o.len());
                        o
                    })
                })
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect()
        });
        std::fs::write(std::env::var("KLIKERI_RASPOREDI").expect("KLIKERI_RASPOREDI=fajl"), svi.concat().concat()).unwrap();
    }
    /// Svako seme daje nov raspored koji nije vec resen, a svi iz tabele se zaista mogu resiti.
    #[test]
    fn svaki_put_drugaciji_raspored() {
        for i in 0..BROJ {
            let mut razlicitih = HashSet::new();
            for seme in 1..200 {
                let mut m = Mini::default();
                m.otvori_slucajno(i, seme);
                assert!(!m.slozeno() && m.cilj().slozeno() || matches!(VRSTE[i], Krstarica(..)), "igra {i} seme {seme}");
                if let Klizanje(n, ..) = VRSTE[i] {
                    assert!(resiva_klizaljka(&m.s, n));
                }
                razlicitih.insert((m.s, m.kraj));
            }
            assert!(razlicitih.len() >= if i == 19 { 15 } else { 25 }, "igra {i}: samo {}", razlicitih.len());
        }
    }
    /// Kula sa slucajnim pocetkom trazi bas onoliko poteza koliko pise.
    #[test]
    fn slucajna_kula_je_teska_kao_prava() {
        for seme in 1..6 {
            let mut m = Mini::default();
            m.otvori_slucajno(0, seme);
            assert_eq!(potezima(m), Some(31));
        }
    }
    /// Po nekoliko rasporeda iz svake tabele se ponovo resi pravim klikovima.
    #[test]
    fn tabela_govori_istinu() {
        std::thread::scope(|sc| {
            for i in [8, 11, 13, 14, 15, 16, 19] {
                sc.spawn(move || {
                    for seme in 1..5 {
                        let mut m = Mini::default();
                        m.otvori_slucajno(i, seme);
                        let n = m.najmanje;
                        assert_eq!(potezima(m), Some(n), "igra {i} seme {seme}");
                    }
                });
            }
        });
    }
    /// Resenja kao nizovi klikova, da ih odigra kod originala: KLIKERI_RESENJA=fajl cargo test --lib -- --ignored resenja_za
    #[test]
    #[ignore]
    fn resenja_za_original() {
        let izlaz = std::thread::scope(|sc| {
            let n: Vec<_> = [0, 1, 2, 3, 6, 8, 9, 10, 11, 13, 14, 15, 16, 19].map(|i| sc.spawn(move || {
                let mut pre: HashMap<(Vec<u8>, Option<usize>), Option<((Vec<u8>, Option<usize>), usize)>> = HashMap::new();
                let m = nova(i);
                pre.insert((m.s.clone(), None), None);
                let mut red = VecDeque::from([m]);
                while let Some(m) = red.pop_front() {
                    for k in (0..26).filter(|k| m.moze(*k)) {
                        let mut x = m.clone();
                        x.potez(k);
                        let (kx, km) = ((x.s.clone(), x.izabrano), (m.s.clone(), m.izabrano));
                        if pre.contains_key(&kx) {
                            continue;
                        }
                        pre.insert(kx.clone(), Some((km, k)));
                        if x.reseno {
                            let (mut put, mut c) = (vec![], kx);
                            while let Some(Some((p, k))) = pre.get(&c) {
                                put.push(k.to_string());
                                c = p.clone();
                            }
                            put.reverse();
                            return format!("{} {}\n", OZNAKA[i], put.join(" "));
                        }
                        red.push_back(x);
                    }
                }
                panic!("igra {i} nema resenje")
            })).into_iter().map(|h| h.join().unwrap()).collect();
            n.concat()
        });
        std::fs::write(std::env::var("KLIKERI_RESENJA").expect("KLIKERI_RESENJA=fajl"), izlaz).unwrap();
    }
}
