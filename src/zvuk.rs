//! Mikser: voditelj, citanje pitanja i do osam efekata odjednom.
use crate::sdl::Izvor;
use klikeri::audio_kodek;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type Uzorci = Arc<Vec<i16>>;
struct Glas {
    u: Uzorci,
    p: usize,
    /// jacina koja se kod zaustavljanja brzo spusti na nulu, da ne pukne
    j: f32,
    gasi: bool,
}
impl Glas {
    fn novi(u: Uzorci) -> Self {
        Glas { u, p: 0, j: 1.0, gasi: false }
    }
}
#[derive(Default)]
struct Stanje {
    glasovi: Vec<(Kanal, Glas)>,
    /// redni broj poslednjeg zahteva po kanalu: zakasneli ucitani zvuk se odbacuje
    zahtev: [u64; 3],
    /// dok traje mini igra, voditelj i pitanje stoje na mestu
    pauza: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Kanal {
    Voditelj,
    Pitanje,
    /// uputstva mini igara i novih dugmica; cuju se i dok glavna igra stoji
    Najava,
    Efekat,
}
#[derive(Default)]
pub struct Mikser(Mutex<Stanje>);
impl Izvor for Mikser {
    fn puni(&self, o: &mut [f32]) {
        let mut s = self.0.lock().unwrap();
        let pauza = s.pauza;
        for (k, g) in s.glasovi.iter_mut().filter(|g| !pauza || matches!(g.0, Kanal::Efekat | Kanal::Najava) || g.1.gasi) {
            let jacina = if *k == Kanal::Efekat { 0.55 } else { 0.95 } / 32768.0;
            for c in o.chunks_exact_mut(2) {
                if g.gasi {
                    g.j = (g.j - 1.0 / 384.0).max(0.0);
                }
                let v = g.u.get(g.p).copied().unwrap_or(0) as f32 * jacina * g.j;
                g.p += 1;
                c[0] += v;
                c[1] += v;
            }
        }
        s.glasovi.retain(|(_, g)| g.p < g.u.len() && g.j > 0.0);
        // meko ogranicenje: ispod 0.8 ne dira signal
        for v in o {
            let a = v.abs();
            if a > 0.8 {
                *v = v.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh());
            }
        }
    }
}

pub struct Zvuk {
    m: &'static Mikser,
    dir: PathBuf,
    efekti: HashMap<u8, Uzorci>,
}
fn ucitaj(f: &Path) -> Option<Uzorci> {
    audio_kodek::dekodiraj(&std::fs::read(f).ok()?).map(|x| Arc::new(x.1))
}
impl Zvuk {
    pub fn novi(podaci: &Path) -> Zvuk {
        let dir = podaci.join("zvuk");
        let efekti = (0..=10).filter_map(|i| Some((i, ucitaj(&dir.join(format!("SFX{i}.kla")))?))).collect();
        Zvuk { m: Box::leak(Box::default()), dir, efekti }
    }
    pub fn mikser(&self) -> &'static Mikser {
        self.m
    }
    pub fn efekat(&self, n: u8) {
        let Some(u) = self.efekti.get(&n) else { return };
        let mut s = self.m.0.lock().unwrap();
        if s.glasovi.iter().filter(|g| g.0 == Kanal::Efekat).count() < 8 {
            s.glasovi.push((Kanal::Efekat, Glas::novi(u.clone())));
        }
    }
    pub fn pauza(&self, da: bool) {
        self.m.0.lock().unwrap().pauza = da;
    }
    pub fn stani(&self, k: Kanal) {
        let mut s = self.m.0.lock().unwrap();
        s.zahtev[k as usize] += 1;
        s.glasovi.iter_mut().filter(|g| g.0 == k).for_each(|g| g.1.gasi = true);
    }
    /// Dekodira se u posebnoj niti, da slika ne zastane.
    pub fn pusti(&self, k: Kanal, ime: &str) {
        self.stani(k);
        let moj = self.m.0.lock().unwrap().zahtev[k as usize];
        let (m, f) = (self.m, self.dir.join(format!("{ime}.kla")));
        std::thread::spawn(move || {
            let Some(u) = ucitaj(&f) else { return };
            let mut s = m.0.lock().unwrap();
            if s.zahtev[k as usize] == moj {
                s.glasovi.push((k, Glas::novi(u)));
            }
        });
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn mesanje_ne_prelazi_opseg_i_gasi_se_bez_pucanja() {
        let m = Mikser::default();
        let jak = Arc::new(vec![32767i16; 48000]);
        for k in [Kanal::Voditelj, Kanal::Pitanje, Kanal::Efekat, Kanal::Efekat] {
            m.0.lock().unwrap().glasovi.push((k, Glas::novi(jak.clone())));
        }
        let mut o = vec![0.0; 4096];
        m.puni(&mut o);
        assert!(o.iter().all(|v| *v <= 1.0 && *v > 0.9));
        m.0.lock().unwrap().glasovi.truncate(1);
        m.0.lock().unwrap().glasovi[0].1.gasi = true;
        o.fill(0.0);
        m.puni(&mut o);
        assert!(o.windows(3).all(|w| (w[2] - w[0]).abs() < 0.01), "nagli skok");
        assert_eq!(*o.last().unwrap(), 0.0);
        assert!(m.0.lock().unwrap().glasovi.is_empty());
    }
}
