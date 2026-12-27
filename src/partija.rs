//! Pravila igre za jednog do pet igraca. Ovde nema ni ekrana, ni zvuka, ni misa: partija prima poruke
//! (ko, sta) i odbija one koje nisu na redu. Isto seme i isti niz poruka uvek daju istu partiju,
//! pa poruke jednog dana mogu da putuju i preko mreze.
use crate::igra::{Katalog, Taster};
use crate::igraonica::{napravi, BROJ, OPISI};
use crate::pitalice::{DaNe, Slozi, Upit, U_NIZU};
use crate::pravila::{za_providan, Pitanje, Slucaj, PROVIDAN};
use crate::zadatak::{Ishod, Zadatak};
use std::collections::BTreeSet;

pub const IGRACA: usize = 5;
pub const DUZINA: usize = 10;
/// koliko sekundi sledeci igrac ima da odluci da li pokusava
pub const NUDI: f32 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Poruka {
    /// protekle milisekunde; jedina poruka koja ne pripada igracu
    Vreme(u16),
    /// potvrda: pocni, dalje, prihvati
    Dalje,
    Polje(usize),
    /// klik i taster u samom zadatku, u merama table 525x300 (ili panela, ako je tabla puna)
    Klik(f32, f32),
    Taster(Taster),
    Odustani,
    Pokusaj,
    Preskoci,
    Stavi(usize, usize),
}
#[derive(Clone, Debug, PartialEq)]
pub enum Javlja {
    Zvuk(u8),
    Govor(String),
    StaniGovor,
    Tacno,
    Netacno,
    /// kao Netacno, ali zato sto je vreme isteklo
    Isteklo,
    /// ostalo je jos ovoliko sekundi: 60, 30, 10 i 5
    Ostalo(u8),
    /// kradljivac je pogresio i gubi bodove
    Kazna(i32),
    /// kliker je spusten; bodovi i duzina najduzeg niza (0 ako ga nema)
    Spusten(i32, usize),
    /// krece providan kliker
    Providan,
    /// providan kliker je presao na sledece polje
    Korak,
    Kraj,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Faza {
    /// izvucen redosled ceka potvrdu
    Redosled,
    Izbor,
    /// karton sa opisom zadatka; sat jos ne ide
    Najava,
    Zadatak,
    /// sledeci igrac bira da li pokusava
    Nudi,
    /// vidi se resen ili otkriven zadatak
    Ishod,
    Postavlja,
    /// niko nije resio: providan kliker sam ide preko table do svog polja
    Providan,
    Kraj,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Vrsta {
    Pitanje(u8),
    DaNe(usize),
    Slozi,
    Mini(usize),
}
pub struct Zadato {
    pub vrsta: Vrsta,
    pub bodova: i32,
    /// boje klikera; u igri vise igraca vazi samo koliko ih je
    pub klikeri: Vec<u8>,
    pub vreme: f32,
    pub otvoreno: bool,
    /// ko ga je resio, ako je iko
    pub resio: Option<usize>,
    seme: u64,
    spremno: Option<Box<dyn Zadatak>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Igrac {
    pub ime: String,
    pub boja: u8,
    pub bodovi: i32,
    /// od toga nizovi na tabli
    pub od_nizova: i32,
    pub tacnih: u32,
    pub ukradenih: u32,
    /// bodovi izgubljeni zbog neuspelih kradja
    pub kazna: i32,
}
/// Kvadratna tabla bilo koje velicine. Nizovi od 3, 4 i 5 vrede 3, 5 i 7, a svaki sledeci kliker jos 2.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Mreza {
    pub n: usize,
    pub p: Vec<u8>,
    bod: Vec<[bool; 4]>,
}
impl Mreza {
    pub fn nova(n: usize) -> Self {
        Mreza { n, p: vec![0; n * n], bod: vec![[false; 4]; n * n] }
    }
    pub fn slobodnih(&self) -> usize {
        self.p.iter().filter(|b| **b == 0).count()
    }
    pub fn najduzi_niz(&self, x: usize, y: usize) -> usize {
        let (n, b) = (self.n as i32, self.p[y * self.n + x]);
        let ista = |x: i32, y: i32| (0..n).contains(&x) && (0..n).contains(&y) && self.p[(y * n + x) as usize] == b;
        let krak = |dx: i32, dy: i32| (1..n).take_while(|k| ista(x as i32 + dx * k, y as i32 + dy * k)).count();
        [(1, 0), (0, 1), (1, 1), (1, -1)].iter().map(|(a, b)| 1 + krak(*a, *b) + krak(-a, -b)).max().unwrap()
    }
    /// Stavlja kliker i vraca osvojene bodove i polja nizova koji su ih doneli.
    pub fn stavi(&mut self, x: usize, y: usize, boja: u8) -> (i32, Vec<usize>) {
        let n = self.n as i32;
        self.p[y * self.n + x] = boja;
        let (mut poeni, mut svetli) = (0, vec![]);
        if boja == PROVIDAN {
            return (0, svetli);
        }
        for (s, (dx, dy)) in [(1i32, 1i32), (1, 0), (1, -1), (0, 1)].into_iter().enumerate() {
            let ista = |x: i32, y: i32| (0..n).contains(&x) && (0..n).contains(&y) && self.p[(y * n + x) as usize] == boja;
            let (mut a, mut b) = (x as i32, y as i32);
            while ista(a - dx, b - dy) {
                (a, b) = (a - dx, b - dy);
            }
            let mut niz = vec![];
            while ista(a, b) {
                niz.push((b * n + a) as usize);
                (a, b) = (a + dx, b + dy);
            }
            if niz.len() < 3 {
                continue;
            }
            let vec_bod = niz.iter().filter(|i| self.bod[**i][s]).count();
            poeni += (vec_bod + 1..=niz.len()).map(|k| if k == 3 { 3 } else if k > 3 { 2 } else { 0 }).sum::<i32>();
            niz.iter().for_each(|i| self.bod[*i][s] = true);
            svetli.extend(niz);
        }
        (poeni, svetli)
    }
}

/// Sta sve moze da stoji iza broja osim mini igara: kljuc, ime i koliko cesto dolazi (od sto).
pub const IZ_KVIZA: [(&str, &str, usize); 4] = [("pitanja", "Pitanja iz kviza", 36), ("mozgalice", "Mozgalice", 8), ("dane", "Da ili ne", 10), ("slagalica", "Slagalica", 5)];
const MINI: usize = 41;
/// Izvlaci bez ponavljanja dok ima, pa kad se potrosi, mesa sve iz pocetka.
struct Spil<T> {
    svi: Vec<T>,
    red: Vec<T>,
}
impl<T: Clone> Spil<T> {
    fn novi(svi: Vec<T>) -> Self {
        Spil { svi, red: vec![] }
    }
    fn vuci(&mut self, r: &mut Slucaj) -> T {
        if self.red.is_empty() {
            self.red = self.svi.clone();
            r.promesaj(&mut self.red);
        }
        self.red.pop().unwrap()
    }
}

pub struct Partija {
    /// vec u izvucenom redosledu
    pub igraci: Vec<Igrac>,
    pub polja: Vec<Zadato>,
    pub mreza: Mreza,
    pub faza: Faza,
    /// ko je otvorio polje, i ko sada resava, bira ili postavlja
    pub na_redu: usize,
    pub igra: usize,
    pub polje: usize,
    pub zadatak: Option<Box<dyn Zadatak>>,
    /// vreme ovog pokusaja, i koliko je ostalo
    pub ukupno: f32,
    pub ostalo: f32,
    /// citanje pitanja: dok traje, sat stoji
    pub cita: f32,
    /// klikeri i bodovi koji su jos u igri; kod "da ili ne" jedan deo je vec osvojen
    ulog: usize,
    ulog_bodova: i32,
    /// koliko klikera i bodova je ovaj igrac pokupio u ovom pokusaju (samo "da ili ne")
    uzeo: (usize, i32),
    /// odakle je krenuo ovaj pokusaj kod "da ili ne"
    od: usize,
    pokusaj: u32,
    /// koji sve cekaju da postave klikere
    red: Vec<(usize, u8)>,
    pub poslednji_niz: Vec<usize>,
    pub poslednji: Option<(usize, usize)>,
    /// ko pokusa da ukrade klikere i pogresi gubi bodove: prvi 1, sledeci 2 i tako dalje
    pub kazna: bool,
    /// put providnog klikera, od cilja ka pocetku, i vreme do sledeceg koraka
    put: Vec<(usize, usize)>,
    do_koraka: f32,
    /// gde je providan kliker dok putuje
    pub providan: Option<(usize, usize)>,
    pub javlja: Vec<Javlja>,
    r: Slucaj,
}

/// Klikeri, bodovi i sekunde za kraci oblik svake mini igre, istim redom kao u meniju.
#[rustfmt::skip]
pub const TEZINA: [(u8, i32, u16); BROJ] = [
    (3, 6, 150), (4, 8, 240), (5, 10, 360), (3, 6, 180), (5, 10, 420), (5, 10, 600), (4, 8, 300), (5, 10, 420), (3, 7, 180), (5, 10, 300),
    (4, 8, 240), (3, 6, 180), (4, 8, 240), (4, 8, 240), (3, 6, 180), (5, 10, 360), (4, 9, 300), (2, 5, 150), (4, 8, 240), (2, 5, 120),
    (2, 4, 90), (2, 4, 60), (3, 6, 150), (3, 6, 90), (3, 6, 90), (2, 5, 60), (2, 4, 60), (1, 3, 30), (2, 5, 40), (3, 6, 60),
    (2, 5, 90), (1, 3, 40), (1, 3, 40), (1, 3, 40), (4, 8, 150), (4, 8, 360), (4, 8, 300), (3, 6, 180), (4, 8, 360), (2, 5, 75),
    (2, 5, 60), (2, 4, 50), (3, 6, 70), (3, 6, 45), (3, 6, 75),
    // pitanja iz Kefala, opste znanje, kineska dama, losi susedi
    (3, 7, 120), (1, 3, 35), (4, 7, 240), (3, 6, 180),
];
/// Tezina pitanja iz kviza po kategoriji 1..9; cetvrti nivo nosi bod vise.
fn tezina_pitanja(p: &Pitanje) -> (u8, i32, u16) {
    if p.nivo == 5 {
        // peti nivo je u kvizu imao 2 do 8 minuta, ali tamo niko ne ceka na red
        return (5, 10, 60 + 20 * p.broj as u16);
    }
    let g = (p.kategorija.clamp(1, 9) - 1) / 2 + 1;
    let b = [3, 3, 4, 5, 6, 7, 8, 9, 10][p.kategorija.clamp(1, 9) as usize - 1] + (p.nivo == 4) as i32;
    (g, b.min(10), 20 + 10 * g as u16)
}
impl Partija {
    /// `duzina` je broj zadataka po igracu. Igraci dolaze redom kojim su upisani, a redosled se izvlaci.
    pub fn nova(igraci: &[(String, u8)], duzina: usize, seme: u64, kat: &Katalog, pitanja: &[Pitanje], bez: &BTreeSet<String>) -> Self {
        let mut r = Slucaj::new(seme);
        let mut igraci: Vec<Igrac> = igraci.iter().map(|(ime, boja)| Igrac { ime: ime.clone(), boja: *boja, ..Igrac::default() }).collect();
        r.promesaj(&mut igraci);
        let polja = Self::izvuci(igraci.len() * duzina, &mut r, kat, pitanja, bez);
        // u najgorem slucaju se osvoje bas svi klikeri, i tada tabla mora da ih primi
        let svega: usize = polja.iter().map(|p| p.klikeri.len()).sum();
        let n = (5..).find(|n| n * n >= svega).unwrap();
        Partija {
            igraci,
            polja,
            mreza: Mreza::nova(n),
            faza: Faza::Redosled,
            na_redu: 0,
            igra: 0,
            polje: 0,
            zadatak: None,
            ukupno: 0.0,
            ostalo: 0.0,
            cita: 0.0,
            ulog: 0,
            ulog_bodova: 0,
            uzeo: (0, 0),
            od: 0,
            pokusaj: 0,
            red: vec![],
            poslednji_niz: vec![],
            poslednji: None,
            kazna: false,
            put: vec![],
            do_koraka: 0.0,
            providan: None,
            javlja: vec![],
            r,
        }
    }
    /// `bez` su kljucevi onoga sto igraci ne zele; ako ne ostane nista, igra se sa svim.
    fn izvuci(koliko: usize, r: &mut Slucaj, kat: &Katalog, pitanja: &[Pitanje], bez: &BTreeSet<String>) -> Vec<Zadato> {
        let sme = |k: &str| !bez.contains(k);
        let mut obicna = Spil::novi(pitanja.iter().filter(|p| p.nivo == 1 || p.nivo == 4).collect());
        let mut peta = Spil::novi(pitanja.iter().filter(|p| p.nivo == 5).collect());
        let mut mini = Spil::novi(kat.mini.iter().copied().filter(|i| sme(OPISI[*i].kljuc)).collect());
        let mut tvrdnje = Spil::novi(kat.bumbam.clone());
        let ima = [!obicna.svi.is_empty(), !peta.svi.is_empty(), tvrdnje.svi.len() >= U_NIZU, kat.mozaika > 0];
        let mut cesto: Vec<usize> = (0..4).map(|i| if ima[i] && sme(IZ_KVIZA[i].0) { IZ_KVIZA[i].2 } else { 0 }).collect();
        cesto.push(if mini.svi.is_empty() { 0 } else { MINI });
        if cesto.iter().sum::<usize>() == 0 {
            return if bez.is_empty() { vec![] } else { Self::izvuci(koliko, r, kat, pitanja, &BTreeSet::new()) };
        }
        // boje za igru jednog igraca: podjednako od svake
        let mut kesa: Vec<u8> = vec![];
        (0..koliko)
            .map(|_| {
                let seme = r.br(1 << 30) as u64;
                let mut x = r.br(cesto.iter().sum());
                let sta = cesto.iter().position(|c| x < *c || { x -= c; false }).unwrap();
                let (vrsta, (k, bodova, vreme), spremno): (_, _, Option<Box<dyn Zadatak>>) = match sta {
                    2 => {
                        let t = (0..U_NIZU).map(|_| tvrdnje.vuci(r)).collect();
                        (Vrsta::DaNe(U_NIZU), (4, 10, 60), Some(Box::new(DaNe::nova(t))))
                    }
                    3 => (Vrsta::Slozi, (4, 8, 300), Some(Box::new(Slozi::nova(seme, r.br(kat.mozaika) + 1)))),
                    4 => {
                        let i = mini.vuci(r);
                        (Vrsta::Mini(i), TEZINA[i], None)
                    }
                    _ => {
                        let p = if sta == 1 { &mut peta } else { &mut obicna }.vuci(r);
                        let t = tezina_pitanja(p);
                        (Vrsta::Pitanje(p.nivo), t, Some(Box::new(Upit::nova(p.clone(), kat, t.2 as f32))))
                    }
                };
                let klikeri = (0..k)
                    .map(|_| {
                        if kesa.is_empty() {
                            kesa = (1..=5).flat_map(|b| [b; 5]).collect();
                            r.promesaj(&mut kesa);
                        }
                        kesa.pop().unwrap()
                    })
                    .collect();
                Zadato { vrsta, bodova, klikeri, vreme: vreme as f32, otvoreno: false, resio: None, seme, spremno }
            })
            .collect()
    }
    pub fn sam(&self) -> bool {
        self.igraci.len() == 1
    }
    pub fn zad(&self) -> &Zadato {
        &self.polja[self.polje]
    }
    /// Koliko klikera jos nije istopljeno.
    pub fn klikera(&self) -> usize {
        let deo = if self.ukupno > 0.0 { self.ostalo / self.ukupno } else { 1.0 };
        ((self.ulog as f32 * deo).ceil() as usize).min(self.ulog).saturating_sub(self.uzeo.0)
    }
    /// Klikeri u igri i koliki je deo poslednjeg jos ceo (0..1), za sliku topljenja.
    pub fn topljenje(&self) -> f32 {
        let x = self.ulog as f32 * self.ostalo / self.ukupno.max(0.01);
        if x <= 0.0 { 0.0 } else { x - (x.ceil() - 1.0) }
    }
    pub fn u_igri(&self) -> usize {
        self.ulog
    }
    /// Bodovi koje igrac dobija ako sada resi zadatak do kraja.
    pub fn bodova(&self) -> i32 {
        self.ulog_bodova
    }
    pub fn boja_klikera(&self) -> Vec<u8> {
        if self.sam() { self.zad().klikeri.clone() } else { vec![self.igraci[self.igra].boja; self.zad().klikeri.len()] }
    }
    /// Boja klikera koji se sada postavlja i koliko ih jos ima, zajedno sa njim.
    pub fn u_ruci(&self) -> Option<(u8, usize)> {
        let (ko, boja) = *self.red.first()?;
        Some((boja, self.red.iter().take_while(|x| x.0 == ko).count()))
    }
    pub fn boja_u_ruci(&self, i: usize) -> Option<u8> {
        self.red.get(i).map(|x| x.1)
    }
    /// Koliko bi vremena imao igrac kome se nudi zadatak.
    pub fn vreme_kradje(&self) -> f32 {
        self.zad().vreme / (1 << self.pokusaj) as f32
    }
    pub fn otvorenih(&self) -> usize {
        self.polja.iter().filter(|p| p.otvoreno).count()
    }
    /// Igraci od najboljeg ka najslabijem; jednak broj bodova je isto mesto.
    pub fn poredak(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<usize> = (0..self.igraci.len()).collect();
        v.sort_by_key(|i| -self.igraci[*i].bodovi);
        v.iter().map(|i| (self.igraci.iter().filter(|g| g.bodovi > self.igraci[*i].bodovi).count() + 1, *i)).collect()
    }

    // ------------------------------------------------------------ poruke

    /// Obradjuje poruku igraca `ko`. Vraca false ako sada ne sme da je posalje.
    pub fn primi(&mut self, ko: usize, p: &Poruka) -> bool {
        if let Poruka::Vreme(ms) = p {
            self.proslo(*ms as f32 / 1000.0);
            return true;
        }
        if ko != self.igra {
            return false;
        }
        match (self.faza, p) {
            (Faza::Redosled, Poruka::Dalje) => self.faza = Faza::Izbor,
            (Faza::Izbor, Poruka::Polje(i)) if self.polja.get(*i).is_some_and(|p| !p.otvoreno) => self.otvori(*i),
            (Faza::Najava, Poruka::Dalje) => self.kreni(),
            (Faza::Zadatak, Poruka::Klik(x, y)) => {
                let i = self.zadatak.as_mut().map_or(Ishod::Nista, |z| z.klik(*x, *y));
                self.ishod(i);
            }
            (Faza::Zadatak, Poruka::Taster(t)) => {
                let i = self.zadatak.as_mut().map_or(Ishod::Nista, |z| z.taster(*t));
                self.ishod(i);
            }
            (Faza::Zadatak, Poruka::Odustani) => {
                self.zadatak.iter_mut().for_each(|z| z.istek());
                self.promasaj(false);
            }
            (Faza::Nudi, Poruka::Pokusaj) => self.kreni(),
            (Faza::Nudi, Poruka::Preskoci) => self.sledeci_pokusaj(),
            (Faza::Ishod, Poruka::Dalje) => self.postavljanje(),
            (Faza::Postavlja, Poruka::Stavi(x, y)) => return self.stavi(*x, *y),
            (Faza::Providan, Poruka::Dalje) => {
                // bez cekanja: odmah na cilj
                while self.faza == Faza::Providan {
                    self.korak_providnog();
                }
            }
            _ => return false,
        }
        true
    }
    fn proslo(&mut self, dt: f32) {
        match self.faza {
            Faza::Nudi => {
                self.ostalo -= dt;
                if self.ostalo <= 0.0 {
                    self.sledeci_pokusaj();
                }
            }
            Faza::Zadatak => {
                let i = self.zadatak.as_mut().map_or(Ishod::Nista, |z| z.napred(dt));
                self.ishod(i);
                if self.faza != Faza::Zadatak {
                    return;
                }
                if self.cita > 0.0 {
                    self.cita -= dt;
                    return;
                }
                let pre = self.ostalo;
                self.ostalo -= dt;
                if self.ostalo <= 0.0 {
                    self.ostalo = 0.0;
                    self.zadatak.iter_mut().for_each(|z| z.istek());
                    return self.promasaj(true);
                }
                for s in [60u8, 30, 10, 5] {
                    // najava na samom pocetku zadatka ne bi imala smisla
                    if pre > s as f32 && self.ostalo <= s as f32 && self.ukupno >= s as f32 * 1.4 {
                        self.javlja.push(Javlja::Ostalo(s));
                    }
                }
                if self.ostalo < 9.5 && pre.ceil() != self.ostalo.ceil() {
                    self.javlja.push(Javlja::Zvuk(7));
                }
            }
            Faza::Providan => {
                self.do_koraka -= dt;
                if self.do_koraka <= 0.0 {
                    self.korak_providnog();
                }
            }
            // posle resenja neke table jos dovrsavaju svoj pokret
            Faza::Ishod => {
                self.zadatak.iter_mut().for_each(|z| _ = z.napred(dt));
            }
            _ => {}
        }
    }
    fn otvori(&mut self, i: usize) {
        self.polje = i;
        let p = &mut self.polja[i];
        p.otvoreno = true;
        let z = p.spremno.take();
        self.zadatak = Some(match (z, &p.vrsta) {
            (Some(z), _) => z,
            (None, Vrsta::Mini(m)) => napravi(*m, p.seme, true),
            _ => unreachable!("samo mini igre se prave tek kad se otvore"),
        });
        (self.ulog, self.ulog_bodova) = (p.klikeri.len(), p.bodova);
        (self.ukupno, self.ostalo) = (p.vreme, p.vreme);
        (self.pokusaj, self.od, self.uzeo) = (0, 0, (0, 0));
        self.red.clear();
        self.faza = Faza::Najava;
    }
    /// Sat krece: prvi put celo vreme, a svaki sledeci igrac ima upola manje od prethodnog.
    fn kreni(&mut self) {
        self.ukupno = self.vreme_kradje();
        self.ostalo = self.ukupno;
        self.uzeo = (0, 0);
        self.cita = 0.0;
        self.faza = Faza::Zadatak;
        if self.pokusaj == 0 {
            if let Some((ime, traje)) = self.zadatak.as_ref().and_then(|z| z.govor()) {
                self.cita = traje;
                self.javlja.push(Javlja::Govor(ime));
            }
        } else if let Some(z) = &mut self.zadatak {
            z.nastavi();
            self.od = z.delovi().map_or(0, |d| d.0.len());
        }
    }
    fn ishod(&mut self, i: Ishod) {
        if i == Ishod::Nista {
            return;
        }
        let zvuk = self.zadatak.as_ref().map_or(0, |z| z.zvuk());
        if zvuk > 0 {
            self.javlja.push(Javlja::Zvuk(zvuk));
        }
        self.pokupi();
        match i {
            Ishod::Reseno => self.pogodak(),
            Ishod::Propalo => self.promasaj(false),
            _ => {}
        }
    }
    /// "Da ili ne" se placa deo po deo: posle svake tacne tvrdnje igrac uzima ono sto mu do tada pripada.
    fn pokupi(&mut self) {
        let Some((odg, svih)) = self.zadatak.as_ref().and_then(|z| z.delovi()) else { return };
        let tacnih = odg[self.od..].iter().filter(|x| **x).count();
        let od = (svih - self.od).max(1);
        let pripada = (self.ulog * tacnih / od).saturating_sub(self.uzeo.0);
        // istopljen kliker se ne vraca, ma koliko tvrdnji pogodio posle toga
        let uzima = pripada.min(self.klikera());
        self.uzeo = (self.uzeo.0 + uzima, self.ulog_bodova * tacnih as i32 / od as i32);
    }
    fn deljiv(&self) -> bool {
        self.zadatak.as_ref().is_some_and(|z| z.delovi().is_some())
    }
    fn dodeli(&mut self, klikera: usize, bodova: i32) {
        let boje = self.boja_klikera();
        // kod nastavka se uzimaju sledece boje, a ne opet prve
        let vec = self.red.len();
        self.red.extend((0..klikera).map(|k| (self.igra, boje[(vec + k) % boje.len()])));
        self.igraci[self.igra].bodovi += bodova;
    }
    fn pogodak(&mut self) {
        self.javlja.push(Javlja::StaniGovor);
        self.javlja.push(Javlja::Tacno);
        let (k, b) = if self.deljiv() { self.uzeo } else { (self.klikera(), self.ulog_bodova) };
        self.dodeli(k, b);
        self.igraci[self.igra].tacnih += 1;
        self.igraci[self.igra].ukradenih += (self.igra != self.na_redu) as u32;
        self.polja[self.polje].resio = Some(self.igra);
        self.faza = Faza::Ishod;
    }
    fn promasaj(&mut self, isteklo: bool) {
        self.javlja.push(Javlja::StaniGovor);
        self.javlja.push(if isteklo { Javlja::Isteklo } else { Javlja::Netacno });
        // ko je od "da ili ne" bar nesto pogodio, nije ostao praznih ruku i ne placa
        if self.rizik() > 0 && self.uzeo == (0, 0) {
            let k = self.rizik();
            self.igraci[self.igra].bodovi -= k;
            self.igraci[self.igra].kazna += k;
            self.javlja.push(Javlja::Kazna(k));
        }
        if self.deljiv() {
            let (k, b) = std::mem::take(&mut self.uzeo);
            self.dodeli(k, b);
            (self.ulog, self.ulog_bodova) = (self.ulog - k, self.ulog_bodova - b);
        }
        // vreme se polovi posle svakog pravog pokusaja; ko preskoci, ne skracuje ga sledecem
        self.pokusaj += 1;
        self.sledeci_pokusaj();
    }
    /// Ima li jos necega za sledeceg igraca.
    fn ostaje(&self) -> bool {
        self.ulog > 0 && self.zadatak.as_ref().and_then(|z| z.delovi()).is_none_or(|(odg, svih)| odg.len() < svih)
    }
    /// Koliko bodova gubi igrac koji sada pokusava ili odlucuje, ako pogresi.
    pub fn rizik(&self) -> i32 {
        if self.kazna && self.igra != self.na_redu { self.pokusaj as i32 } else { 0 }
    }
    fn sledeci_pokusaj(&mut self) {
        self.igra = (self.igra + 1) % self.igraci.len();
        if self.igra != self.na_redu && self.ostaje() {
            self.faza = Faza::Nudi;
            self.ostalo = NUDI;
            self.ukupno = NUDI;
            return;
        }
        self.igra = self.na_redu;
        self.zadatak.iter_mut().for_each(|z| z.otkrij());
        self.faza = Faza::Ishod;
    }
    /// Kraj zadatka: osvojeni klikeri idu na tablu, a ako ih nema, igra sama stavlja jedan providan.
    fn postavljanje(&mut self) {
        self.zadatak = None;
        self.poslednji_niz.clear();
        self.poslednji = None;
        if self.red.is_empty() {
            self.igra = self.na_redu;
            // u igri za jednog klikeri svih boja su njegovi
            let krivac = (!self.sam()).then(|| self.igraci[self.na_redu].boja);
            let Some((x, y)) = za_providan(self.mreza.n, &self.mreza.p, krivac, &mut self.r) else { return self.sledeci_potez() };
            // kao u kvizu: krece iz gornjeg levog polja, prvo udesno pa nadole
            self.put = (0..=x).map(|a| (a, 0)).chain((1..=y).map(|b| (x, b))).collect();
            self.put.reverse();
            (self.providan, self.do_koraka) = (None, 1.1);
            self.faza = Faza::Providan;
            return self.javlja.push(Javlja::Providan);
        }
        self.faza = Faza::Postavlja;
        self.igra = self.red[0].0;
    }
    /// Pomera providan kliker za jedno polje; na cilju ga spusta, pa jos malo stoji da se vidi.
    fn korak_providnog(&mut self) {
        if let Some(p) = self.put.pop() {
            self.providan = Some(p);
            self.javlja.push(Javlja::Korak);
            let ukupno = p.0 + p.1 + self.put.len() + 1;
            self.do_koraka = (4.0 / ukupno as f32).min(0.55);
        } else if let Some((x, y)) = self.providan.take() {
            self.mreza.stavi(x, y, PROVIDAN);
            self.poslednji = Some((x, y));
            self.javlja.push(Javlja::Spusten(0, 0));
            self.do_koraka = 1.4;
        } else {
            self.sledeci_potez();
        }
    }
    fn stavi(&mut self, x: usize, y: usize) -> bool {
        let n = self.mreza.n;
        if x >= n || y >= n || self.mreza.p[y * n + x] != 0 || self.red.is_empty() {
            return false;
        }
        let (ko, boja) = self.red.remove(0);
        let (b, niz) = self.mreza.stavi(x, y, boja);
        self.igraci[ko].bodovi += b;
        self.igraci[ko].od_nizova += b;
        self.poslednji = Some((x, y));
        self.poslednji_niz = if b > 0 { niz } else { vec![] };
        self.javlja.push(Javlja::Spusten(b, if b > 0 { self.mreza.najduzi_niz(x, y) } else { 0 }));
        match self.red.first() {
            Some((ko, _)) => self.igra = *ko,
            None => self.sledeci_potez(),
        }
        true
    }
    fn sledeci_potez(&mut self) {
        if self.polja.iter().all(|p| p.otvoreno) {
            self.faza = Faza::Kraj;
            self.igra = self.poredak()[0].1;
            return self.javlja.push(Javlja::Kraj);
        }
        self.na_redu = (self.na_redu + 1) % self.igraci.len();
        self.igra = self.na_redu;
        self.faza = Faza::Izbor;
    }
    /// Samo za probe: kao da je zadatak upravo resen.
    #[doc(hidden)]
    pub fn za_probu_resi(&mut self) {
        self.pogodak();
    }
    /// Ime, cilj i pravila otvorenog zadatka.
    pub fn opis(&self) -> (String, &'static str, &'static str) {
        match &self.zad().vrsta {
            Vrsta::Mini(i) => (OPISI[*i].ime.into(), OPISI[*i].cilj, za_jedan(OPISI[*i].pravila)),
            Vrsta::DaNe(1) => ("Da ili ne: jedna tvrdnja".into(), "Da li je tvrdnja tačna?", "Odgovori sa DA ili NE. Na tastaturi: D ili Y je da, a N ili X je ne."),
            Vrsta::DaNe(n) => (format!("Da ili ne: {n} u nizu"), "Koje su tvrdnje tačne?", "Odgovaraj redom sa DA ili NE. Svaka pogođena tvrdnja nosi svoj deo. Posle greške sledeći igrač nastavlja dalje i skuplja ostatak. Na tastaturi: D ili Y je da, a N ili X je ne."),
            Vrsta::Slozi => ("Slagalica".into(), "Složi sliku!", "Klikni pločicu pored praznog polja i ona će preći na njega. Rade i strelice."),
            Vrsta::Pitanje(5) => ("Mozgalica".into(), "Izračunaj i upiši odgovor!", "Ima dovoljno vremena, pa pažljivo pročitaj zadatak. Odgovor je broj."),
            Vrsta::Pitanje(_) => ("Pitanje".into(), "Pogledaj sliku i odgovori!", "Ako su odgovori ponuđeni, samo klikni pravi. Ako nisu, otkucaj odgovor i potvrdi ga. Kvačice nisu obavezne."),
        }
    }
}

/// U partiji se iz igre sa vise zadataka resava samo jedan, pa recenica o broju zadataka i brzini ne vazi.
fn za_jedan(pravila: &'static str) -> &'static str {
    match pravila.trim_end_matches('.').rfind(". ") {
        Some(i) if ["nosi više bodova", "Ima deset "].iter().any(|r| pravila[i..].contains(r)) => &pravila[..=i],
        _ => pravila,
    }
}

#[cfg(test)]
mod testovi {
    use super::*;

    fn podaci() -> (Katalog, Vec<Pitanje>) {
        let iz = crate::disk::Izvori::za_probu();
        (Katalog::ucitaj(&iz), iz.pitanja())
    }
    fn ekipa(n: usize) -> Vec<(String, u8)> {
        (0..n).map(|i| (format!("Igrač {}", i + 1), i as u8 + 1)).collect()
    }
    fn vreme(p: &mut Partija, s: f32) {
        for _ in 0..(s * 10.0) as usize {
            p.primi(0, &Poruka::Vreme(100));
        }
    }
    /// Partija u kojoj je prvo polje bas zadata mini igra.
    fn sa_mini(n: usize, mini: usize) -> Partija {
        let (k, q) = podaci();
        let mut p = Partija::nova(&ekipa(n), 3, 5, &k, &q, &BTreeSet::new());
        let (kl, b, v) = TEZINA[mini];
        p.polja[0] = Zadato { vrsta: Vrsta::Mini(mini), bodova: b, klikeri: (0..kl).map(|i| i % 5 + 1).collect(), vreme: v as f32, otvoreno: false, resio: None, seme: 1, spremno: None };
        assert!(p.primi(0, &Poruka::Dalje) && p.primi(0, &Poruka::Polje(0)) && p.primi(0, &Poruka::Dalje));
        p
    }
    fn sa_da_ne(n: usize, t: &[bool]) -> Partija {
        let (k, q) = podaci();
        let mut p = Partija::nova(&ekipa(n), 3, 5, &k, &q, &BTreeSet::new());
        p.polja[0] = Zadato {
            vrsta: Vrsta::DaNe(t.len()), bodova: 10, klikeri: vec![1, 2, 3, 4, 5], vreme: 100.0, otvoreno: false, resio: None, seme: 1,
            spremno: Some(Box::new(DaNe::nova(t.iter().map(|t| (1, 1, *t)).collect()))),
        };
        p.primi(0, &Poruka::Dalje);
        p.primi(0, &Poruka::Polje(0));
        p.primi(0, &Poruka::Dalje);
        p
    }
    const DA: Poruka = Poruka::Taster(Taster::Levo);
    const NE: Poruka = Poruka::Taster(Taster::Desno);

    #[test]
    fn klikeri_se_tope_a_bodovi_ostaju() {
        let mut p = sa_mini(2, 2); // kula 7: 5 klikera, 360 sekundi
        assert_eq!((p.klikera(), p.bodova()), (5, 10));
        vreme(&mut p, 73.0);
        assert_eq!((p.klikera(), p.bodova()), (4, 10));
        vreme(&mut p, 280.0);
        assert_eq!((p.klikera(), p.bodova(), p.faza), (1, 10, Faza::Zadatak));
        vreme(&mut p, 10.0);
        assert_eq!((p.faza, p.igra), (Faza::Nudi, 1));
    }
    #[test]
    fn kradja_ide_u_krug_sa_upola_vremena() {
        let mut p = sa_mini(3, 0); // 150 sekundi, 3 klikera
        p.primi(0, &Poruka::Odustani);
        assert!(!p.primi(0, &Poruka::Pokusaj), "nije njegov red");
        assert!(p.primi(1, &Poruka::Pokusaj));
        assert_eq!((p.ukupno, p.klikera()), (75.0, 3));
        vreme(&mut p, 80.0);
        assert_eq!((p.faza, p.igra), (Faza::Nudi, 2));
        assert!(p.primi(2, &Poruka::Pokusaj));
        assert_eq!((p.ukupno, p.klikera()), (37.5, 3));
        p.primi(2, &Poruka::Odustani);
        assert_eq!((p.faza, p.igra), (Faza::Ishod, 0));
        p.primi(0, &Poruka::Dalje);
        // niko nije resio: providan kliker krece preko table, pa na red dolazi drugi igrac
        assert_eq!(p.faza, Faza::Providan);
        vreme(&mut p, 8.0);
        assert_eq!(p.mreza.p.iter().filter(|b| **b == PROVIDAN).count(), 1);
        assert_eq!((p.faza, p.igra), (Faza::Izbor, 1));
    }
    #[test]
    fn neuspela_kradja_kosta_sve_vise() {
        for kazna in [false, true] {
            let mut p = sa_mini(4, 0);
            p.kazna = kazna;
            assert_eq!(p.rizik(), 0);
            p.primi(0, &Poruka::Odustani);
            assert_eq!(p.rizik(), kazna as i32);
            p.primi(1, &Poruka::Pokusaj);
            p.primi(1, &Poruka::Odustani);
            // ko preskoci ne gubi nista i ne poskupljuje pokusaj sledecem
            p.primi(2, &Poruka::Preskoci);
            assert_eq!(p.rizik(), 2 * kazna as i32);
            p.primi(3, &Poruka::Pokusaj);
            vreme(&mut p, 80.0);
            assert_eq!(p.faza, Faza::Ishod);
            let b: Vec<i32> = p.igraci.iter().map(|i| i.bodovi).collect();
            assert_eq!(b, if kazna { [0, -1, 0, -2] } else { [0; 4] });
            assert_eq!(p.javlja.iter().filter(|j| matches!(j, Javlja::Kazna(_))).count(), 2 * kazna as usize);
        }
    }
    #[test]
    fn poslednje_sekunde_se_javljaju() {
        let mut p = sa_mini(2, 0); // 150 sekundi
        p.javlja.clear();
        vreme(&mut p, 149.5);
        let o: Vec<u8> = p.javlja.iter().filter_map(|j| if let Javlja::Ostalo(s) = j { Some(*s) } else { None }).collect();
        assert_eq!(o, [60, 30, 10, 5]);
        assert_eq!(p.javlja.iter().filter(|j| **j == Javlja::Zvuk(7)).count(), 9);
    }
    #[test]
    fn ko_ne_odluci_na_vreme_preskace() {
        let mut p = sa_mini(2, 0);
        p.primi(0, &Poruka::Odustani);
        vreme(&mut p, NUDI + 0.5);
        assert_eq!((p.faza, p.igra), (Faza::Ishod, 0));
    }
    #[test]
    fn preskakanje_ne_skracuje_vreme() {
        let mut p = sa_mini(3, 0);
        p.primi(0, &Poruka::Odustani);
        p.primi(1, &Poruka::Preskoci);
        p.primi(2, &Poruka::Pokusaj);
        assert_eq!((p.ukupno, p.faza), (75.0, Faza::Zadatak));
    }
    #[test]
    fn da_ne_se_deli_i_nastavlja() {
        let mut p = sa_da_ne(2, &[true; 10]);
        for _ in 0..4 {
            p.primi(0, &DA);
        }
        p.primi(0, &NE);
        // 4 od 10: dva klikera i cetiri boda; ostaje pet tvrdnji
        assert_eq!((p.igraci[0].bodovi, p.red.len(), p.faza), (4, 2, Faza::Nudi));
        p.primi(1, &Poruka::Pokusaj);
        assert_eq!((p.klikera(), p.bodova(), p.ukupno), (3, 6, 50.0));
        for _ in 0..5 {
            assert!(p.primi(1, &DA));
        }
        assert_eq!((p.igraci[1].bodovi, p.red.len(), p.faza), (6, 5, Faza::Ishod));
        p.primi(1, &Poruka::Dalje);
        // svako postavlja svoje, pa red ide dalje kao da kradje nije bilo
        for (i, ko) in [0, 0, 1, 1, 1].into_iter().enumerate() {
            assert_eq!((p.igra, p.u_ruci().unwrap().0), (ko, p.igraci[ko].boja));
            assert!(p.primi(ko, &Poruka::Stavi(i % 5, i / 5 * 2)));
        }
        assert_eq!((p.faza, p.igra), (Faza::Izbor, 1));
    }
    #[test]
    fn da_ne_od_jedne_tvrdnje_nema_kradje() {
        let mut p = sa_da_ne(3, &[true]);
        p.primi(0, &NE);
        assert_eq!(p.faza, Faza::Ishod);
    }
    #[test]
    fn nizovi_i_blokade() {
        let mut m = Mreza::nova(9);
        let b: Vec<i32> = (0..6).map(|x| m.stavi(x, 0, 1).0).collect();
        assert_eq!(b, [0, 0, 3, 2, 2, 2]);
        // spajanje dva para preko rupe odmah daje niz od pet
        for x in [0, 1, 3, 4] {
            assert_eq!(m.stavi(x, 2, 2).0, 0);
        }
        assert_eq!(m.stavi(2, 2, 2).0, 7);
        m.stavi(0, 4, 3);
        m.stavi(1, 4, 3);
        m.stavi(2, 4, PROVIDAN);
        assert_eq!(m.stavi(3, 4, 3).0, 0);
    }
    /// Cele partije nasumicnim potezima; iste poruke moraju da daju istu partiju.
    #[test]
    fn cele_partije_se_ponavljaju() {
        let (k, q) = podaci();
        for (n, d, seme) in [(1, 10, 1), (2, 3, 2), (3, 2, 3), (4, 5, 4), (5, 10, 5), (5, 1, 6), (1, 1, 7), (2, 10, 8)] {
            let nova = || Partija::nova(&ekipa(n), d, seme, &k, &q, &BTreeSet::new());
            let (mut p, mut r, mut zapis) = (nova(), Slucaj::new(seme + 100), vec![]);
            assert_eq!(p.polja.len(), n * d);
            while p.faza != Faza::Kraj {
                assert!(zapis.len() < 400_000, "partija se zaglavila u {:?}", p.faza);
                let m = match p.faza {
                    Faza::Redosled | Faza::Najava | Faza::Ishod => Poruka::Dalje,
                    Faza::Izbor => Poruka::Polje(r.br(p.polja.len())),
                    Faza::Nudi => if r.br(2) == 0 { Poruka::Pokusaj } else { Poruka::Preskoci },
                    Faza::Postavlja => Poruka::Stavi(r.br(p.mreza.n), r.br(p.mreza.n)),
                    Faza::Zadatak => match r.br(20) {
                        0 => Poruka::Odustani,
                        1..9 => Poruka::Klik(r.br(525) as f32, r.br(440) as f32),
                        9..12 => Poruka::Taster([Taster::Levo, Taster::Desno, Taster::Potvrda, Taster::Slovo('a')][r.br(4)]),
                        _ => Poruka::Vreme(900),
                    },
                    Faza::Providan => if r.br(3) == 0 { Poruka::Dalje } else { Poruka::Vreme(300) },
                    Faza::Kraj => unreachable!(),
                };
                let ko = p.igra;
                if p.primi(ko, &m) {
                    zapis.push((ko, m));
                }
                assert!(p.red.len() <= p.mreza.slobodnih(), "tabla je premala");
            }
            let na_tabli = p.mreza.p.iter().filter(|b| **b != 0).count();
            assert!(na_tabli >= p.polja.len(), "svaki zadatak ostavlja bar jedan kliker");
            let mut q2 = nova();
            assert!(zapis.iter().all(|(ko, m)| q2.primi(*ko, m)));
            assert_eq!((&q2.igraci, &q2.mreza), (&p.igraci, &p.mreza));
            eprintln!("{n} x {d}: tabla {0}x{0}, bodovi {1:?}", p.mreza.n, p.igraci.iter().map(|i| i.bodovi).collect::<Vec<_>>());
        }
    }
    /// U partiji sme da bude samo ono sto je ukljuceno, a kad je iskljuceno sve, igra se sa svim.
    #[test]
    fn igraci_biraju_sta_dolazi() {
        let (k, q) = podaci();
        let sve: Vec<String> = IZ_KVIZA.iter().map(|x| x.0.to_string()).chain(OPISI.iter().map(|o| o.kljuc.to_string())).collect();
        let vrste = |bez: &BTreeSet<String>| Partija::nova(&ekipa(5), 10, 7, &k, &q, bez).polja.iter().map(|z| z.vrsta.clone()).collect::<Vec<_>>();
        let i = k.mini[3];
        let samo = |kljuc: &str| sve.iter().filter(|x| *x != kljuc).cloned().collect::<BTreeSet<_>>();
        assert!(vrste(&samo(OPISI[i].kljuc)).iter().all(|v| *v == Vrsta::Mini(i)));
        assert!(vrste(&samo("dane")).iter().all(|v| matches!(v, Vrsta::DaNe(10))));
        assert!(vrste(&samo("mozgalice")).iter().all(|v| *v == Vrsta::Pitanje(5)));
        let bez_kviza = IZ_KVIZA.iter().map(|x| x.0.to_string()).collect();
        let v = vrste(&bez_kviza);
        assert!(v.iter().all(|v| matches!(v, Vrsta::Mini(_))));
        // dok ima neigranih, nijedna se ne ponavlja
        let razlicitih = v.iter().map(|v| format!("{v:?}")).collect::<BTreeSet<_>>().len();
        assert_eq!(razlicitih, k.mini.len().min(50));
        assert_eq!(vrste(&sve.iter().cloned().collect()).len(), 50);
    }
    #[test]
    fn pravila_ne_pominju_vise_zadataka() {
        for o in &OPISI {
            let p = za_jedan(o.pravila);
            assert!(!p.is_empty() && p.ends_with(['.', '!', '?']), "{}: {p}", o.ime);
            for r in ["više bodova", "Ima deset", "Ima osam", "Ima dvadeset"] {
                assert!(!p.contains(r), "{}: {p}", o.ime);
            }
        }
    }
}
