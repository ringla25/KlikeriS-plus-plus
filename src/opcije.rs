//! Podesavanja igre i njihova tabla. Bez SDL-a: glavna petlja ih samo primenjuje.
use crate::crt::VRSTA;
use crate::igra::{Crtez, Nacin, Taster};
use crate::ploca::{dugme, naslov, natpis, CELA, CRV, LJUB};

#[derive(Clone, Debug, PartialEq)]
pub struct Opcije {
    pub prikaz: Nacin,
    pub ceo_ekran: bool,
    /// slika starog televizora: 0 iskljuceno, a ostale vrste su u crt.rs
    pub crt: u8,
    /// 0 originalne slike i snimci iz 2002, 1 uvecane AI modelom, 2 precrtane u HD
    pub grafika: u8,
    /// glas, efekti i muzika, od 0 do 10
    pub jacine: [u8; 3],
    pub preskoci: bool,
    pub obrnute_strelice: bool,
    pub spice: bool,
    /// u TV rezimu koristi sistemsku Android TV tastaturu umesto ugradjene ekran-tastature
    pub sistemska_tastatura: bool,
    /// da li je igra u TV rezimu (prikazuje opciju za tastaturu); ne upisuje se
    pub tv_rezim: bool,
    /// najveci izbor kvaliteta koji ova instalacija ima; ne upisuje se
    pub grafika_do: u8,
    /// jacina muzike pre nego sto je korisnik promeni: u originalu je nije bilo
    pub muzika_na_pocetku: u8,
}
impl Default for Opcije {
    fn default() -> Self {
        Opcije {
            prikaz: Nacin::Original,
            ceo_ekran: true,
            crt: 1,
            grafika: 2,
            jacine: [10, 10, 4],
            preskoci: false,
            obrnute_strelice: false,
            spice: true,
            sistemska_tastatura: false,
            tv_rezim: false,
            grafika_do: 2,
            muzika_na_pocetku: 4,
        }
    }
}
impl Opcije {
    pub fn za(grafika_do: u8, muzika: u8) -> Opcije {
        Opcije { grafika_do, muzika_na_pocetku: muzika, jacine: [10, 10, muzika], ..Opcije::default() }
    }
    pub fn redova(&self) -> usize {
        if self.tv_rezim { REDOVA_TV } else { REDOVA }
    }
}
const REDOVA: usize = 10;
const REDOVA_TV: usize = 11;
const NAZIVI: [&str; REDOVA_TV] = [
    "Izgled slike",
    "Ceo ekran",
    "Slika starog televizora",
    "Kvalitet slika",
    "Jačina glasa",
    "Jačina efekata",
    "Jačina muzike",
    "Dugme Preskoči",
    "Obrnute strelice u slagalici",
    "Uvodne špice",
    "Tastatura na TV",
];
const PRIKAZI: [&str; 3] = ["Original", "Razvučeno", "Široko"];
const CRT: [&str; VRSTA as usize] = ["Isključeno", "Blago", "Trinitron", "Stari televizor", "Studijski monitor", "Loša antena", "VHS kaseta"];
const Y0: f32 = 66.0;
const KORAK: f32 = 24.6;
const VH: f32 = 23.0;
const VX: f32 = 294.0;
const VW: f32 = 180.0;
/// klizac: 10 podeoka
const KX: f32 = 300.0;
const KW: f32 = 164.0;
const POCETNA: (f32, f32, f32, f32) = (46., 316., 170., 28.);
const ZATVORI: (f32, f32, f32, f32) = (392., 316., 84., 28.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Promena {
    Nista,
    /// broj reda koji je promenjen
    Red(usize),
    Sve,
    Zatvori,
}
#[derive(Default)]
pub struct Tabla {
    pub red: Option<usize>,
    vuce: Option<usize>,
}
fn u((a, b, w, h): (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    x >= a && x < a + w && y >= b && y < b + h
}
fn mere_redova(tv: bool) -> (f32, f32, f32) {
    if tv { (60.0, 23.0, 21.5) } else { (Y0, KORAK, VH) }
}
fn red_na(o: &Opcije, x: f32, y: f32) -> Option<usize> {
    let (y0, korak, _) = mere_redova(o.tv_rezim);
    let r = (y - y0) / korak;
    ((40.0..484.0).contains(&x) && (0.0..o.redova() as f32).contains(&r)).then_some(r as usize)
}
impl Opcije {
    pub fn citaj(&mut self, kljuc: &str, v: &str) {
        let da = v == "1";
        let jacina = |j: &mut u8| {
            if let Ok(n) = v.parse::<u8>() {
                *j = n.min(10);
            }
        };
        match kljuc {
            "prikaz" => self.prikaz = Nacin::iz(v).unwrap_or_default(),
            "ceo_ekran" => self.ceo_ekran = da,
            "crt" => self.crt = v.parse().unwrap_or(1).min(VRSTA - 1),
            "grafika" => self.grafika = v.parse().unwrap_or(2).min(2),
            "glas" => jacina(&mut self.jacine[0]),
            "efekti" => jacina(&mut self.jacine[1]),
            "muzika" => jacina(&mut self.jacine[2]),
            "preskoci" => self.preskoci = da,
            "obrnute_strelice" => self.obrnute_strelice = da,
            "spice" => self.spice = da,
            "sistemska_tastatura" => self.sistemska_tastatura = da,
            _ => {}
        }
    }
    pub fn pisi(&self) -> String {
        let [g, e, m] = self.jacine;
        format!(
            "prikaz {}\nceo_ekran {}\ncrt {}\ngrafika {}\nglas {g}\nefekti {e}\nmuzika {m}\npreskoci {}\nobrnute_strelice {}\nspice {}\nsistemska_tastatura {}\n",
            self.prikaz.ime(),
            self.ceo_ekran as u8,
            self.crt,
            self.grafika,
            self.preskoci as u8,
            self.obrnute_strelice as u8,
            self.spice as u8,
            self.sistemska_tastatura as u8
        )
    }
    pub fn pomeri(&mut self, red: usize, smer: i32) -> Promena {
        match red {
            0 => self.prikaz = if smer > 0 { self.prikaz.sledeci() } else { self.prikaz.sledeci().sledeci() },
            1 => self.ceo_ekran ^= true,
            2 => self.crt = (self.crt as i32 + smer).rem_euclid(VRSTA as i32) as u8,
            3 => self.grafika = (self.grafika.min(self.grafika_do) as i32 + smer).rem_euclid(self.grafika_do as i32 + 1) as u8,
            4..=6 => {
                let j = &mut self.jacine[red - 4];
                let n = (*j as i32 + smer).clamp(0, 10) as u8;
                if n == *j {
                    return Promena::Nista;
                }
                *j = n;
            }
            7 => self.preskoci ^= true,
            8 => self.obrnute_strelice ^= true,
            9 => self.spice ^= true,
            10 if self.tv_rezim => self.sistemska_tastatura ^= true,
            _ => return Promena::Nista,
        }
        Promena::Red(red)
    }
    fn klizac(&mut self, red: usize, x: f32) -> Promena {
        let n = ((x - KX) / KW * 10.0).round().clamp(0.0, 10.0) as u8;
        if std::mem::replace(&mut self.jacine[red - 4], n) == n { Promena::Nista } else { Promena::Red(red) }
    }
}
impl Tabla {
    pub fn klikabilno(&self, o: &Opcije, x: f32, y: f32) -> bool {
        u(POCETNA, x, y) || u(ZATVORI, x, y) || red_na(o, x, y).is_some()
    }
    pub fn mis(&mut self, o: &mut Opcije, x: f32, y: f32) -> Promena {
        if let Some(r) = self.vuce {
            return o.klizac(r, x);
        }
        self.red = red_na(o, x, y);
        Promena::Nista
    }
    pub fn klik(&mut self, o: &mut Opcije, x: f32, y: f32) -> Promena {
        if u(ZATVORI, x, y) {
            return Promena::Zatvori;
        }
        if u(POCETNA, x, y) {
            let tv = o.tv_rezim;
            *o = Opcije::za(o.grafika_do, o.muzika_na_pocetku);
            o.tv_rezim = tv;
            return Promena::Sve;
        }
        match red_na(o, x, y) {
            Some(r @ 4..=6) if x >= KX - 12.0 => {
                self.vuce = Some(r);
                o.klizac(r, x)
            }
            Some(4..=6) | None => Promena::Nista,
            Some(r) => o.pomeri(r, 1),
        }
    }
    pub fn pusti(&mut self) {
        self.vuce = None;
    }
    pub fn taster(&mut self, o: &mut Opcije, t: Taster) -> Promena {
        let r = self.red;
        let n = o.redova();
        match t {
            Taster::Izlaz => return Promena::Zatvori,
            Taster::Dole => self.red = Some(r.map_or(0, |r| (r + 1) % n)),
            Taster::Gore => self.red = Some(r.map_or(n - 1, |r| (r + n - 1) % n)),
            Taster::Levo => return r.map_or(Promena::Nista, |r| o.pomeri(r, -1)),
            Taster::Desno | Taster::Potvrda | Taster::Razmak => return r.map_or(Promena::Nista, |r| o.pomeri(r, 1)),
            _ => {}
        }
        Promena::Nista
    }
    pub fn scena(&self, o: &Opcije, v: &mut Vec<Crtez>, px: f32, py: f32) {
        let mut l = vec![Crtez::Slika("MINI_PRAZNA".into(), 0.0, 0.0, 518.0, 390.0, CELA)];
        naslov(&mut l, "Podešavanja", (100.0, 24.0, 318.0, 36.0), 27.0);
        let (y0, korak, vh) = mere_redova(o.tv_rezim);
        for (r, ime) in NAZIVI[..o.redova()].iter().enumerate() {
            let y = y0 + korak * r as f32;
            natpis(&mut l, ime, 48.0, y + 1.5, if o.tv_rezim { 16.5 } else { 17.5 }, if self.red == Some(r) { CRV } else { LJUB });
            let da = |d: bool| if d { "Da" } else { "Ne" };
            let t = match r {
                0 => PRIKAZI[o.prikaz as usize],
                1 => da(o.ceo_ekran),
                2 => CRT[o.crt as usize],
                3 => match (o.grafika.min(o.grafika_do), o.grafika_do) {
                    (0, _) => "Original 2002",
                    (_, 1) => "Izoštreno",
                    (1, _) => "AI uvećano",
                    _ => "HD precrtano",
                },
                7 => da(o.preskoci),
                8 => da(o.obrnute_strelice),
                9 => da(o.spice),
                10 => if o.sistemska_tastatura { "Android TV" } else { "Ugrađena" },
                _ => {
                    let j = o.jacine[r - 4] as f32 / 10.0;
                    // klizac: uze i kliker na njemu
                    l.push(Crtez::Slika("MP_LH0".into(), KX - 6.0, y - 1.5, KW + 12.0, 24.0, CELA));
                    let b = if j > 0.0 { "KLIK_Y" } else { "KLIK_T" };
                    l.push(Crtez::Slika(b.into(), KX + KW * j - 10.5, y + 0.5, 21.0, 21.0, CELA));
                    continue;
                }
            };
            let boja = if self.red == Some(r) { "ZUT" } else if t == "Ne" || t == "Isključeno" { "SIV" } else { "ZEL" };
            dugme(&mut l, (VX, y, VW, vh), t, boja);
        }
        dugme(&mut l, POCETNA, "Vrati početno", "ZUT");
        dugme(&mut l, ZATVORI, "Zatvori", "PLA");
        for mut c in l {
            c.pomeri(px, py);
            v.push(c);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn upis_i_citanje_su_isti() {
        let o = Opcije {
            prikaz: Nacin::Siroko,
            ceo_ekran: false,
            crt: 2,
            grafika: 0,
            spice: false,
            jacine: [3, 0, 10],
            preskoci: true,
            obrnute_strelice: true,
            sistemska_tastatura: true,
            ..Opcije::default()
        };
        let mut n = Opcije::default();
        o.pisi().lines().for_each(|l| n.citaj(l.split_once(' ').unwrap().0, l.split_once(' ').unwrap().1));
        assert_eq!(n, o);
        for (k, v) in [("glas", "99"), ("crt", "9"), ("muzika", "x"), ("prikaz", "?")] {
            n.citaj(k, v);
        }
        assert_eq!((n.jacine, n.crt, n.prikaz), ([10, 0, 10], VRSTA - 1, Nacin::Original));
    }
    #[test]
    fn tv_tastatura_opcija() {
        let mut o = Opcije { tv_rezim: false, ..Opcije::default() };
        assert_eq!(o.redova(), 10);
        assert_eq!(o.pomeri(10, 1), Promena::Nista);
        o.tv_rezim = true;
        assert_eq!(o.redova(), 11);
        let mut t = Tabla { red: Some(0), vuce: None };
        t.taster(&mut o, Taster::Gore);
        assert_eq!(t.red, Some(10));
        assert_eq!(t.taster(&mut o, Taster::Potvrda), Promena::Red(10));
        assert!(o.sistemska_tastatura);
        assert_eq!(t.klik(&mut o, POCETNA.0 + 10.0, POCETNA.1 + 10.0), Promena::Sve);
        assert!(!o.sistemska_tastatura && o.tv_rezim);
    }
    #[test]
    fn klizac_se_vuce_i_van_reda() {
        let (mut t, mut o) = (Tabla::default(), Opcije::default());
        let y = Y0 + KORAK * 6.5;
        assert_eq!(t.klik(&mut o, KX + KW, y), Promena::Red(6));
        assert_eq!(o.jacine[2], 10);
        assert_eq!(t.mis(&mut o, KX - 80.0, y + 200.0), Promena::Red(6));
        assert_eq!(o.jacine[2], 0);
        t.pusti();
        assert_eq!(t.mis(&mut o, KX + KW, y), Promena::Nista);
        assert_eq!(o.jacine[2], 0);
    }
}
