//! Ekran igre za jednog do pet igraca: meni, polja sa brojevima, zadatak, kradja, tabla sa klikerima i kraj.
//! Sva pravila su u partija.rs; odavde partiji idu samo poruke. Koordinate su u sredisnjem panelu.
use crate::igra::{Crtez, Dogadjaj, Katalog, Taster};
use crate::igraonica::{crtaj_listu, crtaj_upis, kucaj, Mera, DESNO, LEVO};
use crate::liste::{sredi_ime, Liste, Upis};
use crate::partija::*;
use crate::ploca::*;
use crate::pravila::{Pitanje, PROVIDAN};
use crate::zadatak::{SIRINA, VISINA};

/// Slova u imenima slika klikera, po broju boje.
const SLOVO: [&str; 7] = ["T", "R", "G", "B", "Y", "M", "T"];
const VELIKA: Mesto = Mesto { x: 17.0, y: 42.0, k: 0.915, suf: "" };
const MALA: Mesto = Mesto { x: 15.0, y: 42.0, k: 0.76, suf: "" };
const CILJ: Mesto = Mesto { x: 17.0, y: 277.0, k: 0.235, suf: "@4" };
/// polje u kome stoje brojevi zadataka, i kvadrat table sa klikerima
const BROJEVI: Polje = (18.0, 46.0, 466.0, 290.0);
const TABLA: Polje = (100.0, 40.0, 304.0, 304.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Akcija {
    Boja(usize),
    Ime(usize),
    Ukloni(usize),
    Dodaj,
    Duzina(usize),
    Lista,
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
}
impl Default for Drustvo {
    fn default() -> Self {
        Drustvo {
            igraci: vec![(String::new(), 1), (String::new(), 2)], duzina: 5, daljinski: false, fokus: None, meni_fokus: None, izbor_polje: None, dugme_fokus: 0, p: None, prekid: None, javlja: vec![], zatvori: false, dan: 0, nad: (-1.0, -1.0), t: 0.0, ms: 0.0,
            gleda: 0.0, tabla: false, kursor: (2, 2), upis: None, lista: None, uzvika: 0,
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
impl Drustvo {
    fn kljuc(&self) -> String {
        format!("solo{}", self.duzina)
    }
    fn ucitaj(&mut self, l: &Liste) {
        if !l.drustvo.is_empty() {
            self.igraci = l.drustvo.clone();
            self.duzina = l.duzina.clamp(1, DUZINA);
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
        self.javlja.push(Dogadjaj::StaniNajavu);
        (self.p, self.prekid, self.upis, self.lista, self.gleda, self.tabla) = (None, None, None, None, 0.0, false);
        if self.daljinski {
            self.meni_fokus = self.dugmad_menija().iter().position(|q| q.a == Akcija::Pocni);
        }
        self.zatvori = sta == Prekid::Izlaz;
    }
    fn pocni(&mut self, l: &mut Liste, kat: &Katalog, pitanja: &[Pitanje], seme: u64) {
        self.igraci.iter_mut().for_each(|i| i.0 = sredi_ime(&i.0));
        (l.drustvo, l.duzina) = (self.igraci.clone(), self.duzina);
        self.javlja.push(Dogadjaj::Liste);
        let ekipa: Vec<(String, u8)> = self.igraci.iter().enumerate().map(|(i, x)| (if x.0.is_empty() { format!("Igrač {}", i + 1) } else { x.0.clone() }, x.1)).collect();
        let p = Partija::nova(&ekipa, self.duzina, seme, kat, pitanja);
        self.kursor = (p.mreza.n / 2, p.mreza.n / 2);
        (self.p, self.fokus, self.gleda, self.tabla) = (Some(p), None, 0.0, false);
    }
    /// Salje poruku u ime igraca koji je na potezu i prenosi sta je partija javila.
    fn posalji(&mut self, m: Poruka) -> bool {
        let Some(p) = &mut self.p else { return false };
        let (pre, ko) = (p.faza, p.igra);
        let da = p.primi(ko, &m);
        for j in std::mem::take(&mut p.javlja) {
            let uzvik = |vrsta: &str, od: usize, n: &mut usize| {
                *n += 1;
                Dogadjaj::Najava(format!("KF_{vrsta}_{}", *n * 5 % od + 1))
            };
            self.javlja.push(match j {
                Javlja::Zvuk(n) => Dogadjaj::Efekat(n),
                Javlja::Govor(s) => Dogadjaj::Najava(s),
                Javlja::StaniGovor => Dogadjaj::StaniNajavu,
                Javlja::Tacno => uzvik("DA", 7, &mut self.uzvika),
                Javlja::Netacno => uzvik("NE", 4, &mut self.uzvika),
                Javlja::Niz(_) | Javlja::Kraj => Dogadjaj::Efekat(14),
            });
        }
        if p.faza != pre {
            self.tabla = false;
            self.dugme_fokus = 0;
            if p.faza == Faza::Izbor && self.daljinski {
                self.izbor_polje = p.polja.iter().position(|z| !z.otvoreno);
            }
            // ko je upravo stavio poslednji kliker, treba i da vidi sta je dobio
            if matches!(pre, Faza::Postavlja | Faza::Ishod) && matches!(p.faza, Faza::Izbor | Faza::Kraj) {
                self.gleda = 1.8;
            }
        }
        da
    }
    pub fn napred(&mut self, dt: f32, l: &Liste) {
        self.t += dt;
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
            Faza::Zadatak if self.mala() => vec![d((419.0, 240.0, 76.0, 26.0), "Odustani", "NAR", Akcija::Odustani)],
            Faza::Zadatak => vec![d((17.0, 322.0, 92.0, 26.0), "Odustani", "NAR", Akcija::Odustani)],
            Faza::Nudi => vec![d((122.0, 214.0, 120.0, 32.0), "Pokušavam", "ZEL", Akcija::Pokusaj), d((260.0, 214.0, 120.0, 32.0), "Preskačem", "NAR", Akcija::Preskoci)],
            Faza::Ishod => vec![d((374.0, 322.0, 92.0, 28.0), "Dalje", "ZEL", Akcija::Dalje)],
            Faza::Postavlja => vec![],
            Faza::Kraj => vec![d((118.0, 314.0, 122.0, 30.0), "Nova partija", "ZEL", Akcija::Nova), d((262.0, 314.0, 122.0, 30.0), "Nazad u kviz", "PLA", Akcija::Napusti)],
        }
    }
    fn dugmad_menija(&self) -> Vec<Dugme> {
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
            o.push(d((300.0 + 38.0 * a as f32, 78.0 + 30.0 * b as f32, 34.0, 26.0), n.to_string(), if n == self.duzina { "ZUT" } else { "PLA" }, Akcija::Duzina(n)));
        }
        o.push(d((318.0, 178.0, 150.0, 38.0), "Počni igru", "ZEL", Akcija::Pocni));
        if self.igraci.len() == 1 {
            o.push(d((58.0, 126.0, 186.0, 26.0), "Najbolji rezultati", "ZUT", Akcija::Lista));
        }
        o
    }
    fn mala(&self) -> bool {
        self.p.as_ref().is_some_and(|p| matches!(p.zad().vrsta, Vrsta::Mini(_)))
    }
    fn mesto(&self) -> Mesto {
        if self.mala() { MALA } else { VELIKA }
    }
    fn u_zadatku(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        let m = self.mesto();
        let (a, b) = ((x - m.x) / m.k, (y - m.y) / m.k);
        ((0.0..SIRINA).contains(&a) && (0.0..VISINA).contains(&b)).then_some((a, b))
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
        let w = TABLA.2 / p.mreza.n as f32;
        u(TABLA, x, y).then(|| (((x - TABLA.0) / w) as usize, ((y - TABLA.1) / w) as usize)).filter(|(a, b)| p.mreza.p[b * p.mreza.n + a] == 0)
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
        if let Some(c) = self.celija_na(x, y) {
            self.kursor = c;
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
            self.posalji(Poruka::Stavi(a, b));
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
            Akcija::Lista => self.lista = Some(None),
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
                return;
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
                self.kursor = match t {
                    Taster::Levo => ((x + n - 1) % n, y),
                    Taster::Desno => ((x + 1) % n, y),
                    Taster::Gore => (x, (y + n - 1) % n),
                    Taster::Dole => (x, (y + 1) % n),
                    Taster::Potvrda | Taster::Razmak => {
                        if !self.posalji(Poruka::Stavi(x, y)) {
                            self.javlja.push(Dogadjaj::Efekat(8));
                        }
                        return;
                    }
                    _ => return,
                };
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ slika

    fn nad_ciljem(&self) -> bool {
        self.mala() && u((CILJ.x, CILJ.y, SIRINA * CILJ.k, VISINA * CILJ.k), self.nad.0, self.nad.1)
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
        let (naslov, podnaslov) = match &self.p {
            None => ("Igraj u društvu".to_string(), "Od jednog do pet igrača, svako u svojoj boji".to_string()),
            Some(p) if p.faza == Faza::Kraj => ("Kraj partije".into(), String::new()),
            Some(p) => {
                let n = p.polja.len();
                (format!("Zadatak {} od {n}", (p.otvorenih() + (p.faza == Faza::Izbor || p.faza == Faza::Redosled) as usize).min(n)), String::new())
            }
        };
        let np = if siroko { (440.0 + dx, 12.0, 480.0, 46.0) } else { (236.0, 34.0, 450.0, 52.0) };
        for (s, b) in [(2.0, [0, 60, 40]), (0.0, [255, 246, 90])] {
            sredina(&mut o, &naslov, (np.0 + s, np.1 + s - if podnaslov.is_empty() { 0.0 } else { 9.0 }, np.2, np.3), if podnaslov.is_empty() { 42.0 } else { 34.0 }, b);
            if !podnaslov.is_empty() {
                sredina(&mut o, &podnaslov, (np.0 + s * 0.6, np.1 + np.3 * 0.72 + s * 0.6, np.2, 22.0), 17.0, if s > 0.0 { b } else { [255, 255, 255] });
            }
        }
        // u meniju semafori vec stoje sa imenima, da se vidi kako ce izgledati
        let red: Vec<(String, u8, i32)> = match &self.p {
            Some(p) => p.igraci.iter().map(|i| (i.ime.clone(), i.boja, i.bodovi)).collect(),
            None => self.igraci.iter().enumerate().map(|(i, x)| (if x.0.is_empty() { format!("Igrač {}", i + 1) } else { x.0.clone() }, x.1, 0)).collect(),
        };
        let n = red.len();
        let na_potezu = self.p.as_ref().filter(|p| p.faza != Faza::Kraj).map(|p| p.igra);
        for (i, (ime, boja, bod)) in red.iter().enumerate() {
            let (x, y, k) = if dugo && n > 3 {
                (if i == 4 { 206.0 } else { 90.0 + 232.0 * (i % 2) as f32 }, 92.0 + 118.0 * (i / 2) as f32, 1.15)
            } else if dugo {
                (315.0 - 95.0 * 1.25, 84.0 + 126.0 * i as f32, 1.25)
            } else if siroko {
                if n <= 3 {
                    (212.0 - 95.0 * 1.25, 84.0 + 126.0 * i as f32, 1.25)
                } else {
                    (if i == 4 { 117.0 } else { 14.0 + 202.0 * (i % 2) as f32 }, 104.0 + 112.0 * (i / 2) as f32, 1.02)
                }
            } else {
                let k = [1.0, 1.0, 1.0, 0.79, 0.63][n - 1];
                (105.0 - 95.0 * k, 152.0 + 105.0 * k * i as f32, k)
            };
            if na_potezu == Some(i) {
                let z = 3.0 + 3.0 * (self.t * 4.0).sin().abs();
                sl(&mut o, "MP_SJAJ".into(), x - (8.0 + z) * k, y - (8.0 + z) * k, (206.0 + 2.0 * z) * k, (118.0 + 2.0 * z) * k);
            }
            sl(&mut o, format!("MP_SEM_{}", SLOVO[*boja as usize]), x, y, 190.0 * k, 102.0 * k);
            sredina(&mut o, ime, (x + 34.0 * k, y + 4.0 * k, 118.0 * k, 19.0 * k), 17.5 * k, [40, 20, 60]);
            for (j, c) in [100, 10, 1].into_iter().enumerate() {
                let c = ((*bod).clamp(0, 999) / c % 10) as f32;
                o.push(Crtez::Slika("CIFRE".into(), x + (41.0 + 36.0 * j as f32) * k, y + 35.0 * k, 36.0 * k, 40.0 * k, [c / 10.0, 0.04, (c + 1.0) / 10.0, 0.96]));
            }
        }
        // sat sa klikerima koji se tope
        let (x, y, k) = if siroko { (if dugo { 315.0 } else { 212.0 } - 77.0, 440.0, 1.0) } else { (105.0 - 77.0 * 0.76, 478.0, 0.76) };
        sl(&mut o, "MP_SAT".into(), x, y, 154.0 * k, 158.0 * k);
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
                sl(&mut o, format!("KLIK_{}", if i < ima { SLOVO[boje[i % boje.len()] as usize] } else { "T" }), cx - r * k / 2.0, cy - r * k / 2.0, r * k, r * k);
            }
        }
        o
    }
    /// Poruka u traci ispod table.
    fn poruka(&self) -> String {
        let Some(p) = &self.p else { return "Klikni kliker da promeniš boju".into() };
        let ime = &p.igraci[p.igra].ime;
        if self.gleda > 0.0 {
            return if p.poslednji.is_some_and(|(x, y)| p.mreza.p[y * p.mreza.n + x] == PROVIDAN) { "Providan kliker smeta svima!".into() } else { "Klikni za nastavak".into() };
        }
        match p.faza {
            Faza::Redosled => "Redosled je izvučen".into(),
            Faza::Izbor => format!("{ime} bira broj"),
            Faza::Najava => format!("{ime}, spremi se!"),
            Faza::Zadatak if p.cita > 0.0 => "Slušaj pitanje".into(),
            Faza::Zadatak => p.zadatak.as_ref().map(|z| z.poruka()).filter(|t| !t.is_empty() && t.chars().count() < 40).unwrap_or(format!("{ime} rešava")),
            Faza::Nudi => format!("{ime} odlučuje"),
            Faza::Ishod => if p.zad().resio.is_some() { "Tačno!" } else { "Rešenje niko nije našao" }.into(),
            Faza::Postavlja => "Klikni polje ili koristi strelice".into(),
            Faza::Kraj => "Čestitamo!".into(),
        }
    }
    /// Sredisnji panel sa okvirom u boji igraca.
    pub fn panel(&self, l: &Liste) -> Vec<Crtez> {
        let mut o = vec![Crtez::Slika(format!("MP_PLOCA_{}", SLOVO[self.boja_okvira() as usize]), -10.0, -13.0, 548.0, 412.0, CELA)];
        sredina(&mut o, &self.poruka(), (108.0, 401.0, 356.0, 34.0), 21.0, LJUB);
        match &self.p {
            None => self.meni(&mut o),
            Some(p) if self.gleda > 0.0 => {
                sredina(&mut o, "Klikeri na tabli", (20.0, 9.0, 464.0, 26.0), 24.0, CRV);
                self.mreza(&mut o, p, false);
            }
            Some(p) => match p.faza {
                Faza::Redosled => self.redosled(&mut o, p),
                Faza::Izbor if self.tabla => {
                    natpis(&mut o, "Klikeri na tabli", 100.0, 11.0, 24.0, CRV);
                    self.mreza(&mut o, p, false);
                }
                Faza::Izbor => self.brojevi(&mut o, p),
                Faza::Najava => self.najava(&mut o, p),
                Faza::Zadatak | Faza::Ishod | Faza::Nudi => self.zadatak(&mut o, p),
                Faza::Postavlja => self.postavlja(&mut o, p),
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
    fn meni(&self, o: &mut Vec<Crtez>) {
        natpis(o, "Igrači", 58.0, 14.0, 27.0, CRV);
        sredina(o, "Zadataka po igraču", (296.0, 40.0, 196.0, 30.0), 22.0, CRV);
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
        sredina(o, &format!("Ukupno: {}", mnozina(n as i32, "zadatak", "zadatka", "zadataka")), (296.0, 142.0, 196.0, 26.0), 20.0, LJUB);
        let t = if self.igraci.len() == 1 {
            "Kad igraš sam, skupljaš klikere svih boja. Tri ista u nizu vrede 3 boda, četiri 5, a pet 7. Što pre rešiš zadatak, više ti klikera ostaje. Najbolji rezultati se pamte posebno za svaku dužinu igre."
        } else {
            "Iza svakog broja je pitanje ili mini igra. Dok razmišljaš, klikeri se tope! Ako pogrešiš, sledeći igrač može da pokuša za upola manje vremena. Osvojene klikere stavljaš na tablu: tri u nizu vrede 3 boda, četiri 5, a pet 7. Tuđi klikeri prekidaju niz. Pobeđuje ko skupi najviše bodova."
        };
        pasus_u(o, t, (26.0, 232.0, 440.0, 112.0), 19.0, LJUB);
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
    fn broj(o: &mut Vec<Crtez>, n: usize, (x, y, w, h): Polje, svetlo: bool) {
        let t = n.to_string();
        let v = h.min(w * if t.len() > 1 { 0.95 } else { 1.2 });
        let sir = v * 0.5;
        let x0 = x + (w - sir * t.len() as f32) / 2.0;
        for (i, c) in t.chars().enumerate() {
            let z = 155.0 / 236.0 * v; // odnos strana slike cifre
            o.push(Crtez::Slika(format!("MP_{}{c}", if svetlo { "S" } else { "C" }), x0 + sir * (i as f32 + 0.5) - z / 2.0, y + (h - v) / 2.0, z, v, CELA));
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
                Self::broj(o, i + 1, (q.0, q.1 + q.3 * 0.04, q.2, q.3 * 0.92), nad == Some(i) || fokus);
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
        naslov(o, &ime, (64.0, 34.0, 374.0, 40.0), 32.0);
        let k = p.boja_klikera();
        let v = 30.0;
        let sir = 34.0 * k.len() as f32;
        for (i, b) in k.iter().enumerate() {
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[*b as usize]), 251.0 - sir / 2.0 + 34.0 * i as f32 + 2.0, 80.0, v, v, CELA));
        }
        sredina(o, &format!("Vredi {} i {}, vreme {}", bodova(p.bodova()), klikera(k.len()), sat(p.zad().vreme)), (64.0, 114.0, 374.0, 28.0), 22.0, LJUB);
        sredina(o, cilj, (64.0, 144.0, 374.0, 28.0), 21.0, CRV);
        pasus_u(o, pravila, (74.0, 178.0, 356.0, 124.0), 20.0, LJUB);
    }
    fn zadatak(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let Some(z) = &p.zadatak else { return };
        let (ime, cilj, pravila) = p.opis();
        let m = self.mesto();
        natpis(o, &ime, 20.0, 11.0, 24.0, CRV);
        if p.faza != Faza::Ishod {
            let t = format!("Vredi {}", bodova(p.bodova()));
            sredina(o, &t, (356.0, 11.0, 134.0, 26.0), 19.0, LJUB);
        }
        // ivica oko table zadatka
        o.push(Crtez::Boja([90, 40, 130], m.x - 2.0, m.y - 2.0, SIRINA * m.k + 4.0, VISINA * m.k + 4.0));
        if self.mala() && self.nad_ciljem() && z.cilj(o, &m) {
        } else {
            z.scena(o, &m);
        }
        match p.faza {
            Faza::Ishod => {
                let t = match p.zad().resio {
                    Some(i) if z.delovi().is_none() => format!("{} dobija {} i {}!", p.igraci[i].ime, bodova(p.bodova()), klikera(p.u_ruci().map_or(0, |r| r.1))),
                    Some(i) => format!("{}: niz je završen do kraja!", p.igraci[i].ime),
                    None if p.u_ruci().is_some() => "Niz je prekinut. Pogođeno se računa.".into(),
                    None => "Niko nije rešio, na tablu ide providan kliker.".into(),
                };
                pasus_u(o, &t, (22.0, if self.mala() { 280.0 } else { 322.0 }, 340.0, if self.mala() { 60.0 } else { 27.0 }), 21.0, if p.zad().resio.is_some() { CRV } else { LJUB });
            }
            _ if self.mala() => {
                let ima = z.cilj(o, &CILJ);
                let x = if ima { 152.0 } else { 20.0 };
                let v = pasus(o, cilj, x, 274.0, 470.0 - x, 15.5, CRV);
                pasus_u(o, pravila, (x, 276.0 + v, 452.0 - x, 72.0 - v), 14.5, LJUB);
            }
            _ => sredina(o, cilj, (118.0, 322.0, 330.0, 26.0), 17.5, LJUB),
        }
        if p.faza == Faza::Nudi && self.prekid.is_none() {
            prozorcic(o, (92.0, 88.0, 318.0, 172.0));
            sredina(o, &format!("{}, hoćeš li da pokušaš?", p.igraci[p.igra].ime), (102.0, 98.0, 298.0, 34.0), 26.0, CRV);
            let deo = z.delovi().map_or(String::new(), |(a, n)| format!("Ostalo je još {} u nizu. ", mnozina((n - a.len()) as i32, "tvrdnja", "tvrdnje", "tvrdnji")));
            let t = format!("{deo}Imaš {} za {} i {}. Nastavljaš tamo gde je stalo.", sat(p.vreme_kradje()), bodova(p.bodova()), klikera(p.u_igri()));
            pasus_u(o, &t, (112.0, 136.0, 280.0, 54.0), 19.0, LJUB);
            sredina(o, &format!("Odluči za {} s", p.ostalo.ceil().max(0.0)), (112.0, 190.0, 280.0, 20.0), 16.0, [120, 100, 140]);
        }
    }
    fn mreza(&self, o: &mut Vec<Crtez>, p: &Partija, postavlja: bool) {
        let m = &p.mreza;
        let w = TABLA.2 / m.n as f32;
        for i in 0..=m.n {
            linija(o, true, i, TABLA.0 - 5.0, TABLA.1 + w * i as f32, TABLA.2 + 10.0);
            linija(o, false, i, TABLA.0 + w * i as f32, TABLA.1 - 5.0, TABLA.3 + 10.0);
        }
        let v = (w * 0.86).min(50.0);
        let stavi = |o: &mut Vec<Crtez>, x: usize, y: usize, b: u8, v: f32| {
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[b as usize]), TABLA.0 + w * x as f32 + (w - v) / 2.0, TABLA.1 + w * y as f32 + (w - v) / 2.0, v, v, CELA));
        };
        for (i, b) in m.p.iter().enumerate().filter(|(_, b)| **b > 0) {
            // poslednji kliker i niz koji je upravo bodovan zatrepere
            let zivo = p.poslednji == Some((i % m.n, i / m.n)) || p.poslednji_niz.contains(&i);
            stavi(o, i % m.n, i / m.n, *b, if zivo { v * (1.0 + 0.13 * (self.t * 7.0).sin()) } else { v });
        }
        if let (true, Some((b, _))) = (postavlja, p.u_ruci()) {
            let (x, y) = self.kursor;
            if x < m.n && y < m.n {
                let q = (TABLA.0 + w * x as f32 + 1.5, TABLA.1 + w * y as f32 + 1.5, w - 3.0, w - 3.0);
                let slobodno = m.p[y * m.n + x] == 0;
                Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" }.okvir(o, if slobodno { [255, 120, 0] } else { [150, 150, 150] }, q, 2.0);
                if slobodno {
                    stavi(o, x, y, b, v * 0.72);
                }
            }
        }
    }
    fn postavlja(&self, o: &mut Vec<Crtez>, p: &Partija) {
        let Some((b, n)) = p.u_ruci() else { return };
        sredina(o, &format!("{} postavlja {}", p.igraci[p.igra].ime, klikera(n)), (20.0, 8.0, 464.0, 27.0), 25.0, CRV);
        for i in 0..n {
            let v = if i == 0 { 44.0 } else { 30.0 };
            // u igri za jednog svaki sledeci kliker moze da bude druge boje
            o.push(Crtez::Slika(format!("KLIK_{}", SLOVO[p.boja_u_ruci(i).unwrap_or(b) as usize]), 50.0 - v / 2.0, 62.0 + if i == 0 { 0.0 } else { 16.0 + 36.0 * i as f32 }, v, v, CELA));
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
