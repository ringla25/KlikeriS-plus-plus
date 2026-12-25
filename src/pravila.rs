//! Pravila igre bez ikakve veze sa ekranom i zvukom.

/// xorshift64* - dovoljno dobar za mesanje pitanja, a ponovljiv u testovima.
#[derive(Clone)]
pub struct Slucaj(u64);
impl Slucaj {
    pub fn new(seme: u64) -> Self {
        Slucaj(seme.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    /// 0..n
    pub fn br(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        ((self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize) % n.max(1)
    }
    pub fn promesaj<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.br(i + 1));
        }
    }
}

// ---------------------------------------------------------------- pitanja

#[derive(Clone, Debug)]
pub struct Pitanje {
    pub nivo: u8,
    pub kategorija: u8,
    /// broj pitanja u kategoriji; za 5. nivo broj minuta
    pub broj: u8,
    pub komentar: u8,
    pub ponudjeni: bool,
    pub odgovor: String,
    /// slovo ponudjenog odgovora koje se takodje priznaje
    pub slovo: String,
}
pub fn ucitaj_pitanja(t: &str) -> Vec<Pitanje> {
    t.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let p: Vec<&str> = l.split('|').collect();
            Some(Pitanje {
                nivo: p.first()?.parse().ok()?,
                kategorija: p.get(1)?.parse().ok()?,
                broj: p.get(2)?.parse().ok()?,
                komentar: p.get(3)?.parse().ok()?,
                ponudjeni: *p.get(4)? != "0",
                odgovor: p.get(5)?.to_string(),
                slovo: p.get(6)?.to_string(),
            })
        })
        .collect()
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Ocena {
    Tacno,
    Netacno,
    /// trazi se broj, a otkucano nije broj: igrac dobija jos jednu priliku
    NijeBroj,
}
fn uprosti(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_uppercase().chars() {
        match c {
            'Č' | 'Ć' => o.push('C'),
            'Š' => o.push('S'),
            'Ž' => o.push('Z'),
            'Đ' => o.push_str("DJ"),
            c if c.is_whitespace() => {}
            c => o.push(c),
        }
    }
    o
}
fn broj(s: &str) -> Option<f64> {
    s.replace(',', ".").parse().ok().filter(|v: &f64| v.is_finite())
}
/// Kao u originalu dovoljna su prva cetiri slova, a nasa slova se priznaju i bez kvacica.
pub fn proveri(p: &Pitanje, unos: &str) -> Ocena {
    // nova pitanja smeju da imaju dva ravnopravna oblika: "IGLO;IGLU"
    if let Some((prvi, drugi)) = p.odgovor.split_once(';') {
        let jedan = |o: &str| proveri(&Pitanje { odgovor: o.into(), ..p.clone() }, unos);
        return if jedan(prvi) == Ocena::Tacno { Ocena::Tacno } else { jedan(drugi) };
    }
    let (u, t) = (uprosti(unos), uprosti(&p.odgovor));
    let jeste = |b| if b { Ocena::Tacno } else { Ocena::Netacno };
    if !p.slovo.is_empty() && u.trim_end_matches([')', '.']) == uprosti(&p.slovo) {
        return Ocena::Tacno;
    }
    if let Some(t) = broj(&t) {
        return match broj(&u) {
            Some(v) => jeste((v - t).abs() < 1e-6),
            None => Ocena::NijeBroj,
        };
    }
    let cetiri = |s: &str| s.chars().take(4).collect::<String>();
    // "Đ" neko kuca kao "DJ", a neko kao "D"
    jeste(cetiri(&u) == cetiri(&t) || cetiri(&u.replace("DJ", "D")) == cetiri(&t.replace("DJ", "D")))
}

// ---------------------------------------------------------------- klikeri

/// Redosled boja u imenima slika: crvena, zelena, plava, zuta, ljubicasta.
pub const BOJE: [char; 7] = [' ', 'R', 'G', 'B', 'Y', 'M', 'T'];
pub const PROVIDAN: u8 = 6;
pub type Paket = [u8; 5];

const T1: [u16; 5] = [0x001, 0x004, 0x010, 0x040, 0x100];
const T2: [u16; 15] = [0x002, 0x005, 0x008, 0x011, 0x014, 0x020, 0x041, 0x044, 0x050, 0x080, 0x101, 0x104, 0x110, 0x140, 0x200];
const T3: [u16; 10] = [0x015, 0x045, 0x051, 0x054, 0x105, 0x111, 0x114, 0x141, 0x144, 0x150];
const T4: [u16; 8] = [0x055, 0x082, 0x094, 0x115, 0x142, 0x145, 0x151, 0x154];
const T5: [u16; 4] = [0x119, 0x155, 0x164, 0x245];
const GRUPE: [&[u16]; 5] = [&T1, &T2, &T3, &T4, &T5];

pub fn paket(w: u16) -> Paket {
    std::array::from_fn(|i| (w >> ((4 - i) * 2) & 3) as u8)
}
pub fn ime_paketa(p: &Paket) -> String {
    p.iter().map(|c| (b'0' + c) as char).collect()
}

/// Jedno od devet polja na ekranu za izbor pitanja.
#[derive(Clone, Copy, Debug, Default)]
pub struct Polje {
    pub kategorija: u8,
    /// 1..5; toliko poena i klikera vredi
    pub grupa: u8,
    pub paket: Paket,
}
/// Deli 25 klikera (po 5 od svake boje) na devet pitanja.
pub fn podeli(r: &mut Slucaj) -> [Polje; 9] {
    'iznova: loop {
        let mut mesta: Vec<usize> = (0..9).collect();
        r.promesaj(&mut mesta);
        let mut ost = [5u8; 5];
        let mut o = [Polje::default(); 9];
        for k in (1..=9u8).rev() {
            let g = (k - 1) / 2 + 1;
            let staje: Vec<Paket> = GRUPE[g as usize - 1].iter().map(|w| paket(*w)).filter(|p| (0..5).all(|i| p[i] <= ost[i])).collect();
            if staje.is_empty() {
                continue 'iznova; // original bi se ovde zaglavio
            }
            let p = staje[r.br(staje.len())];
            (0..5).for_each(|i| ost[i] -= p[i]);
            o[mesta[k as usize - 1]] = Polje { kategorija: k, grupa: g, paket: p };
        }
        return o;
    }
}

/// Tabla 5x5 sa pamcenjem vec bodovanih nizova.
#[derive(Clone, Default)]
pub struct Tabla {
    /// [red][kolona], 0 = prazno, 1..5 boje, 6 providan
    pub p: [[u8; 5]; 5],
    bod: [[[bool; 5]; 5]; 4],
}
impl Tabla {
    /// Stavlja kliker i vraca osvojene poene (3 u nizu = 3, svaki sledeci jos 2).
    pub fn stavi(&mut self, x: usize, y: usize, boja: u8) -> i32 {
        self.p[y][x] = boja;
        if boja == PROVIDAN {
            return 0;
        }
        let mut poeni = 0;
        for (s, (dx, dy)) in [(1i32, 1i32), (1, 0), (1, -1), (0, 1)].into_iter().enumerate() {
            let ista = |x: i32, y: i32| (0..5).contains(&x) && (0..5).contains(&y) && self.p[y as usize][x as usize] == boja;
            let (mut a, mut b) = (x as i32, y as i32);
            while ista(a - dx, b - dy) {
                a -= dx;
                b -= dy;
            }
            let mut niz = vec![];
            while ista(a, b) {
                niz.push((a as usize, b as usize));
                a += dx;
                b += dy;
            }
            if niz.len() < 3 {
                continue;
            }
            let vec_bod = niz.iter().filter(|(u, v)| self.bod[s][*v][*u] && (*u, *v) != (x, y)).count();
            for n in vec_bod + 1..=niz.len() {
                poeni += match n {
                    3 => 3,
                    4 | 5 => 2,
                    _ => 0,
                };
            }
            niz.iter().for_each(|(u, v)| self.bod[s][*v][*u] = true);
        }
        poeni
    }
    /// Kuda ide providan kliker: slobodno polje najblize tezistu tvojih klikera.
    pub fn cilj_providnog(&self, r: &mut Slucaj) -> Option<(usize, usize)> {
        let (mut sx, mut sy, mut n) = (3, 3, 1);
        for y in 0..5 {
            for x in 0..5 {
                if (1..6).contains(&self.p[y][x]) {
                    sx += x as i32 + 1;
                    sy += y as i32 + 1;
                    n += 1;
                }
            }
        }
        // Delphi Round zaokruzuje polovinu na parni broj
        let c = |s: i32| (s as f64 / n as f64).round_ties_even() as i32 - 1;
        let (cx, cy) = (c(sx), c(sy));
        let mut naj = (i32::MAX, vec![]);
        for y in 0..5 {
            for x in 0..5 {
                if self.p[y][x] == 0 {
                    let d = (x as i32 - cx).pow(2) + (y as i32 - cy).pow(2);
                    if d < naj.0 {
                        naj = (d, vec![]);
                    }
                    if d == naj.0 {
                        naj.1.push((x, y));
                    }
                }
            }
        }
        (!naj.1.is_empty()).then(|| naj.1[r.br(naj.1.len())])
    }
}

// ---------------------------------------------------------------- slagalica

pub const POCECI: [[u8; 16]; 5] = [
    [0, 1, 2, 3, 6, 7, 9, 10, 12, 4, 8, 11, 13, 15, 5, 14],
    [1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15, 4, 8, 12, 0],
    [0, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1],
    [5, 6, 7, 8, 1, 2, 3, 4, 13, 14, 15, 0, 9, 10, 12, 11],
    [1, 3, 5, 7, 9, 11, 13, 15, 2, 4, 6, 8, 10, 12, 14, 0],
];
#[derive(Clone, Debug)]
pub struct Slagalica(pub [u8; 16]);
impl Slagalica {
    pub const RESENO: [u8; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0];
    /// Raspored koji ne moze da se slozi popravlja se zamenom dve plocice.
    pub fn nova(raspored: usize) -> Self {
        let mut s = Slagalica(POCECI[raspored]);
        if !s.resiva() {
            let mut i = (0..16).filter(|i| s.0[*i] != 0);
            let (a, b) = (i.next().unwrap(), i.next().unwrap());
            s.0.swap(a, b);
        }
        s
    }
    pub fn resiva(&self) -> bool {
        let v: Vec<u8> = self.0.iter().copied().filter(|v| *v != 0).collect();
        let inv = (0..15).flat_map(|i| (i + 1..15).map(move |j| (i, j))).filter(|(i, j)| v[*i] > v[*j]).count();
        (inv + 3 - self.prazno() / 4) % 2 == 0
    }
    pub fn prazno(&self) -> usize {
        self.0.iter().position(|v| *v == 0).unwrap()
    }
    pub fn pomeri(&mut self, i: usize) -> bool {
        let p = self.prazno();
        let (dx, dy) = ((i % 4).abs_diff(p % 4), (i / 4).abs_diff(p / 4));
        if dx + dy == 1 {
            self.0.swap(i, p);
        }
        dx + dy == 1
    }
    pub fn slozena(&self) -> bool {
        self.0 == Self::RESENO
    }
    pub fn pogresnih(&self) -> usize {
        (0..16).filter(|i| self.0[*i] != Self::RESENO[*i]).count()
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn p(odg: &str, slovo: &str) -> Pitanje {
        Pitanje { nivo: 1, kategorija: 1, broj: 1, komentar: 0, ponudjeni: false, odgovor: odg.into(), slovo: slovo.into() }
    }
    #[test]
    fn provera_odgovora() {
        use Ocena::*;
        for (odg, slovo, unos, o) in [
            ("DAMBO", "", "dambo", Tacno),
            ("DAMBO", "", " Damb ", Tacno),
            ("DAMBO", "", "dam", Netacno),
            ("DAMBO", "", "", Netacno),
            ("SNEZANA", "B", "Snežana", Tacno),
            ("SNEZANA", "B", "b", Tacno),
            ("SNEZANA", "B", "b)", Tacno),
            ("SNEZANA", "B", "a", Netacno),
            ("PCELA", "", "pčela", Tacno),
            ("RADJA", "", "Rađa", Tacno),
            ("RADA", "", "Rađa", Tacno),
            ("63", "", "63", Tacno),
            ("63", "", "63,0", Tacno),
            ("7.5", "", "7,5", Tacno),
            ("63", "", "64", Netacno),
            ("63", "", "sezdeset", NijeBroj),
            ("63", "", "", NijeBroj),
        ] {
            assert_eq!(proveri(&p(odg, slovo), unos), o, "{odg} <- {unos:?}");
        }
    }
    #[test]
    fn svako_pitanje_priznaje_svoj_odgovor() {
        let iz = crate::disk::Izvori::za_probu();
        let v = iz.pitanja();
        assert!(v.len() >= 237, "{}", v.len());
        for q in &v {
            q.odgovor.split(';').for_each(|o| assert_eq!(proveri(q, o), Ocena::Tacno, "{q:?}"));
            assert_ne!(proveri(q, "xyzw"), Ocena::Tacno, "{q:?}");
        }
        for niv in [1, 4] {
            for k in 1..=9 {
                assert!(v.iter().any(|q| q.nivo == niv && q.kategorija == k));
            }
        }
    }
    #[test]
    fn podela_uvek_deli_po_pet_od_svake_boje() {
        let mut r = Slucaj::new(3);
        for _ in 0..20000 {
            let d = podeli(&mut r);
            let mut z = [0; 5];
            d.iter().for_each(|q| (0..5).for_each(|i| z[i] += q.paket[i]));
            assert_eq!(z, [5; 5]);
            for q in d {
                assert_eq!(q.paket.iter().sum::<u8>(), q.grupa);
            }
        }
    }
    #[test]
    fn bodovanje_nizova() {
        let mut t = Tabla::default();
        assert_eq!((0..5).map(|x| t.stavi(x, 0, 1)).collect::<Vec<_>>(), [0, 0, 3, 2, 2]);
        let mut t = Tabla::default(); // spajanje: 2 + rupa + 2
        for x in [0, 1, 3, 4] {
            assert_eq!(t.stavi(x, 2, 2), 0);
        }
        assert_eq!(t.stavi(2, 2, 2), 7);
        let mut t = Tabla::default(); // krst: vodoravno i uspravno odjednom
        for (x, y) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
            assert_eq!(t.stavi(x, y, 3), 0);
        }
        assert_eq!(t.stavi(1, 1, 3), 6);
        let mut t = Tabla::default(); // providni ne donosi nista
        assert_eq!((0..5).map(|x| t.stavi(x, x, PROVIDAN)).sum::<i32>(), 0);
    }
    #[test]
    fn providni_kliker_ide_na_slobodno_polje() {
        let mut r = Slucaj::new(1);
        let mut t = Tabla::default();
        assert_eq!(t.cilj_providnog(&mut r), Some((2, 2)));
        for _ in 0..25 {
            let (x, y) = t.cilj_providnog(&mut r).unwrap();
            assert_eq!(t.p[y][x], 0);
            t.stavi(x, y, PROVIDAN);
        }
        assert_eq!(t.cilj_providnog(&mut r), None);
    }
    #[test]
    fn slagalice_mogu_da_se_sloze() {
        for i in 0..5 {
            println!("original {i}: resiv={}", Slagalica(POCECI[i]).resiva());
            assert!(Slagalica::nova(i).resiva());
        }
        // proba parnosti: slucajni potezi iz resenog stanja moraju da ostanu resivi
        let mut s = Slagalica(Slagalica::RESENO);
        let mut r = Slucaj::new(9);
        for _ in 0..5000 {
            s.pomeri(r.br(16));
            assert!(s.resiva());
        }
        s.0 = Slagalica::RESENO;
        s.0.swap(0, 1);
        assert!(!s.resiva());
    }
    #[test]
    fn png_cita_isto_sto_i_pil() {
        // tests/png.txt pravi alat: ime sirina visina zbir (FNV-1a nad RGBA)
        let koren = env!("CARGO_MANIFEST_DIR");
        for l in std::fs::read_to_string(format!("{koren}/tests/png.txt")).unwrap().lines() {
            let c: Vec<&str> = l.split(' ').collect();
            // slike iz licnog paketa ne postoje u svakoj kopiji
            let Ok(d) = std::fs::read(format!("{koren}/data/img/{}", c[0])) else { continue };
            let s = crate::png::ucitaj(&d).expect(c[0]);
            let z = s.px.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3));
            assert_eq!((s.w.to_string().as_str(), s.h.to_string().as_str(), format!("{z:x}").as_str()), (c[1], c[2], c[3]), "{}", c[0]);
        }
    }
}
