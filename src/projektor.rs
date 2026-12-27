//! Snimak se dekoduje u svojoj niti, nekoliko kadrova unapred, pa crtanje nikad ne ceka na njega.
use crate::boje::Boje;
use crate::disk::{Film, Izvori};
use crate::video_kodek::Kadar;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::{Arc, OnceLock};

/// Koliko gotovih kadrova ceka na red.
const ZALIHA: usize = 6;

/// Sta se radi sa svakim kadrom pre prikaza.
#[derive(Clone, Copy)]
pub struct Obrada {
    pub boje: Boje,
    /// posvetljavanje i zasicenje, da maska starog televizora ne potamni sliku
    pub svetlo: f32,
    pub zasicenje: f32,
}
impl Obrada {
    pub fn kadar(&self, k: &mut Kadar) {
        self.boje.kadar(&mut k.p, k.w, k.h);
        let tabela = |sredina: f32, puta: f32, naj: f32| -> [u8; 256] { std::array::from_fn(|i| ((i as f32 - sredina) * puta + sredina + 0.5).clamp(16.0, naj) as u8) };
        if self.svetlo != 1.0 {
            let t = tabela(16.0, self.svetlo, 235.0);
            k.p[0].iter_mut().for_each(|v| *v = t[*v as usize]);
        }
        if self.svetlo * self.zasicenje != 1.0 {
            let t = tabela(128.0, self.svetlo * self.zasicenje, 240.0);
            k.p[1..].iter_mut().flatten().for_each(|v| *v = t[*v as usize]);
        }
    }
}

pub struct Projektor {
    prima: Receiver<(usize, Kadar)>,
    /// kadar koji je stigao pre vremena
    sledeci: Option<(usize, Kadar)>,
    treba: Arc<AtomicUsize>,
    /// kadrova u sekundi i ukupno; poznato tek kad se snimak otvori
    mere: Arc<OnceLock<(f32, usize)>>,
    u_redu: Arc<AtomicUsize>,
}
#[derive(Debug, PartialEq)]
pub enum Stanje {
    /// jos nema novog kadra
    Ceka,
    Kraj,
}
/// Dok je ovo tacno, ostale niti treba da puste dekoder da stigne.
pub type Gladan = Arc<AtomicBool>;
struct Sit(Gladan);
impl Drop for Sit {
    fn drop(&mut self) {
        self.0.store(false, Relaxed);
    }
}

impl Projektor {
    pub fn pusti(iz: Arc<Izvori>, ime: String, grafika: u8, o: Obrada, gladan: Gladan) -> Projektor {
        Self::iz_filma(move || iz.film(&ime, grafika), o, gladan)
    }
    fn iz_filma(otvori: impl FnOnce() -> Option<Film> + Send + 'static, o: Obrada, gladan: Gladan) -> Projektor {
        let (salje, prima) = sync_channel(ZALIHA);
        let (treba, mere, u_redu) = (Arc::new(AtomicUsize::new(0)), Arc::new(OnceLock::new()), Arc::new(AtomicUsize::new(0)));
        let (t, m, r) = (treba.clone(), mere.clone(), u_redu.clone());
        std::thread::spawn(move || {
            let gladan = Sit(gladan);
            gladan.0.store(true, Relaxed);
            let Some(mut f) = otvori() else { return };
            let (_, _, fps, ukupno) = f.mere();
            _ = m.set((fps, ukupno));
            let mut poslat = 0;
            for n in 1..=ukupno {
                gladan.0.store(r.load(Relaxed) < ZALIHA / 2, Relaxed);
                let Some(k) = f.sledeci() else { return };
                // kad se kasni, kadar se dekoduje jer sledeci zavisi od njega, ali se samo svaki treci sprema za prikaz
                if n < t.load(Relaxed) && n < ukupno && n - poslat < 3 {
                    continue;
                }
                let mut k = k.clone();
                o.kadar(&mut k);
                r.fetch_add(1, Relaxed);
                if salje.send((n, k)).is_err() {
                    return; // snimak je u medjuvremenu zaustavljen
                }
                poslat = n;
            }
        });
        Projektor { prima, sledeci: None, treba, mere, u_redu }
    }
    /// Najnoviji kadar koji je na redu posle `proslo` sekundi.
    pub fn kadar(&mut self, proslo: f64) -> Result<Kadar, Stanje> {
        let treba = self.mere.get().map_or(1, |(fps, n)| ((proslo.max(0.0) * *fps as f64) as usize + 1).min(*n));
        self.treba.store(treba, Relaxed);
        let mut novi = None;
        loop {
            if self.sledeci.is_none() {
                match self.prima.try_recv() {
                    Ok(k) => {
                        self.u_redu.fetch_sub(1, Relaxed);
                        self.sledeci = Some(k);
                    }
                    Err(TryRecvError::Disconnected) if novi.is_none() => return Err(Stanje::Kraj),
                    Err(_) => break,
                }
            }
            if self.sledeci.as_ref().is_some_and(|k| k.0 > treba) {
                break;
            }
            novi = self.sledeci.take().map(|k| k.1);
        }
        novi.ok_or(Stanje::Ceka)
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use crate::video_kodek::{zaglavlje, Stanje as Koder, Video};
    use std::time::Duration;
    const NISTA: fn() -> Obrada = || Obrada { boje: Boje::za(0, 0, 0, 0), svetlo: 1.0, zasicenje: 1.0 };
    fn film(n: usize) -> Option<Film> {
        let (mut k, mut d) = (Koder::new(32, 32, 4.0), zaglavlje(32, 32, 10, 4.0, n));
        for i in 0..n {
            let mut s = Kadar::new(32, 32);
            s.p[0].fill(30 + i as u8 * 10);
            let b = k.kodiraj(&s);
            d.extend((b.len() as u32).to_le_bytes());
            d.extend(b);
        }
        Video::otvori(d).map(Film::Klv)
    }
    fn cekaj(p: &mut Projektor, t: f64) -> Kadar {
        for _ in 0..2000 {
            if let Ok(k) = p.kadar(t) {
                return k;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("kadar nije stigao");
    }
    #[test]
    fn kadrovi_idu_po_vremenu_i_ne_pre_reda() {
        let g = Gladan::default();
        let mut p = Projektor::iz_filma(|| film(12), NISTA(), g.clone());
        let svetlo = |k: Kadar| k.p[0][0] as i32;
        assert!((svetlo(cekaj(&mut p, 0.0)) - 30).abs() < 4);
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(p.kadar(0.05).err(), Some(Stanje::Ceka), "drugi kadar je stigao pre vremena");
        assert!((svetlo(cekaj(&mut p, 0.21)) - 50).abs() < 14);
        // kad se mnogo zakasni, na kraju se ipak vidi poslednji kadar
        let mut z = 0;
        for _ in 0..500 {
            match p.kadar(9.0) {
                Ok(k) => z = svetlo(k),
                Err(Stanje::Kraj) => break,
                Err(_) => std::thread::sleep(Duration::from_millis(1)),
            }
        }
        assert!((z - 140).abs() < 6, "{z}");
        assert!(!g.load(Relaxed), "posle kraja niko ne ceka na dekoder");
    }
    #[test]
    fn snimak_koga_nema_i_prekinut_snimak() {
        let mut p = Projektor::iz_filma(|| None, NISTA(), Gladan::default());
        std::thread::sleep(Duration::from_millis(30));
        assert_eq!(p.kadar(0.0).err(), Some(Stanje::Kraj));
        let g = Gladan::default();
        drop(Projektor::iz_filma(|| film(12), NISTA(), g.clone()));
        std::thread::sleep(Duration::from_millis(60));
        assert!(!g.load(Relaxed));
    }
}
