//! Dzojstik: krstic i levi stik su strelice, desni stik je mis, a dugmad ono sto i na TV daljinskom.
use crate::igra::Taster;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radnja {
    Taster(Taster),
    /// klik na mestu pokazivaca
    Pritisak,
    Otpust,
    /// pokazivac se pomerio za toliko (u visinama ekrana)
    Pomeraj(f32, f32),
}
const PRAG: f32 = 0.55;
const MRTVO: f32 = 0.18;
/// koliko se ceka do prvog ponavljanja strelice, i izmedju sledecih
const CEKA: (f32, f32) = (0.38, 0.13);
/// posle toliko sekundi mirovanja desnog stika dugme A opet znaci OK
const POKAZIVAC: f32 = 4.0;

#[derive(Default)]
pub struct Dzojstik {
    ose: [f32; 4],
    krstic: [bool; 4],
    smer: Option<Taster>,
    do_sledeceg: f32,
    /// koliko jos vredi pokazivac
    mis: f32,
    drzi: bool,
}
impl Dzojstik {
    pub fn osa(&mut self, o: u8, v: f32) {
        if let Some(x) = self.ose.get_mut(o as usize) {
            *x = v;
        }
    }
    /// Da li se na ekranu vidi pokazivac desnog stika.
    pub fn pokazivac(&self) -> bool {
        self.mis > 0.0
    }
    /// Da li je dzojstik upravo upotrebljen (a ne samo malo pomeren stik).
    pub fn radi(&self) -> bool {
        self.ose.iter().any(|v| v.abs() > PRAG)
    }
    pub fn dugme(&mut self, d: u8, dole: bool, kuca: bool) -> Option<Radnja> {
        if let 11..=14 = d {
            self.krstic[d as usize - 11] = dole;
            return None;
        }
        if d == 0 && (self.drzi || self.pokazivac() && dole) {
            self.drzi = dole;
            self.mis = POKAZIVAC;
            return Some(if dole { Radnja::Pritisak } else { Radnja::Otpust });
        }
        if !dole {
            return None;
        }
        Some(Radnja::Taster(match d {
            0 => Taster::Potvrda,
            1 | 4 => Taster::Izlaz,
            2 if kuca => Taster::Brisi,
            3 if kuca => Taster::Razmak,
            2 | 3 => Taster::Preskoci,
            6 => Taster::Meni,
            9 => Taster::Levo,
            10 => Taster::Desno,
            _ => return None,
        }))
    }
    pub fn napred(&mut self, dt: f32) -> Vec<Radnja> {
        let mut o = vec![];
        let [x, y] = [self.ose[0], self.ose[1]];
        let stik = if x.abs().max(y.abs()) < PRAG {
            None
        } else if x.abs() > y.abs() {
            Some(if x > 0.0 { Taster::Desno } else { Taster::Levo })
        } else {
            Some(if y > 0.0 { Taster::Dole } else { Taster::Gore })
        };
        let smer = self.krstic.iter().position(|d| *d).map(|i| [Taster::Gore, Taster::Dole, Taster::Levo, Taster::Desno][i]).or(stik);
        self.do_sledeceg -= dt;
        if smer != self.smer || smer.is_some() && self.do_sledeceg <= 0.0 {
            self.do_sledeceg = if smer != self.smer { CEKA.0 } else { CEKA.1 };
            if let Some(t) = smer {
                self.mis = 0.0;
                o.push(Radnja::Taster(t));
            }
        }
        self.smer = smer;
        self.mis = (self.mis - dt).max(0.0);
        let d = self.ose[2].hypot(self.ose[3]);
        if d > MRTVO {
            // sporo dok je stik malo pomeren, da se pogodi i sitno polje
            let k = ((d - MRTVO) / (1.0 - MRTVO)).min(1.0).powi(2) * 0.95 * dt / d;
            self.mis = POKAZIVAC;
            o.push(Radnja::Pomeraj(self.ose[2] * k, self.ose[3] * k));
        }
        o
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn strelica_se_ponavlja_dok_se_drzi() {
        let mut d = Dzojstik::default();
        assert_eq!(d.dugme(14, true, false), None);
        assert_eq!(d.napred(0.01), [Radnja::Taster(Taster::Desno)]);
        assert_eq!(d.napred(0.2), []);
        let n: usize = (0..100).map(|_| d.napred(0.01).len()).sum();
        assert!((5..=8).contains(&n), "{n}");
        d.dugme(14, false, false);
        assert_eq!(d.napred(1.0), []);
        // levi stik radi isto, a malo pomeren ne radi nista
        d.osa(1, 0.3);
        assert_eq!(d.napred(0.01), []);
        d.osa(1, -0.9);
        assert_eq!(d.napred(0.01), [Radnja::Taster(Taster::Gore)]);
    }
    #[test]
    fn desni_stik_je_mis() {
        let mut d = Dzojstik::default();
        assert_eq!(d.dugme(0, true, false), Some(Radnja::Taster(Taster::Potvrda)));
        assert_eq!(d.dugme(0, false, false), None);
        d.osa(2, 1.0);
        assert!(matches!(d.napred(0.1)[..], [Radnja::Pomeraj(x, 0.0)] if x > 0.05));
        d.osa(2, 0.0);
        assert_eq!(d.dugme(0, true, false), Some(Radnja::Pritisak));
        assert_eq!(d.dugme(0, false, false), Some(Radnja::Otpust));
        // strelica vraca obicno upravljanje
        d.dugme(12, true, false);
        d.napred(0.01);
        assert_eq!(d.dugme(0, true, false), Some(Radnja::Taster(Taster::Potvrda)));
    }
    #[test]
    fn dugmad_dok_se_kuca() {
        let mut d = Dzojstik::default();
        assert_eq!(d.dugme(2, true, true), Some(Radnja::Taster(Taster::Brisi)));
        assert_eq!(d.dugme(2, true, false), Some(Radnja::Taster(Taster::Preskoci)));
        assert_eq!(d.dugme(1, true, false), Some(Radnja::Taster(Taster::Izlaz)));
        assert_eq!(d.dugme(6, true, false), Some(Radnja::Taster(Taster::Meni)));
    }
}
