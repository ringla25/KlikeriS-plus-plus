//! Ekran igre za jednog do pet igraca: meni, polja sa brojevima, zadatak, kradja, tabla sa klikerima i kraj.
//! Sva pravila su u partija.rs; odavde partiji idu samo poruke. Koordinate su u sredisnjem panelu.
use crate::igra::{Crtez, Dogadjaj, Katalog, Taster, TABLA_X, TABLA_Y};
use crate::igraonica::{crtaj_listu, crtaj_upis, ime_ikone, kucaj, Mera, DESNO, LEVO, OPISI};
use crate::liste::{sredi_ime, Liste, Upis};
use crate::partija::*;
use crate::ploca::*;
use crate::pravila::{Pitanje, PROVIDAN};
use crate::zadatak::{SIRINA, VISINA};
use std::collections::{BTreeSet, HashMap, VecDeque};

/// Slova u imenima slika klikera, po broju boje.
const SLOVO: [&str; 7] = ["T", "R", "G", "B", "Y", "M", "T"];
const VELIKA: Mesto = Mesto { x: 17.0, y: 42.0, k: 0.915, suf: "" };
/// zadaci iz kviza stoje na svojoj originalnoj tabli, preko celog panela i trake ispod njega
const PUNA: Mesto = Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" };
const U_TRACI: Polje = (374.0, 407.0, 88.0, 30.0);
const MALA: Mesto = Mesto { x: 15.0, y: 42.0, k: 0.76, suf: "" };
const CILJ_K: Mesto = Mesto { x: 430.0, y: 318.0, k: 0.115, suf: "@4" };
const CILJ: Mesto = Mesto { x: 17.0, y: 277.0, k: 0.235, suf: "@4" };
/// polje u kome stoje brojevi zadataka, i kvadrat table sa klikerima
const BROJEVI: Polje = (18.0, 46.0, 466.0, 290.0);
/// Za pet polja to je bas originalna tabla iz kviza, a za vise polja se od njenih linija sklapa veca.
const TABLA: Polje = (84.0, 54.0, 348.0, 286.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Akcija {
    Boja(usize),
    Ime(usize),
    Ukloni(usize),
    Dodaj,
    Duzina(usize),
    Kazna,
    Lista,
    /// podmeni u kome se bira sta sme da dodje
    Igre,
    Sme(usize),
    Sve(bool),
    Strana(usize),
    Gotovo,
    Pocni,
    Dalje,
    Pokusaj,
    Preskoci,
    Odustani,
    Tabla,
    Nova,
    Napusti,
    Ostani,
    Upisi,
    NeUpisuj,
}
struct Dugme {
    p: Polje,
    t: String,
    boja: &'static str,
    a: Akcija,
}
fn d(p: Polje, t: impl Into<String>, boja: &'static str, a: Akcija) -> Dugme {
    Dugme { p, t: t.into(), boja, a }
}
/// Sta se pita pre nego sto se partija prekine.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prekid {
    Izlaz,
    Nova,
}

pub struct Drustvo {
    pub igraci: Vec<(String, u8)>,
    pub duzina: usize,
    pub daljinski: bool,
    /// svi zadaci koriste veliku tablu
    pub krupno: bool,
    fokus: Option<usize>,
    /// izabrano dugme u meniju ili prozorcicu, za TV daljinski
    meni_fokus: Option<usize>,
    izbor_polje: Option<usize>,
    dugme_fokus: usize,
    pub p: Option<Partija>,
    pub prekid: Option<Prekid>,
    pub javlja: Vec<Dogadjaj>,
    pub zatvori: bool,
    pub dan: u32,
    /// polozaj misa u panelu
    nad: (f32, f32),
    t: f32,
    ms: f32,
    /// tabla se posle postavljanja jos malo vidi
    gleda: f32,
    tabla: bool,
    kursor: (usize, usize),
    upis: Option<String>,
    lista: Option<Option<usize>>,
    uzvika: usize,
    pub kazna: bool,
    /// da li je kursor sa klikerom vec usao u tablu; do tada ceka levo od nje, kao u kvizu
    na_tabli: bool,
    /// bodovi na semaforima se broje jedan po jedan
    prikaz: Vec<i32>,
    do_boda: f32,
    /// voditelj: sta jos treba da kaze i koliko jos traje ono sto sada govori
    red_najava: VecDeque<String>,
    govori: f32,
    traje: HashMap<String, f32>,
    /// objasnjenje postavljanja se kaze samo prvi put u partiji
    objasnio: bool,
    nizom: i32,
    /// kljucevi igara koje ne zele, i strana podmenija ako je otvoren
    pub bez: BTreeSet<String>,
    bira: Option<usize>,
    /// mini igre koje postoje na ovom uredjaju
    pub mini: Vec<usize>,
    /// ima snimaka voditelja, pa se crta i televizor
    pub ima_lice: bool,
}
impl Default for Drustvo {
    fn default() -> Self {
        Drustvo {
            igraci: vec![(String::new(), 1), (String::new(), 2)], duzina: 5, daljinski: false, krupno: false, fokus: None, meni_fokus: None, izbor_polje: None, dugme_fokus: 0, p: None, prekid: None, javlja: vec![], zatvori: false, dan: 0, nad: (-1.0, -1.0), t: 0.0, ms: 0.0,
            gleda: 0.0, tabla: false, kursor: (2, 2), upis: None, lista: None, uzvika: 0,
            kazna: false, na_tabli: false, prikaz: vec![], do_boda: 0.0, red_najava: VecDeque::new(), govori: 0.0, traje: HashMap::new(), objasnio: false, nizom: 0, bez: BTreeSet::new(), bira: None, mini: vec![], ima_lice: false,
        }
    }
}
fn mnozina(n: i32, jedan: &str, dva: &str, pet: &str) -> String {
    let r = match (n % 10, n % 100) {
        (1, x) if x != 11 => jedan,
        (2..=4, x) if !(12..=14).contains(&x) => dva,
        _ => pet,
    };
    format!("{n} {r}")
}
pub fn bodova(n: i32) -> String {
    mnozina(n, "bod", "boda", "bodova")
}
pub fn klikera(n: usize) -> String {
    mnozina(n as i32, "kliker", "klikera", "klikera")
}
fn sat(s: f32) -> String {
    let s = s.ceil().max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}
fn p_otvorenih(p: &Option<Partija>) -> usize {
    p.as_ref().map_or(0, |p| p.otvorenih())
}
/// Strana polja table i velicina klikera na njemu.
fn celija(n: usize) -> (f32, f32, f32) {
    let (w, h) = (TABLA.2 / n as f32, TABLA.3 / n as f32);
    (w, h, if n == 5 { 32.0 } else { (h * 0.74).min(32.0) })
}
/// Gde lezi kliker na polju (x, y).
fn mesto_klikera(n: usize, x: usize, y: usize) -> (f32, f32) {
    if n == 5 {
        return (TABLA_X[x], TABLA_Y[y]);
    }
    let (w, h, v) = celija(n);
    (TABLA.0 + w * x as f32 + (w - v) / 2.0 + 0.5, TABLA.1 + h * y as f32 + (h - v) / 2.0 + 0.5)
}
impl Drustvo {
    fn kljuc(&self) -> String {
        format!("solo{}", self.duzina)
    }
    fn ucitaj(&mut self, l: &Liste) {
        self.bez = l.bez.clone();
        self.bira = None;
        if !l.drustvo.is_empty() {
            self.igraci = l.drustvo.clone();
            self.duzina = l.duzina.clamp(1, DUZINA);
            self.kazna = l.kazna;
        }
    }
    pub fn otvori(&mut self, l: &Liste) {
        if self.p.is_none() {
            self.ucitaj(l);
            if self.daljinski {
                self.meni_fokus = self.dugmad_menija().iter().position(|q| q.a == Akcija::Pocni);
            }
        }
        (self.zatvori, self.prekid) = (false, None);
    }
    /// Dugme za izlaz ili novu partiju: usred igre se prvo pita.
    pub fn prekini(&mut self, sta: Prekid) {
        let traje = self.p.as_ref().is_some_and(|p| p.faza != Faza::Kraj && p.faza != Faza::Redosled);
        if traje && self.prekid != Some(sta) {
            self.prekid = Some(sta);
            let u_zadatku = self.daljinski && self.p.as_ref().is_some_and(|p| p.faza == Faza::Zadatak);
            // fokus uvek pocinje na bezbednom "Nastavi igru"
            self.dugme_fokus = if u_zadatku { 0 } else { 1 };
        } else {
            self.napusti(sta);
        }
    }
    fn napusti(&mut self, sta: Prekid) {
        self.cuti();
        (self.p, self.prekid, self.upis, self.lista, self.gleda, self.tabla) = (None, None, None, None, 0.0, false);
        if self.daljinski {
            self.meni_fokus = self.dugmad_menija().iter().position(|q| q.a == Akcija::Pocni);
        }
        self.zatvori = sta == Prekid::Izlaz;
    }
    fn pocni(&mut self, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        self.igraci.iter_mut().for_each(|i| i.0 = sredi_ime(&i.0));
        (l.drustvo, l.duzina, l.kazna, l.bez) = (self.igraci.clone(), self.duzina, self.kazna, self.bez.clone());
        self.javlja.push(Dogadjaj::Liste);
        let ekipa: Vec<(String, u8)> = self.igraci.iter().enumerate().map(|(i, x)| (if x.0.is_empty() { format!("Igrač {}", i + 1) } else { x.0.clone() }, x.1)).collect();
        let mut p = Partija::nova(&ekipa, self.duzina, seme, kat, pitanja, &self.bez);
        p.kazna = self.kazna && !p.sam();
        self.traje = kat.anim.iter().flat_map(|(b, v)| v.iter().enumerate().map(move |(i, t)| (format!("K{b:03}_{}", i + 1), *t as f32))).collect();
        (self.prikaz, self.do_boda, self.objasnio, self.nizom) = (vec![0; p.igraci.len()], 0.0, false, 0);
        self.kursor = (p.mreza.n / 2, p.mreza.n / 2);
        (self.p, self.fokus, self.gleda, self.tabla) = (Some(p), None, 0.0, false);
    }
    /// Voditelj odmah prekida sta je govorio i kaze ovo. Snimci su iz originalnog kviza, `K0..`.
    fn reci(&mut self, ime: String) {
        self.red_najava.clear();
        self.govori = self.traje.get(&ime).copied().unwrap_or(0.0);
        // za ono sto postoji i kao snimak, voditelj se vidi na televizoru
        self.javlja.push(if self.traje.contains_key(&ime) { Dogadjaj::Lice(ime) } else { Dogadjaj::Najava(ime) });
    }
    /// Kaze kad zavrsi ono sto sada govori.
    fn reci_posle(&mut self, ime: String) {
        if self.govori > 0.0 { self.red_najava.push_back(ime) } else { self.reci(ime) }
    }
    fn cuti(&mut self) {
        self.red_najava.clear();
        self.govori = 0.0;
        self.javlja.push(Dogadjaj::StaniLice);
    }
    /// Jedan od snimaka `K{broj}_1..n`, svaki put drugi.
    fn snimak(&mut self, broj: &str, n: usize) -> String {
        self.uzvika += 1;
        format!("K{broj}_{}", self.uzvika % n + 1)
    }
    /// Salje poruku u ime igraca koji je na potezu i prenosi sta je partija javila.
    fn posalji(&mut self, m: Poruka) -> bool {
        let Some(p) = &mut self.p else { return false };
        let (pre, ko, ruka) = (p.faza, p.igra, p.u_ruci());
        let da = p.primi(ko, &m);
        let mini = matches!(p.zad().vrsta, Vrsta::Mini(_));
        for j in std::mem::take(&mut p.javlja) {
            match j {
                Javlja::Zvuk(n) => self.javlja.push(Dogadjaj::Efekat(n)),
                Javlja::Govor(s) => {
                    (self.govori, _) = (0.0, self.red_najava.clear());
                    self.javlja.push(Dogadjaj::StaniLice);
                    self.javlja.push(Dogadjaj::Najava(s));
                }
                Javlja::StaniGovor => self.cuti(),
                Javlja::Tacno => {
                    self.nizom = self.nizom.max(0) + 1;
                    let s = if mini { self.snimak("F_DA", 7) } else if self.nizom > 1 { self.snimak("035", 5) } else { self.snimak("029", 3) };
                    self.reci(s);
                }
                Javlja::Netacno => {
                    self.nizom = self.nizom.min(0) - 1;
                    let s = if mini { self.snimak("F_NE", 4) } else if self.nizom < -1 { self.snimak("032", 5) } else { self.snimak("030", 2) };
                    self.reci(s);
                }
                Javlja::Isteklo => {
                    self.nizom = self.nizom.min(0) - 1;
                    let s = self.snimak("027", 3);
                    self.reci(s);
                }
                Javlja::Ostalo(s) => {
                    let t = match s {
                        60 => "K089_1".into(),
                        30 => "K060_1".into(),
                        10 => self.snimak("061", 3),
                        _ => self.snimak("025", 2),
                    };
                    self.reci(t);
                }
                Javlja::Kazna(_) => self.javlja.push(Dogadjaj::Efekat(8)),
                Javlja::Korak => self.javlja.push(Dogadjaj::Efekat(3)),
                Javlja::Providan => self.reci_posle("K044_1".into()),
                Javlja::Spusten(b, niz) => {
                    self.javlja.push(Dogadjaj::Efekat(4));
                    // voditelj kaze i koliko niz nosi, pa sme samo kad se to slaze sa osvojenim
                    match (niz, b) {
                        (_, 0) => {}
                        (3, 3) => self.reci("K046_1".into()),
                        (4, 2) => {
                            let s = self.snimak("047", 3);
                            self.reci(s);
                        }
                        (5, 2) => {
                            let s = self.snimak("048", 2);
                            self.reci(s);
                        }
                        _ => {
                            let s = self.snimak("033", 6);
                            self.reci(s);
                        }
                    }
                }
                Javlja::Kraj => self.javlja.push(Dogadjaj::Efekat(14)),
            }
        }
        let Some(p) = &self.p else { return da };
        let (faza, sada, ko_sada) = (p.faza, p.u_ruci(), p.igra);
        if faza != pre {
            self.tabla = false;
            self.dugme_fokus = 0;
            if faza == Faza::Izbor && self.daljinski {
                self.izbor_polje = p.polja.iter().position(|z| !z.otvoreno);
            }
            // ko je upravo stavio poslednji kliker, treba i da vidi sta je dobio
            if matches!(pre, Faza::Postavlja | Faza::Ishod) && faza == Faza::Izbor || faza == Faza::Kraj {
                self.gleda = 1.8;
            }
        }
        // sledeci kliker opet krece sa strane, a kad dodje drugi igrac, voditelj ponovo pita gde ga stavlja
        if faza == Faza::Postavlja && (pre != faza || ruka != sada) {
            self.na_tabli = false;
            if std::mem::replace(&mut self.objasnio, true) {
                self.reci_posle(if pre == faza && ko == ko_sada { "K045_2" } else { "K045_1" }.into());
            } else {
                self.reci_posle("K121_1".into());
            }
        }
        if faza != pre {
            let (otvorenih, svih, klikera, prvi) = (p_otvorenih(&self.p), self.p.as_ref().map_or(0, |p| p.polja.len()), self.p.as_ref().map_or(1, |p| p.zad().klikeri.len()), pre == Faza::Redosled);
            match faza {
                Faza::Izbor => self.reci_posle(if otvorenih + 1 == svih && svih > 1 { "K120_1" } else if prvi || pre != Faza::Postavlja { "K118_1" } else { "K119_1" }.into()),
                // "ovo pitanje nosi 2 klikera"
                Faza::Najava => {
                    let s = match klikera {
                        1 => self.snimak("019", 2),
                        k @ 2..=4 => format!("K0{}_1", 18 + k),
                        _ => self.snimak("023", 2),
                    };
                    self.reci(s);
                }
                Faza::Zadatak if self.govori > 0.0 => self.cuti(),
                _ => {}
            }
        }
        da
    }
    /// Pomera kursor sa klikerom; svaki prelazak na drugo polje se cuje, kao u kvizu.
    fn pomeri_kursor(&mut self, c: (usize, usize)) {
        if self.kursor != c || !self.na_tabli {
            (self.kursor, self.na_tabli) = (c, true);
            self.javlja.push(Dogadjaj::Efekat(3));
        }
    }
    /// Klik ili potvrda na polju table.
    fn spusti(&mut self, x: usize, y: usize) {
        if !self.posalji(Poruka::Stavi(x, y)) {
            self.reci("K116_1".into());
        }
    }
    pub fn napred(&mut self, dt: f32, l: &Liste) {
        self.t += dt;
        if self.govori > 0.0 && self.prekid.is_none() {
            self.govori -= dt;
            if let (true, Some(s)) = (self.govori <= 0.0, self.red_najava.pop_front()) {
                let ostalo = std::mem::take(&mut self.red_najava);
                self.reci(s);
                self.red_najava = ostalo;
            }
        }
        self.broji_bodove(dt);
        if self.gleda > 0.0 {
            self.gleda -= dt;
            if self.gleda <= 0.0 {
                self.posle_table(l);
            }
            return;
        }
        if self.prekid.is_some() || self.p.is_none() {
            return;
        }
        self.ms += dt * 1000.0;
        while self.ms >= 1.0 {
            let k = self.ms.min(250.0) as u16;
            self.ms -= k as f32;
            self.posalji(Poruka::Vreme(k));
        }
    }
    fn broji_bodove(&mut self, dt: f32) {
        let Some(p) = &self.p else { return };
        self.do_boda -= dt;
        if self.do_boda > 0.0 {
            return;
        }
        for (v, i) in self.prikaz.iter_mut().zip(&p.igraci).filter(|(v, i)| **v != i.bodovi) {
            *v += (i.bodovi - *v).signum();
            self.do_boda = 0.11;
            self.javlja.push(Dogadjaj::Efekat(2));
        }
    }
    /// Kad se tabla skloni na kraju igre za jednog, dolazi upis u listu najboljih.
    fn posle_table(&mut self, l: &Liste) {
        self.gleda = 0.0;
        let Some(p) = &self.p else { return };
        if p.faza == Faza::Kraj && p.sam() && l.mesto(&self.kljuc(), p.igraci[0].bodovi as u32, false).is_some() {
            self.upis = Some(self.igraci[0].0.clone());
        }
    }
    fn upisi(&mut self, l: &mut Liste) {
        let (Some(ime), Some(p)) = (self.upis.take(), &self.p) else { return };
        let u = Upis { ime: sredi_ime(&ime), rezultat: p.igraci[0].bodovi as u32, dan: self.dan };
        self.lista = Some(l.upisi(&self.kljuc(), u, false));
        self.javlja.push(Dogadjaj::Liste);
    }

    // ------------------------------------------------------------ dugmad

    fn dugmad(&self) -> Vec<Dugme> {
        if self.prekid.is_some() {
            let u_zadatku = self.daljinski && self.p.as_ref().is_some_and(|p| p.faza == Faza::Zadatak);
            if u_zadatku {
                return vec![
                    d((130.0, 200.0, 242.0, 28.0), "Nastavi igru", "ZEL", Akcija::Ostani),
                    d((130.0, 234.0, 242.0, 28.0), "Odustani od zadatka", "NAR", Akcija::Odustani),
                    d((130.0, 268.0, 242.0, 28.0), "Prekini partiju", "CRV", Akcija::Napusti),
                ];
            }
            return vec![d((130.0, 208.0, 110.0, 30.0), "Prekini", "CRV", Akcija::Napusti), d((262.0, 208.0, 110.0, 30.0), "Nastavi igru", "ZEL", Akcija::Ostani)];
        }
        if self.upis.is_some() {
            return vec![d(LEVO, "", "", Akcija::NeUpisuj), d(DESNO, "", "", Akcija::Upisi)];
        }
        if self.lista.is_some() {
            return vec![d(DESNO, "", "", Akcija::NeUpisuj)];
        }
        let Some(p) = &self.p else { return self.dugmad_menija() };
        if self.gleda > 0.0 {
            return vec![];
        }
        let dalje = |t: &str| d((196.0, 316.0, 110.0, 30.0), t, "ZEL", Akcija::Dalje);
        match p.faza {
            Faza::Redosled => vec![dalje("Počni")],
            Faza::Izbor => vec![d((388.0, 13.0, 94.0, 24.0), if self.tabla { "Brojevi" } else { "Klikeri" }, "PLA", Akcija::Tabla)],
            Faza::Najava => vec![dalje("Počni")],
            Faza::Zadatak if self.puna() => vec![d(U_TRACI, "Odustani", "NAR", Akcija::Odustani)],
            Faza::Ishod if self.puna() => vec![d(U_TRACI, "Dalje", "ZEL", Akcija::Dalje)],
            Faza::Zadatak if self.mala() => vec![d((419.0, 240.0, 76.0, 26.0), "Odustani", "NAR", Akcija::Odustani)],
            Faza::Zadatak => vec![d((17.0, 322.0, 92.0, 26.0), "Odustani", "NAR", Akcija::Odustani)],
            Faza::Nudi => vec![d((122.0, 214.0, 120.0, 32.0), "Pokušavam", "ZEL", Akcija::Pokusaj), d((260.0, 214.0, 120.0, 32.0), "Preskačem", "NAR", Akcija::Preskoci)],
            Faza::Ishod => vec![d((374.0, 322.0, 92.0, 28.0), "Dalje", "ZEL", Akcija::Dalje)],
            Faza::Postavlja | Faza::Providan => vec![],
            Faza::Kraj => vec![d((118.0, 314.0, 122.0, 30.0), "Nova partija", "ZEL", Akcija::Nova), d((262.0, 314.0, 122.0, 30.0), "Nazad u kviz", "PLA", Akcija::Napusti)],
        }
    }
    /// Sve sto moze da se iskljuci: kljuc, ime i ikona.
    fn ponuda(&self) -> Vec<(&'static str, &'static str, String)> {
        let kviz = IZ_KVIZA.iter().zip([1, 5, 3, 2]).map(|(x, n)| (x.0, x.1, format!("UI_SIRINIVO{n}")));
        kviz.chain(self.mini.iter().map(|i| (OPISI[*i].kljuc, OPISI[*i].ime, ime_ikone(*i)))).collect()
    }
    fn na_strani(&self) -> usize {
        if self.krupno { 12 } else { 15 }
    }
    /// Mesto ikone u podmeniju, po redu na strani.
    fn ikona(&self, i: usize) -> Polje {
        if self.krupno { (36.0 + 116.0 * (i % 4) as f32, 46.0 + 90.0 * (i / 4) as f32, 82.0, 66.0) } else { (36.0 + 91.0 * (i % 5) as f32, 48.0 + 88.0 * (i / 5) as f32, 68.0, 58.0) }
    }
    fn dugmad_izbora(&self, strana: usize) -> Vec<Dugme> {
        let (svih, na) = (self.ponuda().len(), self.na_strani());
        let mut o: Vec<Dugme> = (strana * na..svih.min((strana + 1) * na)).map(|i| d(self.ikona(i % na), "", "", Akcija::Sme(i))).collect();
        let strana_ima = svih.div_ceil(na);
        o.push(d((24.0, 316.0, 62.0, 27.0), "Sve", "PLA", Akcija::Sve(true)));
        o.push(d((91.0, 316.0, 84.0, 27.0), "Nijedna", "PLA", Akcija::Sve(false)));
        o.push(d((192.0, 316.0, 36.0, 27.0), "‹", "PLA", Akcija::Strana((strana + strana_ima - 1) % strana_ima)));
        o.push(d((288.0, 316.0, 36.0, 27.0), "›", "PLA", Akcija::Strana((strana + 1) % strana_ima)));
        o.push(d((374.0, 315.0, 92.0, 29.0), "Gotovo", if self.ukljuceno() > 0 { "ZEL" } else { "SIV" }, Akcija::Gotovo));
        o
    }
    fn ukljuceno(&self) -> usize {
        self.ponuda().iter().filter(|x| !self.bez.contains(x.0)).count()
    }
    fn dugmad_menija(&self) -> Vec<Dugme> {
        if let Some(s) = self.bira {
            return self.dugmad_izbora(s);
        }
        let mut o = vec![];
        for i in 0..self.igraci.len() {
            let y = 52.0 + 33.0 * i as f32;
            o.push(d((22.0, y - 1.0, 29.0, 29.0), "", "", Akcija::Boja(i)));
            o.push(d((58.0, y, 186.0, 27.0), "", "", Akcija::Ime(i)));
            if self.igraci.len() > 1 {
                o.push(d((250.0, y + 2.0, 26.0, 23.0), "×", "CRV", Akcija::Ukloni(i)));
            }
        }
        if self.igraci.len() < IGRACA {
            o.push(d((58.0, 53.0 + 33.0 * self.igraci.len() as f32, 130.0, 25.0), "+ Dodaj igrača", "PLA", Akcija::Dodaj));
        }
        for n in 1..=DUZINA {
            let (a, b) = ((n - 1) % 5, (n - 1) / 5);
            o.push(d((300.0 + 38.0 * a as f32, 70.0 + 29.0 * b as f32, 34.0, 26.0), n.to_string(), if n == self.duzina { "ZUT" } else { "PLA" }, Akcija::Duzina(n)));
        }
        o.push(d((318.0, 151.0, 150.0, 38.0), "Počni igru", "ZEL", Akcija::Pocni));
        let (da, svih) = (self.ukljuceno(), self.ponuda().len());
        o.push(d((300.0, 194.0, 186.0, 25.0), if da == svih { "Izbor igara: sve".into() } else { format!("Izbor igara: {da} od {svih}") }, if da == svih { "PLA" } else { "ZUT" }, Akcija::Igre));
        if self.igraci.len() == 1 {
            o.push(d((58.0, 126.0, 186.0, 26.0), "Najbolji rezultati", "ZUT", Akcija::Lista));
        } else {
            o.push(d((300.0, 223.0, 186.0, 25.0), if self.kazna { "Kazna za krađu: DA" } else { "Kazna za krađu: NE" }, if self.kazna { "CRV" } else { "PLA" }, Akcija::Kazna));
        }
        o
    }
    /// Koja je slika na tabli, i da li je na njoj resen ili neresen zadatak: za prelaze i konfete.
    pub fn stanje_slike(&self) -> (u8, Option<bool>) {
        let Some(p) = &self.p else { return (0, None) };
        let r = match p.faza {
            Faza::Kraj => Some(true),
            Faza::Ishod => Some(p.zad().resio.is_some()),
            Faza::Nudi => Some(false),
            _ => None,
        };
        (1 + p.faza as u8 + 20 * (self.gleda > 0.0) as u8 + 40 * self.tabla as u8, r.filter(|_| self.gleda <= 0.0))
    }
    pub fn na_kraju(&self) -> bool {
        self.p.as_ref().is_some_and(|p| p.faza == Faza::Kraj)
    }
    fn mini_zadatak(&self) -> bool {
        self.p.as_ref().is_some_and(|p| matches!(p.zad().vrsta, Vrsta::Mini(_)))
    }
    fn mala(&self) -> bool {
        !self.krupno && self.mini_zadatak()
    }
    fn puna(&self) -> bool {
        self.p.as_ref().is_some_and(|p| matches!(p.faza, Faza::Zadatak | Faza::Ishod | Faza::Nudi) && p.zadatak.as_ref().is_some_and(|z| z.puna()))
    }
    fn mesto(&self) -> Mesto {
        if self.puna() { PUNA } else if self.mala() { MALA } else { VELIKA }
    }
    fn u_zadatku(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let m = self.mesto();
        let (a, b) = ((x - m.x) / m.k, (y - m.y) / m.k);
        let (w, h) = if self.puna() { (518.0, 440.0) } else { (SIRINA, VISINA) };
        ((0.0..w).contains(&a) && (0.0..h).contains(&b)).then_some((a, b))
    }
    /// Broj kolona i redova za toliko polja, i velicina jednog.
    fn resetka(n: usize) -> (usize, usize, f32, f32) {
        let k = (1..=n).min_by_key(|k| (n.div_ceil(*k) * k - n, (*k as i32 * 10 - (n.div_ceil(*k) as i32) * 14).abs())).unwrap_or(1);
        // potpuno popunjena resetka je lepsa, ali ne po cenu dugackih traka
        let k = if k as f32 / n.div_ceil(k) as f32 > 2.6 || k * 2 < n.div_ceil(k) * 2 && n > 3 { (n as f32 * 1.4).sqrt().ceil() as usize } else { k };
        let r = n.div_ceil(k);
        (k, r, BROJEVI.2 / k as f32, BROJEVI.3 / r as f32)
    }
    fn polje_na(&self, x: f32, y: f32) -> Option<usize> {
        let p = self.p.as_ref().filter(|p| p.faza == Faza::Izbor && !self.tabla)?;
        let (k, _, w, h) = Self::resetka(p.polja.len());
        let (a, b) = ((x - BROJEVI.0) / w, (y - BROJEVI.1) / h);
        let i = (a >= 0.0 && b >= 0.0 && a < k as f32).then(|| b as usize * k + a as usize)?;
        p.polja.get(i).is_some_and(|z| !z.otvoreno).then_some(i)
    }
    fn celija_na(&self, x: f32, y: f32) -> Option<(usize, usize)> {
        let p = self.p.as_ref().filter(|p| p.faza == Faza::Postavlja)?;
        let (w, h, _) = celija(p.mreza.n);
        u(TABLA, x, y).then(|| (((x - TABLA.0) / w) as usize, ((y - TABLA.1) / h) as usize)).filter(|(a, b)| *a < p.mreza.n && *b < p.mreza.n)
    }
    fn smetnja(&self) -> bool {
        self.prekid.is_some() || self.upis.is_some() || self.lista.is_some() || self.gleda > 0.0
    }

    // ------------------------------------------------------------ mis i tastatura

    pub fn mis(&mut self, x: f32, y: f32) {
        self.nad = (x, y);
        let (a, b) = self.u_zadatku(x, y).unwrap_or((-1.0, -1.0));
        if let Some(p) = &mut self.p {
            if p.faza == Faza::Zadatak {
                p.zadatak.iter_mut().for_each(|z| z.mis(a, b));
            }
        }
        if let Some(c) = self.celija_na(x, y).filter(|_| !self.smetnja()) {
            self.pomeri_kursor(c);
        }
    }
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        if self.dugmad().iter().any(|q| u(q.p, x, y)) {
            return true;
        }
        if self.smetnja() {
            return false;
        }
        let Some(p) = &self.p else { return false };
        match p.faza {
            Faza::Zadatak => self.u_zadatku(x, y).is_some_and(|(a, b)| p.zadatak.as_ref().is_some_and(|z| z.moze(a, b))) && !self.nad_ciljem(),
            _ => self.polje_na(x, y).is_some() || self.celija_na(x, y).is_some(),
        }
    }
    pub fn klik(&mut self, x: f32, y: f32, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        self.mis(x, y);
        if self.prekid.is_none() && self.gleda > 0.0 {
            return self.posle_table(l);
        }
        if let Some(a) = self.dugmad().iter().find(|q| u(q.p, x, y)).map(|q| q.a) {
            self.javlja.push(Dogadjaj::Efekat(11));
            return self.uradi(a, l, kat, pitanja, seme);
        }
        if self.smetnja() {
            return;
        }
        if self.p.is_none() {
            self.fokus = None;
        } else if let Some(i) = self.polje_na(x, y) {
            self.javlja.push(Dogadjaj::Efekat(11));
            self.posalji(Poruka::Polje(i));
        } else if let Some((a, b)) = self.celija_na(x, y) {
            self.spusti(a, b);
        } else if self.p.as_ref().is_some_and(|p| p.faza == Faza::Providan) {
            self.posalji(Poruka::Dalje);
        } else if let (Some((a, b)), Some(Faza::Zadatak)) = (self.u_zadatku(x, y), self.p.as_ref().map(|p| p.faza)) {
            self.posalji(Poruka::Klik(a, b));
        }
    }
    fn uradi(&mut self, a: Akcija, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        match a {
            Akcija::Boja(i) => {
                // sledeca boja; ako je neciija, zamene se
                let (stara, nova) = (self.igraci[i].1, self.igraci[i].1 % 5 + 1);
                self.igraci.iter_mut().filter(|x| x.1 == nova).for_each(|x| x.1 = stara);
                self.igraci[i].1 = nova;
            }
            Akcija::Ime(i) => self.fokus = Some(i),
            Akcija::Ukloni(i) => {
                self.igraci.remove(i);
                self.fokus = None;
            }
            Akcija::Dodaj => {
                let b = (1..=5).find(|b| self.igraci.iter().all(|x| x.1 != *b)).unwrap_or(1);
                self.igraci.push((String::new(), b));
                self.fokus = Some(self.igraci.len() - 1);
            }
            Akcija::Duzina(n) => self.duzina = n,
            Akcija::Kazna => self.kazna = !self.kazna,
            Akcija::Lista => self.lista = Some(None),
            Akcija::Igre => (self.bira, self.fokus, self.meni_fokus) = (Some(0), None, Some(0)),
            Akcija::Sme(i) => {
                if let Some((k, ..)) = self.ponuda().get(i) {
                    if !self.bez.remove(*k) {
                        self.bez.insert(k.to_string());
                    }
                }
            }
            Akcija::Sve(da) => {
                // iskljuceno ostaje i ono cega na ovom uredjaju nema
                for (k, ..) in self.ponuda() {
                    if da { _ = self.bez.remove(k) } else { _ = self.bez.insert(k.into()) }
                }
            }
            Akcija::Strana(s) => {
                self.bira = Some(s);
                if self.daljinski {
                    // fokus ostaje na istoj strelici, i kad na poslednjoj strani ima manje ikona
                    let desno = self.meni_fokus.and_then(|f| self.dugmad_izbora(s).len().checked_sub(f)).is_some_and(|k| k == 2);
                    self.meni_fokus = Some(self.dugmad_izbora(s).len() - if desno { 2 } else { 3 });
                }
            }
            Akcija::Gotovo if self.ukljuceno() == 0 => self.javlja.push(Dogadjaj::Efekat(8)),
            Akcija::Gotovo => {
                self.bira = None;
                l.bez = self.bez.clone();
                self.javlja.push(Dogadjaj::Liste);
                self.meni_fokus = self.dugmad_menija().iter().position(|q| q.a == Akcija::Igre);
            }
            Akcija::Pocni => self.pocni(l, kat, pitanja, seme),
            Akcija::Dalje => _ = self.posalji(Poruka::Dalje),
            Akcija::Pokusaj => _ = self.posalji(Poruka::Pokusaj),
            Akcija::Preskoci => _ = self.posalji(Poruka::Preskoci),
            Akcija::Odustani => _ = self.posalji(Poruka::Odustani),
            Akcija::Tabla => self.tabla = !self.tabla,
            Akcija::Nova => self.napusti(Prekid::Nova),
            Akcija::Napusti => self.napusti(self.prekid.unwrap_or(Prekid::Izlaz)),
            Akcija::Ostani => self.prekid = None,
            Akcija::Upisi => self.upisi(l),
            Akcija::NeUpisuj => (self.upis, self.lista) = (None, None),
        }
    }
    /// Strelice i OK u meniju i podmeniju, za daljinski.
    fn taster_menija(&mut self, t: Taster, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        let dugmad = self.dugmad_menija();
        let polja: Vec<(usize, Polje)> = dugmad.iter().enumerate().map(|(i, q)| (i, q.p)).collect();
        match t {
            Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                let (dx, dy) = match t {
                    Taster::Levo => (-1.0, 0.0),
                    Taster::Desno => (1.0, 0.0),
                    Taster::Gore => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                self.meni_fokus = pomeri_fokus(&polja, self.meni_fokus, dx, dy);
                self.javlja.push(Dogadjaj::Efekat(11));
            }
            Taster::Potvrda | Taster::Razmak => {
                let idx = self.meni_fokus.filter(|i| *i < dugmad.len()).or_else(|| dugmad.iter().position(|q| q.a == Akcija::Pocni)).unwrap_or(0);
                let a = dugmad[idx].a;
                self.javlja.push(Dogadjaj::Efekat(11));
                self.uradi(a, l, kat, pitanja, seme);
                let nova_len = self.dugmad_menija().len();
                if let Some(m) = &mut self.meni_fokus {
                    *m = (*m).min(nova_len.saturating_sub(1));
                }
            }
            _ => {}
        }
    }
    pub fn taster(&mut self, t: Taster, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        let potvrda = matches!(t, Taster::Potvrda);
        if self.prekid.is_some() {
            if t == Taster::Izlaz {
                self.prekid = None;
                return;
            }
            if !self.daljinski {
                if potvrda {
                    self.prekid = None;
                }
                return;
            }
            let dugmad = self.dugmad();
            let n = dugmad.len();
            let idx = self.dugme_fokus.min(n - 1);
            match t {
                Taster::Gore | Taster::Levo => {
                    self.dugme_fokus = (idx + n - 1) % n;
                    self.javlja.push(Dogadjaj::Efekat(11));
                }
                Taster::Dole | Taster::Desno => {
                    self.dugme_fokus = (idx + 1) % n;
                    self.javlja.push(Dogadjaj::Efekat(11));
                }
                Taster::Potvrda | Taster::Razmak => {
                    let a = dugmad[idx].a;
                    self.javlja.push(Dogadjaj::Efekat(11));
                    self.uradi(a, l, kat, pitanja, seme);
                    self.prekid = None;
                }
                _ => {}
            }
            return;
        }
        if let Some(ime) = &mut self.upis {
            match t {
                Taster::Potvrda => self.upisi(l),
                Taster::Izlaz => self.upis = None,
                _ => kucaj(ime, t),
            }
            return;
        }
        if self.lista.is_some() {
            if t == Taster::Izlaz || potvrda || t == Taster::Razmak {
                self.lista = None;
            }
            return;
        }
        if self.daljinski && self.p.is_none() && self.fokus.is_some() && matches!(t, Taster::Izlaz | Taster::Potvrda) {
            self.fokus = None;
            return;
        }
        if self.daljinski && self.tabla && matches!(t, Taster::Izlaz | Taster::Potvrda | Taster::Razmak) {
            self.tabla = false;
            return;
        }
        if let Some(s) = self.bira.filter(|_| self.p.is_none()) {
            let strana = self.ponuda().len().div_ceil(self.na_strani());
            let a = match t {
                Taster::Izlaz | Taster::Potvrda if t == Taster::Izlaz || !self.daljinski => {
                    if self.ukljuceno() == 0 && t == Taster::Izlaz {
                        self.uradi(Akcija::Sve(true), l, kat, pitanja, seme);
                    }
                    Akcija::Gotovo
                }
                Taster::Levo if !self.daljinski => Akcija::Strana((s + strana - 1) % strana),
                Taster::Desno if !self.daljinski => Akcija::Strana((s + 1) % strana),
                _ if self.daljinski => return self.taster_menija(t, l, kat, pitanja, seme),
                _ => return,
            };
            self.javlja.push(Dogadjaj::Efekat(11));
            return self.uradi(a, l, kat, pitanja, seme);
        }
        if t == Taster::Izlaz {
            return self.prekini(Prekid::Izlaz);
        }
        if self.gleda > 0.0 {
            if potvrda || t == Taster::Razmak {
                self.posle_table(l);
            }
            return;
        }
        let Some(p) = &self.p else {
            if self.daljinski && self.fokus.is_none() {
                return self.taster_menija(t, l, kat, pitanja, seme);
            }
            return match (self.fokus, t) {
                (_, Taster::Gore) => self.fokus = Some(self.fokus.map_or(0, |f| f.max(1) - 1)),
                (_, Taster::Dole | Taster::Preskoci) => self.fokus = Some(self.fokus.map_or(0, |f| (f + 1) % self.igraci.len())),
                (Some(f), Taster::Potvrda) if f + 1 < self.igraci.len() => self.fokus = Some(f + 1),
                (_, Taster::Potvrda) => self.pocni(l, kat, pitanja, seme),
                (Some(f), _) => kucaj(&mut self.igraci[f].0, t),
                _ => {}
            };
        };
        match p.faza {
            Faza::Izbor if self.daljinski => {
                let (k, _, w, h) = Self::resetka(p.polja.len());
                let mut polja: Vec<(usize, Polje)> = p
                    .polja
                    .iter()
                    .enumerate()
                    .filter(|(_, z)| !z.otvoreno)
                    .map(|(i, _)| (i, (BROJEVI.0 + w * (i % k) as f32, BROJEVI.1 + h * (i / k) as f32, w, h)))
                    .collect();
                polja.push((usize::MAX, (388.0, 13.0, 94.0, 24.0)));
                match t {
                    Taster::Levo | Taster::Desno | Taster::Gore | Taster::Dole => {
                        let (dx, dy) = match t {
                            Taster::Levo => (-1.0, 0.0),
                            Taster::Desno => (1.0, 0.0),
                            Taster::Gore => (0.0, -1.0),
                            _ => (0.0, 1.0),
                        };
                        self.izbor_polje = pomeri_fokus(&polja, self.izbor_polje, dx, dy);
                        self.javlja.push(Dogadjaj::Efekat(11));
                    }
                    Taster::Potvrda | Taster::Razmak => {
                        let iz = self.izbor_polje.filter(|i| polja.iter().any(|(x, _)| x == i)).or_else(|| polja.first().map(|x| x.0));
                        match iz {
                            Some(usize::MAX) => self.tabla = !self.tabla,
                            Some(i) => {
                                self.javlja.push(Dogadjaj::Efekat(11));
                                self.posalji(Poruka::Polje(i));
                            }
                            None => {}
                        }
                    }
                    _ => {}
                }
            }
            Faza::Zadatak => _ = self.posalji(Poruka::Taster(t)),
            Faza::Redosled | Faza::Najava | Faza::Ishod if potvrda || t == Taster::Razmak => _ = self.posalji(Poruka::Dalje),
            Faza::Nudi => match t {
                Taster::Levo | Taster::Desno if self.daljinski => {
                    self.dugme_fokus ^= 1;
                    self.javlja.push(Dogadjaj::Efekat(11));
                }
                Taster::Potvrda | Taster::Razmak => _ = self.posalji(if self.daljinski && self.dugme_fokus == 1 { Poruka::Preskoci } else { Poruka::Pokusaj }),
                Taster::Preskoci => _ = self.posalji(Poruka::Preskoci),
                _ => {}
            },
            Faza::Kraj => match t {
                Taster::Levo | Taster::Desno if self.daljinski => {
                    self.dugme_fokus ^= 1;
                    self.javlja.push(Dogadjaj::Efekat(11));
                }
                Taster::Potvrda | Taster::Razmak => self.napusti(if self.daljinski && self.dugme_fokus == 1 { Prekid::Izlaz } else { Prekid::Nova }),
                _ => {}
            },
            Faza::Postavlja => {
                let n = p.mreza.n;
                let (x, y) = self.kursor;
                // prvi pritisak uvodi kliker na tablu, na polje na kome je bio prethodni
                if !self.na_tabli && !matches!(t, Taster::Slovo(_) | Taster::Brisi) {
                    return self.pomeri_kursor((x, y));
                }
                let c = match t {
                    Taster::Levo => ((x + n - 1) % n, y),
                    Taster::Desno => ((x + 1) % n, y),
                    Taster::Gore => (x, (y + n - 1) % n),
                    Taster::Dole => (x, (y + 1) % n),
                    Taster::Potvrda | Taster::Razmak => {
                        return self.spusti(x, y);
                    }
                    _ => return,
                };
                self.pomeri_kursor(c);
            }
            Faza::Providan if potvrda || t == Taster::Razmak => _ = self.posalji(Poruka::Dalje),
            _ => {}
        }
    }

    // ------------------------------------------------------------ slika

    fn nad_ciljem(&self) -> bool {
        let c = if self.krupno { CILJ_K } else { CILJ };
        self.mini_zadatak() && u((c.x, c.y, SIRINA * c.k, VISINA * c.k), self.nad.0, self.nad.1)
    }
    fn boja_okvira(&self) -> u8 {
        match &self.p {
            Some(p) if p.faza == Faza::Kraj => p.igraci[p.poredak()[0].1].boja,
            // dok se gleda tabla, okvir je jos u boji onoga ko je igrao
            Some(p) => p.igraci[p.igra].boja,
            None => self.igraci[self.fokus.unwrap_or(0).min(self.igraci.len() - 1)].1,
        }
    }
    /// Pozadina, semafori i sat, u koordinatama celog platna.
    pub fn ime_sad(&self) -> Option<&String> {
        self.upis.as_ref().or_else(|| self.fokus.filter(|_| self.p.is_none()).map(|f| &self.igraci[f].0))
    }
    /// Sta daljinski sada radi (kucanje opisuje igra.rs).
    pub fn komande(&self) -> crate::komande::Komande {
        use crate::komande::K;
        if self.prekid.is_some() {
            return vec![(K::GoreDole, "biraj"), (K::Ok, "potvrdi"), (K::Nazad, "nastavi igru")];
        }
        if self.lista.is_some() {
            return vec![(K::Ok, "zatvori")];
        }
        if self.p.is_none() && self.bira.is_some() {
            return vec![(K::Strelice, "biraj igru"), (K::Ok, "uključi ili isključi"), (K::Nazad, "gotovo")];
        }
        let Some(p) = &self.p else { return vec![(K::Strelice, "biraj"), (K::Ok, "uključi ili promeni"), (K::Nazad, "nazad u kviz")] };
        if self.gleda > 0.0 {
            return vec![(K::Ok, "dalje")];
        }
        if self.tabla {
            return vec![(K::Ok, "nazad na brojeve")];
        }
        let mut v = match p.faza {
            Faza::Redosled | Faza::Najava => vec![(K::Ok, "počni")],
            Faza::Izbor => vec![(K::Strelice, "biraj broj"), (K::Ok, "otvori zadatak")],
            Faza::Zadatak if p.cita > 0.0 => vec![(K::Nista, "Slušaj pitanje")],
            Faza::Zadatak => p.zadatak.as_ref().map_or(vec![], |z| z.komande()),
            Faza::Nudi => vec![(K::LevoDesno, "biraj"), (K::Ok, "potvrdi")],
            Faza::Ishod | Faza::Providan => vec![(K::Ok, "dalje")],
            Faza::Postavlja => vec![(K::Strelice, "pomeraj kliker"), (K::Ok, "spusti ga")],
            Faza::Kraj => vec![(K::LevoDesno, "biraj"), (K::Ok, "potvrdi")],
        };
        v.push((K::Nazad, if p.faza == Faza::Zadatak { "odustani ili prekini" } else { "izlaz" }));
        v
    }
    pub fn trazi_tekst(&self) -> bool {
        if self.prekid.is_some() || self.lista.is_some() && self.upis.is_none() {
            return false;
        }
        self.upis.is_some() || match &self.p {
            None => self.fokus.is_some(),
            Some(p) => p.faza == Faza::Zadatak && self.gleda <= 0.0 && p.zadatak.as_ref().is_some_and(|z| z.trazi_tekst()),
        }
    }
    pub fn levo(&self, siroko: bool, dugo: bool) -> Vec<Crtez> {
        let mut o = vec![];
        let sl = |o: &mut Vec<Crtez>, i: String, x: f32, y: f32, w: f32, h: f32| o.push(Crtez::Slika(i, x, y, w, h, CELA));
        let dx = if dugo { 650.0 / 3.0 } else { 0.0 };
        let (w, _) = if dugo { (4000.0 / 3.0, 600.0) } else if siroko { (3200.0 / 3.0, 600.0) } else { (800.0, 600.0) };
        sl(&mut o, if dugo { "MP_DUGO" } else if siroko { "MP_SIROKO" } else { "MP_POZADINA" }.into(), 0.0, 0.0, w, 600.0);
        let (naslov, podnaslov) = self.naslov_partije();
        let np = if siroko { (440.0 + dx, 12.0, 480.0, 46.0) } else { (236.0, 34.0, 450.0, 52.0) };
        for (s, b) in [(2.0, [0, 60, 40]), (0.0, [255, 246, 90])] {
            sredina(&mut o, &naslov, (np.0 + s, np.1 + s - if podnaslov.is_empty() { 0.0 } else { 9.0 }, np.2, np.3), if podnaslov.is_empty() { 42.0 } else { 34.0 }, b);
            if !podnaslov.is_empty() {
                sredina(&mut o, &podnaslov, (np.0 + s * 0.6, np.1 + np.3 * 0.72 + s * 0.6, np.2, 22.0), 17.0, if s > 0.0 { b } else { [255, 255, 255] });
            }
        }
        let red = self.redovi();
        let n = red.len();
        let na_potezu = self.p.as_ref().filter(|p| p.faza != Faza::Kraj).map(|p| p.igra);
        for (i, (ime, boja, bod)) in red.iter().enumerate() {
            let k = if n == 3 { 1.08 } else { 1.25 };
            let (x, y, k) = if dugo && n > 3 {
                (if i == 4 { 206.0 } else { 90.0 + 232.0 * (i % 2) as f32 }, 92.0 + 118.0 * (i / 2) as f32, 1.15)
            } else if dugo {
                (315.0 - 95.0 * k, 84.0 + 101.0 * k * i as f32, k)
            } else if siroko {
                if n <= 3 {
                    (212.0 - 95.0 * k, 84.0 + 101.0 * k * i as f32, k)
                } else {
                    (if i == 4 { 117.0 } else { 14.0 + 202.0 * (i % 2) as f32 }, 104.0 + 112.0 * (i / 2) as f32, 1.02)
                }
            } else {
                let k = [1.0, 1.0, 1.0, 0.79, 0.63][n - 1];
                (105.0 - 95.0 * k, 152.0 + 105.0 * k * i as f32, k)
            };
            self.semafor(&mut o, na_potezu == Some(i), ime, *boja, *bod, x, y, k);
        }
        // sat sa klikerima koji se tope
        let (x, y, k) = if siroko { (if dugo { 315.0 } else { 212.0 } - 77.0, 440.0, 1.0) } else { (105.0 - 77.0 * 0.76, 478.0, 0.76) };
        let (x, y, k) = match self.mesto_tv(siroko, dugo) {
            Some(_) if siroko => (if dugo { 352.0 } else { 240.0 }, 440.0, 1.0),
            _ => (x, y, k),
        };
        self.crtaj_sat(&mut o, x, y, k);
        o
    }
    /// Gde stoji televizor sa voditeljem i koliko je umanjen (okvir je 195x172).
    pub fn mesto_tv(&self, siroko: bool, dugo: bool) -> Option<(f32, f32, f32)> {
        if !self.ima_lice {
            return None;
        }
        match (siroko, self.redovi().len()) {
            (true, _) if dugo => Some((130.0, 428.0, 0.98)),
            (true, _) => Some((22.0, 428.0, 0.98)),
            (_, 1) => Some((10.0, 272.0, 0.98)),
            (_, 2) => Some((41.0, 364.0, 0.64)),
            _ => None,
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn semafor(&self, o: &mut Vec<Crtez>, na_potezu: bool, ime: &str, boja: u8, bod: i32, x: f32, y: f32, k: f32) {
        let sl = |o: &mut Vec<Crtez>, i: String, x: f32, y: f32, w: f32, h: f32| o.push(Crtez::Slika(i, x, y, w, h, CELA));
        if na_potezu {
            let z = 3.0 + 3.0 * (self.t * 4.0).sin().abs();
            sl(o, "MP_SJAJ".into(), x - (8.0 + z) * k, y - (8.0 + z) * k, (206.0 + 2.0 * z) * k, (118.0 + 2.0 * z) * k);
        }
        sl(o, format!("MP_SEM_{}", SLOVO[boja as usize]), x, y, 190.0 * k, 102.0 * k);
        sredina(o, ime, (x + 34.0 * k, y + 4.0 * k, 118.0 * k, 19.0 * k), 17.5 * k, [40, 20, 60]);
        for (j, c) in [100, 10, 1].into_iter().enumerate() {
            if bod < 0 && j == 0 {
                // u originalu nema minusa, jer se tamo bodovi ne gube
                o.push(Crtez::Boja([0, 0, 0], x + 41.0 * k, y + 35.0 * k, 36.0 * k, 40.0 * k));
                o.push(Crtez::Boja([255, 30, 20], x + 49.0 * k, y + 52.5 * k, 20.0 * k, 5.0 * k));
                continue;
            }
            let c = (bod.abs().min(999) / c % 10) as f32;
            o.push(Crtez::Slika("CIFRE".into(), x + (41.0 + 36.0 * j as f32) * k, y + 35.0 * k, 36.0 * k, 40.0 * k, [c / 10.0, 0.04, (c + 1.0) / 10.0, 0.96]));
        }
    }
    fn crtaj_sat(&self, o: &mut Vec<Crtez>, x: f32, y: f32, k: f32) {
        let sl = |o: &mut Vec<Crtez>, i: String, x: f32, y: f32, w: f32, h: f32| o.push(Crtez::Slika(i, x, y, w, h, CELA));
        sl(o, "MP_SAT".into(), x, y, 154.0 * k, 158.0 * k);
        let vidi = self.p.as_ref().filter(|p| matches!(p.faza, Faza::Zadatak | Faza::Najava | Faza::Nudi | Faza::Ishod));
        let s = vidi.map_or(0, |p| if p.faza == Faza::Najava { p.zad().vreme } else { p.ostalo }.ceil() as u32);
        o.push(Crtez::Boja([0, 0, 0], x + 28.7 * k, y + 60.0 * k, 97.0 * k, 36.7 * k));
        o.push(Crtez::Tekst(format!("{:02}:{:02}", s / 60, s % 60), x + 28.7 * k, y + 61.0 * k, 31.6 * k, [255, 0, 0], crate::igra::Pismo::Cifre, 97.0 * k));
        if let Some(p) = vidi.filter(|p| p.faza != Faza::Nudi) {
            let (boje, svih, ima) = (p.boja_klikera(), p.u_igri(), p.klikera());
            for i in 0..svih {
                let mut r = 17.5;
                if i >= ima {
                    r = 5.0;
                } else if i + 1 == ima && p.faza == Faza::Zadatak {
                    r = 7.0 + 10.5 * p.topljenje();
                }
                let (cx, cy) = (x + (77.0 + 18.5 * (i as f32 - (svih as f32 - 1.0) / 2.0)) * k, y + 115.0 * k);
                sl(o, format!("KLIK_{}", if i < ima { SLOVO[boje[i % boje.len()] as usize] } else { "T" }), cx - r * k / 2.0, cy - r * k / 2.0, r * k, r * k);
            }
        }
    }
    /// Ko igra, sa bojom i bodovima; u meniju semafori vec stoje sa imenima, da se vidi kako ce izgledati.
    fn redovi(&self) -> Vec<(String, u8, i32)> {
        match &self.p {
            Some(p) => p.igraci.iter().enumerate().map(|(k, i)| (i.ime.clone(), i.boja, self.prikaz.get(k).copied().unwrap_or(i.bodovi))).collect(),
            None => self.igraci.iter().enumerate().map(|(i, x)| (if x.0.is_empty() { format!("Igrač {}", i + 1) } else { x.0.clone() }, x.1, 0)).collect(),
        }
    }
    fn naslov_partije(&self) -> (String, String) {
        match &self.p {
            None => ("Igraj u društvu".to_string(), "Od jednog do pet igrača, svako u svojoj boji".to_string()),
            Some(p) if p.faza == Faza::Kraj => ("Kraj partije".into(), String::new()),
            Some(p) => {
                let n = p.polja.len();
                (format!("Zadatak {} od {n}", (p.otvorenih() + (p.faza == Faza::Izbor || p.faza == Faza::Redosled) as usize).min(n)), String::new())
            }
        }
    }
    /// Naslov, semafori i sat u zadatim poljima (krupan i uspravan raspored).
    pub fn semafori(&self, o: &mut Vec<Crtez>, np: Polje, mesta: Polje, sat: Polje) {
        let (naslov, _) = self.naslov_partije();
        if np.2 > 0.0 {
            for (s, b) in [(2.0, [0, 60, 40]), (0.0, [255, 246, 90])] {
                sredina(o, &naslov, (np.0 + s, np.1 + s, np.2, np.3), 40.0f32.min(np.3), b);
            }
        }
        let red = self.redovi();
        let na_potezu = self.p.as_ref().filter(|p| p.faza != Faza::Kraj).map(|p| p.igra);
        // broj kolona pri kome su semafori najveci
        let mera = |c: usize| (mesta.2 / (198.0 * c as f32)).min(mesta.3 / (112.0 * red.len().div_ceil(c) as f32)).min(1.75);
        let kolona = (1..=red.len()).max_by(|a, b| mera(*a).total_cmp(&mera(*b)).then(b.cmp(a))).unwrap_or(1);
        let (k, redova) = (mera(kolona), red.len().div_ceil(kolona));
        for (i, (ime, boja, bod)) in red.iter().enumerate() {
            let u_redu = if i / kolona + 1 == redova { red.len() - kolona * (redova - 1) } else { kolona };
            let x = mesta.0 + mesta.2 / 2.0 + ((i % kolona) as f32 - u_redu as f32 / 2.0) * 198.0 * k + 4.0 * k;
            let y = mesta.1 + mesta.3 / 2.0 + ((i / kolona) as f32 - redova as f32 / 2.0) * 112.0 * k + 5.0 * k;
            self.semafor(o, na_potezu == Some(i), ime, *boja, *bod, x, y, k);
        }
        let k = (sat.2 / 154.0).min(sat.3 / 158.0);
        self.crtaj_sat(o, sat.0 + (sat.2 - 154.0 * k) / 2.0, sat.1 + (sat.3 - 158.0 * k) / 2.0, k);
    }
    /// Poruka u traci ispod table.
    fn poruka(&self) -> String {
        if self.bira.is_some() && self.p.is_none() {
            return if self.ukljuceno() == 0 { "Ostavi bar jednu igru!" } else { "Izaberi šta sme da dođe" }.into();
        }
        let Some(p) = &self.p else { return if self.daljinski { "OK na klikeru menja boju" } else { "Klikni kliker da promeniš boju" }.into() };
        let ime = &p.igraci[p.igra].ime;
        if self.puna() && self.gleda <= 0.0 {
            let upisuje = p.zadatak.as_ref().is_some_and(|z| z.trazi_tekst());
            match p.faza {
                Faza::Zadatak if upisuje => return String::new(),
                Faza::Zadatak if p.cita <= 0.0 => return format!("{ime}, vredi {}", bodova(p.bodova())),
                Faza::Ishod => return self.ishod(p),
                _ => {}
            }
        }
        if self.gleda > 0.0 {
            return if p.poslednji.is_some_and(|(x, y)| p.mreza.p[y * p.mreza.n + x] == PROVIDAN) { "Providan kliker smeta svima!".into() } else { if self.daljinski { "OK za nastavak" } else { "Klikni za nastavak" }.into() };
        }
        match p.faza {
            Faza::Redosled => "Redosled je izvučen".into(),
            Faza::Izbor => format!("{ime} bira broj"),
            Faza::Najava => format!("{ime}, spremi se!"),
            Faza::Zadatak if p.cita > 0.0 => "Slušaj pitanje".into(),
            Faza::Zadatak => p.zadatak.as_ref().map(|z| z.poruka()).filter(|t| !t.is_empty() && t.chars().count() < 40).unwrap_or(format!("{ime} rešava")),
            Faza::Nudi => format!("{ime} odlučuje"),
            Faza::Providan => "Providan kliker smeta svima!".into(),
            Faza::Ishod => if p.zad().resio.is_some() { "Tačno!" } else { "Rešenje niko nije našao" }.into(),
            Faza::Postavlja => if self.daljinski { "Strelice pomeraju, OK spušta" } else { "Klikni polje ili koristi strelice" }.into(),
            Faza::Kraj => "Čestitamo!".into(),
        }
    }
    /// Sredisnji panel sa okvirom u boji igraca.
    pub fn panel(&self, l: &Liste) -> Vec<Crtez> {
        let mut o = vec![Crtez::Slika(format!("MP_PLOCA_{}", SLOVO[self.boja_okvira() as usize]), -10.0, -13.0, 548.0, 412.0, CELA)];
        let uz_dugme = self.puna() && self.gleda <= 0.0 && self.p.as_ref().is_some_and(|p| p.faza != Faza::Nudi);
        sredina(&mut o, &self.poruka(), if uz_dugme { (98.0, 404.0, 268.0, 34.0) } else { (108.0, 401.0, 356.0, 34.0) }, 21.0, LJUB);
        match &self.p {
            None if self.bira.is_some() => self.izbor_igara(&mut o),
            None => self.meni(&mut o),
            Some(p) if self.gleda > 0.0 => {
                sredina(&mut o, "Klikeri na tabli", (20.0, 5.0, 464.0, 24.0), 21.0, CRV);
                self.mreza(&mut o, p, false);
            }
            Some(p) => match p.faza {
                Faza::Redosled => self.redosled(&mut o, p),
                Faza::Izbor if self.tabla => {
                    natpis(&mut o, "Klikeri na tabli", 100.0, 5.0, 21.0, CRV);
                    self.mreza(&mut o, p, false);
                }
                Faza::Izbor => self.brojevi(&mut o, p),
                Faza::Najava => self.najava(&mut o, p),
                Faza::Zadatak | Faza::Ishod | Faza::Nudi => self.zadatak(&mut o, p),
                Faza::Postavlja | Faza::Providan => self.postavlja(&mut o, p),
                Faza::Kraj => self.kraj(&mut o, p),
            },
        }
        if let Some(ime) = &self.upis {
            let r = self.p.as_ref().map_or(0, |p| p.igraci[0].bodovi) as u32;
            crtaj_upis(&mut o, l.mesto(&self.kljuc(), r, false).unwrap_or(0), Mera::Bodovi, r, ime, self.t);
        } else if let Some(m) = self.lista {
            crtaj_listu(&mut o, &format!("Jedan igrač, zadataka: {}", self.duzina), Mera::Bodovi, l.lista(&self.kljuc()), m);
        }
        if self.prekid.is_some() {
            let u_zadatku = self.daljinski && self.p.as_ref().is_some_and(|p| p.faza == Faza::Zadatak);
            prozorcic(&mut o, if u_zadatku { (104.0, 120.0, 294.0, 190.0) } else { (104.0, 130.0, 294.0, 124.0) });
            naslov(&mut o, if u_zadatku { "Pauza zadatka" } else { "Da prekinemo partiju?" }, (114.0, 132.0, 274.0, 32.0), 25.0);
            sredina(&mut o, if u_zadatku { "Izaberi šta želiš da uradiš." } else { "Dosadašnji bodovi se neće sačuvati." }, (114.0, 166.0, 274.0, 24.0), 17.0, LJUB);
        }
        let dugmad = self.dugmad();
        let fokus_idx = if !self.daljinski {
            None
        } else if self.prekid.is_some() || self.p.as_ref().is_some_and(|p| matches!(p.faza, Faza::Nudi | Faza::Kraj)) {
            Some(self.dugme_fokus.min(dugmad.len().saturating_sub(1)))
        } else if self.p.is_none() && self.fokus.is_none() && self.upis.is_none() && self.lista.is_none() {
            self.meni_fokus.filter(|i| *i < dugmad.len())
        } else if self.p.as_ref().is_some_and(|p| p.faza == Faza::Izbor) && (self.tabla || self.izbor_polje == Some(usize::MAX)) {
            Some(0)
        } else {
            None
        };
        for (i, q) in dugmad.iter().enumerate() {
            let fokus = fokus_idx == Some(i);
            if !q.boja.is_empty() {
                let ispod = u(q.p, self.nad.0, self.nad.1);
                dugme(&mut o, q.p, &q.t, if (ispod || fokus) && q.boja != "ZUT" { "ZUT" } else { q.boja });
            }
            if fokus {
                Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" }.okvir(&mut o, [255, 200, 0], (q.p.0 - 3.0, q.p.1 - 3.0, q.p.2 + 6.0, q.p.3 + 6.0), 3.0);
            }
        }
        o
    }
    fn izbor_igara(&self, o: &mut Vec<Crtez>) {
        let (svi, strana, na) = (self.ponuda(), self.bira.unwrap_or(0), self.na_strani());
        natpis(o, "Šta želite da igrate?", 24.0, 10.0, 26.0, CRV);
        sredina(o, &format!("Uključeno: {} od {}", self.ukljuceno(), svi.len()), (310.0, 12.0, 170.0, 26.0), 19.0, LJUB);
        for (i, (kljuc, ime, ikona)) in svi.iter().enumerate().skip(strana * na).take(na) {
            let p @ (x, y, w, h) = self.ikona(i % na);
            let da = !self.bez.contains(*kljuc);
            if ikona.starts_with("UI_") {
                o.push(Crtez::Boja([20, 92, 66], x, y, w, h));
            }
            o.push(Crtez::Slika(ikona.clone(), x, y, w, h, CELA));
            if !da {
                o.push(Crtez::Veo([176, 255, 234], 0.72, x, y, w, h));
            }
            if u(p, self.nad.0, self.nad.1) {
                PUNA.okvir(o, [255, 200, 0], (x - 2.0, y - 2.0, w + 4.0, h + 4.0), 2.5);
            }
            o.push(Crtez::Slika(if da { "KLIK_G" } else { "KRSTIC" }.into(), x + w - 14.0, y - 7.0, 22.0, 22.0, CELA));
            sredina(o, ime, (x - 11.0, y + h + 1.0, w + 22.0, 16.0), if self.krupno { 14.5 } else { 12.5 }, if da { LJUB } else { [140, 130, 150] });
        }
        sredina(o, &format!("{} / {}", strana + 1, svi.len().div_ceil(na)), (230.0, 316.0, 56.0, 27.0), 19.0, LJUB);
    }
    fn meni(&self, o: &mut Vec<Crtez>) {
        natpis(o, "Igrači", 58.0, 14.0, 27.0, CRV);
        sredina(o, "Zadataka po igraču", (296.0, 36.0, 196.0, 30.0), 22.0, CRV);
        for (i, (ime, boja)) in self.igraci.iter().enumerate() {
            let y = 52.0 + 33.0 * i as f32;
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[*boja as usize]), 22.0, y - 1.0, 29.0, 29.0, CELA));
            let f = self.fokus == Some(i);
            kucica(o, (58.0, y, 186.0, 27.0), if f { "Z" } else { "B" });
            let k = if f && self.t % 1.0 < 0.55 { "|" } else { "" };
            if ime.is_empty() && !f {
                natpis(o, &format!("Igrač {}", i + 1), 67.0, y + 2.5, 20.0, [170, 160, 185]);
            } else {
                natpis(o, &format!("{ime}{k}"), 67.0, y + 2.5, 20.0, [40, 20, 60]);
            }
        }
        let n = self.igraci.len() * self.duzina;
        sredina(o, &format!("Ukupno: {}", mnozina(n as i32, "zadatak", "zadatka", "zadataka")), (296.0, 126.0, 196.0, 24.0), 19.0, LJUB);
        let t = if self.igraci.len() == 1 {
            "Kad igraš sam, skupljaš klikere svih boja. Tri ista u nizu vrede 3 boda, četiri 5, a pet 7. Što pre rešiš zadatak, više ti klikera ostaje. Najbolji rezultati se pamte posebno za svaku dužinu igre."
        } else {
            "Iza svakog broja je pitanje ili mini igra. Dok razmišljaš, klikeri se tope! Ako pogrešiš, sledeći igrač može da pokuša za upola manje vremena. Osvojene klikere stavljaš na tablu: tri u nizu vrede 3 boda, četiri 5, a pet 7. Tuđi klikeri prekidaju niz. Pobeđuje ko skupi najviše bodova."
        };
        let kazna = if self.kazna && self.igraci.len() > 1 { " Uz kaznu za krađu: prvi koji pokuša tuđe pitanje i pogreši gubi 1 bod, sledeći 2 i tako do poslednjeg." } else { "" };
        pasus_u(o, &format!("{t}{kazna}"), (26.0, 253.0, 440.0, 93.0), 19.0, LJUB);
    }
    fn redosled(&self, o: &mut Vec<Crtez>, p: &Partija) {
        naslov(o, if p.sam() { "Spremi klikere!" } else { "Ovim redom igrate" }, (20.0, 20.0, 464.0, 40.0), 34.0);
        for (i, g) in p.igraci.iter().enumerate() {
            let y = 74.0 + 44.0 * i as f32 + 22.0 * (5 - p.igraci.len()) as f32;
            sredina(o, &format!("{}.", i + 1), (128.0, y, 40.0, 38.0), 32.0, LJUB);
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[g.boja as usize]), 172.0, y + 2.0, 34.0, 34.0, CELA));
            natpis(o, &g.ime, 218.0, y + 1.0, 31.0, [40, 20, 60]);
        }
    }
    /// Broj polja, od cifara sa originalne table za izbor pitanja (tamo su 110x70, sa dosta praznog oko cifre).
    fn broj(o: &mut Vec<Crtez>, n: usize, svih: usize, (x, y, w, h): Polje, svetlo: bool) {
        let t = n.to_string();
        // i jednocifreni su iste velicine kao najduzi broj na tabli
        let najsire = 52.0 + 33.0 * (svih.to_string().len() - 1) as f32;
        // cifra je visoka 57 i siroka oko 40; druga je primaknuta kao u rukopisu
        let sir = 40.0 + 33.0 * (t.len() - 1) as f32;
        let k = (h / 66.0).min(w / najsire).min(1.25);
        let x0 = x + (w - sir * k) / 2.0;
        for (i, c) in t.chars().enumerate() {
            // sredina crteza cifre je na (52, 33)
            let cx = x0 + (20.0 + 33.0 * i as f32) * k;
            o.push(Crtez::Slika(format!("CIF_{}{c}", if svetlo { "U" } else { "D" }), cx - 52.0 * k, y + h / 2.0 - 33.0 * k, 110.0 * k, 70.0 * k, CELA));
        }
    }
    fn brojevi(&self, o: &mut Vec<Crtez>, p: &Partija) {
        natpis(o, &format!("{}, izaberi broj!", p.igraci[p.igra].ime), 24.0, 11.0, 25.0, CRV);
        let n = p.polja.len();
        let (k, r, w, h) = Self::resetka(n);
        let nad = self.polje_na(self.nad.0, self.nad.1);
        for i in 0..=r {
            linija(o, true, i, BROJEVI.0 - 5.0, BROJEVI.1 + h * i as f32, BROJEVI.2 + 10.0);
        }
        for i in 0..=k {
            linija(o, false, i, BROJEVI.0 + w * i as f32, BROJEVI.1 - 5.0, BROJEVI.3 + 10.0);
        }
        for (i, z) in p.polja.iter().enumerate() {
            let q = (BROJEVI.0 + w * (i % k) as f32 + 3.0, BROJEVI.1 + h * (i / k) as f32 + 3.0, w - 6.0, h - 6.0);
            if !z.otvoreno {
                let fokus = self.daljinski && self.izbor_polje == Some(i);
                Self::broj(o, i + 1, n, (q.0, q.1 + q.3 * 0.04, q.2, q.3 * 0.92), nad == Some(i) || fokus);
                if fokus {
                    Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" }.okvir(o, [255, 200, 0], q, 3.0);
                }
            } else {
                let v = (q.2.min(q.3) * 0.8).min(54.0);
                let b = z.resio.map_or("T", |g| if p.sam() { "G" } else { SLOVO[p.igraci[g].boja as usize] });
                o.push(Crtez::Slika(format!("KLIK_{b}"), q.0 + (q.2 - v) / 2.0, q.1 + (q.3 - v) / 2.0, v, v, CELA));
            }
        }
    }
    fn najava(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let (ime, cilj, pravila) = p.opis();
        prozorcic(o, (52.0, 24.0, 398.0, 284.0));
        let ikona = match p.zad().vrsta {
            Vrsta::Mini(i) => ime_ikone(i),
            Vrsta::Pitanje(n) => format!("UI_SIRINIVO{n}"),
            Vrsta::DaNe(_) => "UI_SIRINIVO3".into(),
            Vrsta::Slozi => "UI_SIRINIVO2".into(),
        };
        if ikona.starts_with("UI_") {
            o.push(Crtez::Boja([20, 92, 66], 72.0, 36.0, 76.0, 65.0));
        }
        o.push(Crtez::Slika(ikona, 72.0, 36.0, 76.0, 65.0, CELA));
        naslov(o, &ime, (152.0, 34.0, 286.0, 40.0), 32.0);
        let k = p.boja_klikera();
        let v = 30.0;
        let sir = 34.0 * k.len() as f32;
        for (i, b) in k.iter().enumerate() {
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[*b as usize]), 295.0 - sir / 2.0 + 34.0 * i as f32 + 2.0, 78.0, v, v, CELA));
        }
        sredina(o, &format!("Vredi {} i {}, vreme {}", bodova(p.bodova()), klikera(k.len()), sat(p.zad().vreme)), (64.0, 114.0, 374.0, 28.0), 22.0, LJUB);
        sredina(o, cilj, (64.0, 144.0, 374.0, 28.0), 21.0, CRV);
        pasus_u(o, pravila, (74.0, 178.0, 356.0, 124.0), 20.0, LJUB);
    }
    fn ishod(&self, p: &Partija) -> String {
        let Some(z) = &p.zadatak else { return String::new() };
        if self.puna() && p.zad().resio.is_none() && p.u_ruci().is_none() {
            return z.tacno_je().map_or("Niko nije rešio!".into(), |t| format!("Niko nije rešio! Tačno je: {t}"));
        }
        match p.zad().resio {
            Some(i) if z.delovi().is_none() => format!("{} dobija {} i {}!", p.igraci[i].ime, bodova(p.bodova()), klikera(p.u_ruci().map_or(0, |r| r.1))),
            Some(i) => format!("{}: niz je završen do kraja!", p.igraci[i].ime),
            None if p.u_ruci().is_some() => "Niz je prekinut. Pogođeno se računa.".into(),
            None => format!("Niko nije rešio, na tablu ide providan kliker.{}", if p.kazna { " Neuspela krađa je koštala bodove." } else { "" }),
        }
    }
    /// Klikeri koji se tope u mehuru pored pitanja, i skala vremena na tabli "da ili ne", kao u kvizu.
    fn uz_punu(&self, o: &mut Vec<Crtez>, p: &Partija) {
        match p.zad().vrsta {
            Vrsta::Pitanje(1 | 4) => {
                let (boje, ima) = (p.boja_klikera(), p.klikera());
                const M: [&[(f32, f32)]; 5] = [&[(0., 0.)], &[(-17., 0.), (17., 0.)], &[(0., -15.), (-17., 14.), (17., 14.)], &[(-16., -15.), (16., -15.), (-16., 15.), (16., 15.)], &[(-22., -16.), (22., -16.), (0., 0.), (-22., 16.), (22., 16.)]];
                for (i, (dx, dy)) in M[p.u_igri().clamp(1, 5) - 1].iter().enumerate() {
                    let r = if i >= ima { 7.0 } else if i + 1 == ima && p.faza == Faza::Zadatak { 11.0 + 17.0 * p.topljenje() } else { 28.0 };
                    let b = if i < ima { SLOVO[boje[i % boje.len()] as usize] } else { "T" };
                    o.push(Crtez::Slika(format!("KLIK_{b}"), 405.0 + dx - r / 2.0, 295.0 + dy - r / 2.0, r, r, CELA));
                }
            }
            Vrsta::DaNe(_) => {
                let w = if p.faza == Faza::Ishod { 0.0 } else { (p.ostalo / 60.0).clamp(0.0, 1.0) };
                o.push(Crtez::Slika("UI_IMGSKALA".into(), 40.0, 337.0, 420.0 * w, 20.0, [0.0, 0.0, w, 1.0]));
            }
            _ => {}
        }
    }
    fn zadatak(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let Some(z) = &p.zadatak else { return };
        let (ime, cilj, pravila) = p.opis();
        let m = self.mesto();
        if self.puna() {
            let pre = o.len();
            z.scena(o, &m);
            // dok se odlucuje, u traci ispod table nema unosa
            if p.faza != Faza::Zadatak {
                let traka: Vec<Crtez> = o.split_off(pre).into_iter().filter(|c| !matches!(c, Crtez::Tekst(_, _, y, ..) | Crtez::Boja(_, _, y, ..) | Crtez::Slika(_, _, y, ..) if *y > 390.0)).collect();
                o.extend(traka);
            }
            self.uz_punu(o, p);
            o.push(Crtez::Slika(format!("MP_OKVIR_{}", SLOVO[self.boja_okvira() as usize]), -10.0, -13.0, 548.0, 412.0, CELA));
            return self.nudi(o, p);
        }
        natpis(o, &ime, 20.0, 11.0, 24.0, CRV);
        if p.faza != Faza::Ishod {
            let t = format!("Vredi {}", bodova(p.bodova()));
            sredina(o, &t, (356.0, 11.0, 134.0, 26.0), 19.0, LJUB);
        }
        // ivica oko table zadatka
        o.push(Crtez::Boja([90, 40, 130], m.x - 2.0, m.y - 2.0, SIRINA * m.k + 4.0, VISINA * m.k + 4.0));
        if self.nad_ciljem() && z.cilj(o, &m) {
        } else {
            z.scena(o, &m);
        }
        match p.faza {
            Faza::Ishod => {
                let t = self.ishod(p);
                pasus_u(o, &t, (22.0, if self.mala() { 280.0 } else { 322.0 }, 340.0, if self.mala() { 60.0 } else { 27.0 }), 21.0, if p.zad().resio.is_some() { CRV } else { LJUB });
            }
            _ if self.mala() => {
                let ima = z.cilj(o, &CILJ);
                let x = if ima { 152.0 } else { 20.0 };
                let v = pasus(o, cilj, x, 274.0, 470.0 - x, 15.5, CRV);
                pasus_u(o, pravila, (x, 276.0 + v, 452.0 - x, 72.0 - v), 14.5, LJUB);
            }
            _ => {
                let ima = self.mini_zadatak() && z.cilj(o, &CILJ_K);
                sredina(o, cilj, (118.0, 322.0, if ima { 304.0 } else { 330.0 }, 26.0), if self.krupno { 20.0 } else { 17.5 }, LJUB)
            }
        }
        self.nudi(o, p);
    }
    fn nudi(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let Some(z) = &p.zadatak else { return };
        if p.faza == Faza::Nudi && self.prekid.is_none() {
            let rizik = p.rizik();
            prozorcic(o, (92.0, if rizik > 0 { 66.0 } else { 88.0 }, 318.0, if rizik > 0 { 194.0 } else { 172.0 }));
            if rizik > 0 {
                sredina(o, &format!("Ako pogrešiš, gubiš {}!", bodova(rizik)), (102.0, 71.0, 298.0, 26.0), 21.0, [200, 20, 20]);
            }
            sredina(o, &format!("{}, hoćeš li da pokušaš?", p.igraci[p.igra].ime), (102.0, 98.0, 298.0, 34.0), 26.0, CRV);
            let deo = z.delovi().map_or(String::new(), |(a, n)| format!("Ostalo je još {} u nizu. ", mnozina((n - a.len()) as i32, "tvrdnja", "tvrdnje", "tvrdnji")));
            let t = format!("{deo}Imaš {} za {} i {}. Nastavljaš tamo gde je stalo.", sat(p.vreme_kradje()), bodova(p.bodova()), klikera(p.u_igri()));
            pasus_u(o, &t, (112.0, 136.0, 280.0, 54.0), 19.0, LJUB);
            sredina(o, &format!("Odluči za {} s", p.ostalo.ceil().max(0.0)), (112.0, 190.0, 280.0, 20.0), 16.0, [120, 100, 140]);
        }
    }
    /// Tabla kviza sa klikerima. `postavlja`: vidi se i kliker u ruci (krstic), ili providan dok putuje.
    fn mreza(&self, o: &mut Vec<Crtez>, p: &Partija, postavlja: bool) {
        let m = &p.mreza;
        let (w, h, v) = celija(m.n);
        // deo slike table: odakle (x, y, sirina, visina u 518x390) i kuda
        let deo = |o: &mut Vec<Crtez>, (a, b, c, e): Polje, (x, y, w, h): Polje| {
            o.push(Crtez::Slika("MREZA".into(), x, y, w, h, [a / 518.0, b / 390.0, (a + c) / 518.0, (b + e) / 390.0]));
        };
        if m.n == 5 {
            deo(o, (50.0, 30.0, 420.0, 342.0), (50.0, 30.0, 420.0, 342.0));
        } else {
            // debljina linija prati velicinu polja; svaka se sklapa od pocetka, sredine i kraja jedne originalne
            let k = (h / 57.0).clamp(0.62, 1.0);
            let (t, d) = (9.0 * k, 22.0 * k);
            for i in 0..=m.n {
                let x = TABLA.0 + w * i as f32;
                let (gore, sredina, dole) = [(224.5, 224.2, 222.6), (297.9, 298.0, 293.0), (148.8, 149.1, 147.0)][i % 3];
                deo(o, (gore - 9.0, 31.0, 18.0, 17.0), (x - t, TABLA.1 - d, 2.0 * t, d - 4.0 * k));
                deo(o, (sredina - 9.0, 64.0, 18.0, 36.0), (x - t, TABLA.1 - 4.0 * k, 2.0 * t, TABLA.3 + 8.0 * k));
                deo(o, (dole - 9.0, 347.0, 18.0, 20.0), (x - t, TABLA.1 + TABLA.3 + 4.0 * k, 2.0 * t, d - 4.0 * k));
            }
            for i in 0..=m.n {
                let y = TABLA.1 + h * i as f32;
                let (levo, sredina, desno) = [(109.5, 110.0, 112.4), (166.2, 167.0, 169.1), (109.5, 221.1, 224.0)][i % 3];
                deo(o, (56.0, levo - 9.0, 22.0, 18.0), (TABLA.0 - d - 4.0 * k, y - t, d, 2.0 * t));
                deo(o, (92.0, sredina - 9.0, 48.0, 18.0), (TABLA.0 - 4.0 * k, y - t, TABLA.2 + 8.0 * k, 2.0 * t));
                deo(o, (440.0, desno - 9.0, 26.0, 18.0), (TABLA.0 + TABLA.2 + 4.0 * k, y - t, d, 2.0 * t));
            }
        }
        let slika = |o: &mut Vec<Crtez>, vrsta: &str, b: u8, (x, y): (f32, f32), z: f32| {
            o.push(Crtez::Slika(format!("{vrsta}_{}", SLOVO[b as usize]), x - (z - v) / 2.0, y - (z - v) / 2.0, z, z, CELA));
        };
        for (i, b) in m.p.iter().enumerate().filter(|(_, b)| **b > 0) {
            // poslednji kliker i niz koji je upravo bodovan zatrepere
            let zivo = p.poslednji == Some((i % m.n, i / m.n)) || p.poslednji_niz.contains(&i);
            slika(o, "KLIK", *b, mesto_klikera(m.n, i % m.n, i / m.n), if zivo { v * (1.0 + 0.13 * (self.t * 7.0).sin()) } else { v });
        }
        if !postavlja {
            return;
        }
        if p.faza == Faza::Providan {
            if let Some((x, y)) = p.providan {
                slika(o, "KRST", PROVIDAN, mesto_klikera(m.n, x, y), v);
            }
        } else if let Some((b, _)) = p.u_ruci() {
            let (x, y) = self.kursor;
            // dok igrac ne krene po tabli, krstic ceka levo gore, bas gde i u kvizu
            let na = if self.na_tabli && x < m.n && y < m.n { mesto_klikera(m.n, x, y) } else { (24.0, 68.0) };
            slika(o, "KRST", b, na, if self.na_tabli { v } else { 32.0 });
        }
    }
    fn postavlja(&self, o: &mut Vec<Crtez>, p: &Partija) {
        if let Some((b, n)) = p.u_ruci().filter(|_| p.faza == Faza::Postavlja) {
            sredina(o, &format!("{} postavlja {}", p.igraci[p.igra].ime, klikera(n)), (20.0, 5.0, 464.0, 24.0), 21.0, CRV);
            // klikeri koji cekaju svoj red
            for i in 1..n {
                o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[p.boja_u_ruci(i).unwrap_or(b) as usize]), 26.0, 84.0 + 32.0 * i as f32, 28.0, 28.0, CELA));
            }
        } else {
            sredina(o, "Niko nije rešio: providan kliker!", (20.0, 5.0, 464.0, 24.0), 21.0, CRV);
        }
        self.mreza(o, p, true);
    }
    fn kraj(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let red = p.poredak();
        let prvih = red.iter().filter(|r| r.0 == 1).count();
        let t = if p.sam() { format!("Osvojeno: {}!", bodova(p.igraci[0].bodovi)) } else if prvih > 1 { "Nerešeno!".into() } else { format!("Pobeda: {}!", p.igraci[red[0].1].ime) };
        naslov(o, &t, (20.0, 10.0, 464.0, 44.0), 34.0);
        for (i, t, w) in [(270.0, "Bodovi", 66.0), (336.0, "Od nizova", 58.0), (394.0, "Rešeno", 48.0), (442.0, "Ukradeno", 50.0)] {
            sredina(o, t, (i, 60.0, w, 18.0), 15.0, LJUB);
        }
        for (i, (m, g)) in red.iter().enumerate() {
            let (y, g) = (80.0 + 44.0 * i as f32, &p.igraci[*g]);
            sredina(o, &format!("{m}."), (22.0, y, 36.0, 38.0), 30.0, LJUB);
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[g.boja as usize]), 60.0, y + 2.0, 34.0, 34.0, CELA));
            sredina_levo(o, &g.ime, (102.0, y, 164.0, 38.0), 29.0);
            kucica(o, (272.0, y + 3.0, 62.0, 32.0), "Z");
            for (x, w) in [(338.0, 54.0), (396.0, 44.0), (444.0, 46.0)] {
                kucica(o, (x, y + 3.0, w, 32.0), "B");
            }
            sredina(o, &g.bodovi.to_string(), (270.0, y, 66.0, 38.0), 33.0, CRV);
            sredina(o, &g.od_nizova.to_string(), (336.0, y, 58.0, 38.0), 24.0, LJUB);
            sredina(o, &g.tacnih.to_string(), (394.0, y, 48.0, 38.0), 24.0, LJUB);
            sredina(o, &g.ukradenih.to_string(), (442.0, y, 50.0, 38.0), 24.0, LJUB);
        }
    }
}
fn sredina_levo(o: &mut Vec<Crtez>, t: &str, (x, y, w, h): Polje, v: f32) {
    let v = v.min(v * w / crate::ploca::sirina(t, v).max(0.01));
    natpis(o, t, x, y + h / 2.0 - v * 0.65, v, [40, 20, 60]);
}
/// Rucno povucena linija resetke; tri razlicite se smenjuju.
fn linija(o: &mut Vec<Crtez>, vodoravno: bool, i: usize, x: f32, y: f32, duz: f32) {
    let (d, t) = (duz, 24.0);
    if vodoravno {
        o.push(Crtez::Slika(format!("MP_LH{}", i % 3), x, y - t / 2.0, d, t, CELA));
    } else {
        o.push(Crtez::Slika(format!("MP_LV{}", i % 3), x - t / 2.0, y, t, d, CELA));
    }
}
