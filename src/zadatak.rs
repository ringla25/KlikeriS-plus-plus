//! Ono sto svaka mini igra ume. Zadatak ne zna ni za ekran ni za zvuk ni za igraca: prima klik na svojoj tabli
//! od 525x300 i kaze sta se desilo, pa isti zadatak moze da stoji u meniju, iza broja u igri vise igraca ili preko mreze.
use crate::igra::{Crtez, Taster};
use crate::komande::{Komande, K};
use crate::ploca::Mesto;

pub const SIRINA: f32 = 525.0;
pub const VISINA: f32 = 300.0;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ishod {
    Nista,
    Potez,
    NeMoze,
    Izbor,
    Reseno,
    /// zadatak je gotov, ali nije uspesno resen
    Propalo,
    Zatvori,
    /// lista ili rekord su promenjeni i treba ih sacuvati
    Sacuvaj,
}
pub trait Zadatak {
    fn klik(&mut self, x: f32, y: f32) -> Ishod;
    fn mis(&mut self, _x: f32, _y: f32) {}
    /// Da li na tom mestu ima nesto za klik.
    fn moze(&self, x: f32, y: f32) -> bool;
    fn taster(&mut self, _t: Taster) -> Ishod {
        Ishod::Nista
    }
    /// Sta strelice i OK na daljinskom sada rade; Nazad dodaje okruzenje.
    fn komande(&self) -> Komande {
        vec![(K::Strelice, "biraj"), (K::Ok, "potvrdi")]
    }
    /// Odgovor se kuca, pa na telefonu treba tastatura.
    fn trazi_tekst(&self) -> bool {
        false
    }
    fn napred(&mut self, _dt: f32) -> Ishod {
        Ishod::Nista
    }
    /// Zvuk poslednjeg dogadjaja; 0 je tisina.
    fn zvuk(&self) -> u8 {
        0
    }
    fn poruka(&self) -> String {
        String::new()
    }
    fn reseno(&self) -> bool;
    /// Potezi, bodovi ili sekunde, zavisno od igre.
    fn rezultat(&self) -> u32;
    /// Posle greske ili isteka vremena zadatak preuzima sledeci igrac, tamo gde je stao.
    fn nastavi(&mut self) {}
    /// Svi su pokusali: sada sme da se vidi resenje.
    fn otkrij(&mut self) {}
    /// Vreme je isteklo na sredini zadatka.
    fn istek(&mut self) {}
    /// Za zadatke koji se placaju deo po deo: sta je do sada pogodjeno i koliko delova ima.
    fn delovi(&self) -> Option<(&[bool], usize)> {
        None
    }
    /// Snimak citanja pitanja i koliko traje; sat krece tek posle njega.
    fn govor(&self) -> Option<(String, f32)> {
        None
    }
    fn scena(&self, o: &mut Vec<Crtez>, m: &Mesto);
    /// Sta je bilo tacno, kad to na samoj tabli nema gde da pise.
    fn tacno_je(&self) -> Option<String> {
        None
    }
    /// Zadaci iz kviza stoje na svojoj originalnoj tabli, preko celog panela od 518x390 i trake ispod njega.
    fn puna(&self) -> bool {
        false
    }
    /// Najmanji moguci broj poteza za ovaj raspored, ako se zna.
    fn najmanje(&self) -> Option<u32> {
        None
    }
    /// Crta kako treba da izgleda reseno; false ako zadatak nema sliku cilja.
    fn cilj(&self, _o: &mut Vec<Crtez>, _m: &Mesto) -> bool {
        false
    }
}

/// Brojevi zvukova: do 10 su iz Klikera, ostalo je novo.
pub mod zvuk {
    pub const DIGNI: u8 = 20;
    pub const SPUSTI: u8 = 21;
    pub const PLOCICA: u8 = 22;
    pub const KUGLICA: u8 = 23;
    pub const TACNO: u8 = 29;
    pub const NETACNO: u8 = 30;
    /// sest tonova za "Ponovi niz"
    pub const TON: u8 = 31;
}
