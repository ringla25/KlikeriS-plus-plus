//! Mikser: voditelj, citanje pitanja i do osam efekata odjednom.
use crate::sdl::Izvor;
use klikeri::disk::Izvori;
use std::collections::HashMap;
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
    muzika: Option<Muzika>,
    /// glas, efekti i muzika, 0..1
    jacine: [f32; 3],
    /// uvodne spice imaju svoju muziku
    tisina: bool,
}
/// Levi i desni kanal pesme koja se vrti ukrug; jacina klizi ka zeljenoj da se nikad ne cuje skok.
struct Muzika {
    u: [Uzorci; 2],
    p: usize,
    j: f32,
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
        let [glas, efekti, muzika] = s.jacine;
        // dok neko govori, muzika se povuce na pola
        let prica = s.glasovi.iter().any(|(k, g)| *k != Kanal::Efekat && !g.gasi && !(pauza && *k != Kanal::Najava));
        let cilj = if s.tisina { 0.0 } else { muzika * if prica { 0.5 } else { 1.0 } };
        if let Some(m) = &mut s.muzika {
            for c in o.chunks_exact_mut(2) {
                m.j += (cilj - m.j) / 14400.0;
                c[0] += m.u[0][m.p] as f32 * m.j * 0.5 / 32768.0;
                c[1] += m.u[1][m.p] as f32 * m.j * 0.5 / 32768.0;
                m.p = (m.p + 1) % m.u[0].len();
            }
        }
        for (k, g) in s.glasovi.iter_mut().filter(|g| !pauza || matches!(g.0, Kanal::Efekat | Kanal::Najava) || g.1.gasi) {
            let jacina = if *k == Kanal::Efekat { 0.55 * efekti } else { 0.95 * glas } / 32768.0;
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
    iz: Arc<Izvori>,
    efekti: HashMap<u8, Uzorci>,
}
fn ucitaj(iz: &Izvori, ime: &str) -> Option<Uzorci> {
    iz.zvuk(ime).map(Arc::new)
}
impl Zvuk {
    pub fn novi(iz: Arc<Izvori>) -> Zvuk {
        let efekti = (0..=40).filter_map(|i| Some((i, ucitaj(&iz, &format!("SFX{i}"))?))).collect();
        let m: &'static Mikser = Box::leak(Box::default());
        let d = iz.clone();
        std::thread::spawn(move || {
            if let (Some(l), Some(r)) = (ucitaj(&d, "MUZIKA0"), ucitaj(&d, "MUZIKA1")) {
                if !l.is_empty() && l.len() == r.len() {
                    m.0.lock().unwrap().muzika = Some(Muzika { u: [l, r], p: 0, j: 0.0 });
                }
            }
        });
        Zvuk { m, iz, efekti }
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
    /// Podeoci 0..10 idu po krivoj, jer uho jacinu ne cuje linearno.
    pub fn jacine(&self, j: [u8; 3]) {
        self.m.0.lock().unwrap().jacine = j.map(|v| (v as f32 / 10.0).powf(1.5));
    }
    pub fn tisina(&self, da: bool) {
        self.m.0.lock().unwrap().tisina = da;
    }
    pub fn pauza(&self, da: bool) {
        self.m.0.lock().unwrap().pauza = da;
    }
    pub fn stani(&self, k: Kanal) {
        let mut s = self.m.0.lock().unwrap();
        if let Some(z) = s.zahtev.get_mut(k as usize) {
            *z += 1;
        }
        s.glasovi.iter_mut().filter(|g| g.0 == k).for_each(|g| g.1.gasi = true);
    }
    /// Dekodira se u posebnoj niti, da slika ne zastane.
    pub fn pusti(&self, k: Kanal, ime: &str) {
        self.stani(k);
        let Some(moj) = self.m.0.lock().unwrap().zahtev.get(k as usize).copied() else { return };
        let (m, iz, ime) = (self.m, self.iz.clone(), ime.to_string());
        std::thread::spawn(move || {
            let Some(u) = ucitaj(&iz, &ime) else { return };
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
        m.0.lock().unwrap().jacine = [1.0; 3];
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
    #[test]
    fn muzika_se_vrti_ukrug_i_stisava_pod_govorom() {
        let m = Mikser::default();
        {
            let mut s = m.0.lock().unwrap();
            s.jacine = [0.0, 0.0, 1.0];
            s.muzika = Some(Muzika { u: [Arc::new(vec![20000; 1000]), Arc::new(vec![10000; 1000])], p: 0, j: 0.0 });
        }
        let pusti = || {
            let mut o = vec![0.0; 192000];
            m.puni(&mut o);
            (o[191998], o[191999])
        };
        let (l, d) = pusti();
        assert!((l / d - 2.0).abs() < 0.01 && l > 0.3, "{l} {d}");
        m.0.lock().unwrap().glasovi.push((Kanal::Pitanje, Glas::novi(Arc::new(vec![0; 200000]))));
        assert!((pusti().0 / l - 0.5).abs() < 0.02);
        m.0.lock().unwrap().tisina = true;
        assert!(pusti().0 < 0.001);
    }
}
