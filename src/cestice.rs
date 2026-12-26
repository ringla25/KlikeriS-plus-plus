//! Konfete i iskre: klikeri i papirici koji polete kad je odgovor tacan. Samo ukras, pravila za njih ne znaju,
//! i imaju svoj niz slucajnih brojeva da ne pomere onaj po kome se biraju pitanja.
use crate::igra::Crtez;

struct Cestica {
    /// 0-4 kliker, inace papiric te boje
    vrsta: u8,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    velicina: f32,
    t: f32,
    traje: f32,
}
#[derive(Default)]
pub struct Cestice {
    v: Vec<Cestica>,
    seme: u32,
}
const KLIKERI: [&str; 5] = ["KLIK_R", "KLIK_G", "KLIK_B", "KLIK_Y", "KLIK_P"];
const PAPIRICI: [[u8; 3]; 6] = [[255, 70, 90], [90, 220, 120], [90, 130, 255], [255, 225, 70], [215, 100, 245], [255, 255, 255]];
const NAJVISE: usize = 220;

impl Cestice {
    fn r(&mut self, a: f32, b: f32) -> f32 {
        self.seme = self.seme.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * ((self.seme >> 8) & 0xffff) as f32 / 65535.0
    }
    fn dodaj(&mut self, x: f32, y: f32, vx: f32, vy: f32) {
        if self.v.len() < NAJVISE {
            let vrsta = self.r(0.0, 10.99) as u8;
            let (velicina, traje) = (if vrsta < 5 { self.r(14.0, 24.0) } else { self.r(5.0, 10.0) }, self.r(0.9, 1.7));
            self.v.push(Cestica { vrsta, x, y, vx, vy, velicina, t: 0.0, traje });
        }
    }
    /// Iz jedne tacke na sve strane.
    pub fn iskre(&mut self, x: f32, y: f32, koliko: usize) {
        for _ in 0..koliko {
            let (ugao, brzina) = (self.r(0.0, std::f32::consts::TAU), self.r(90.0, 380.0));
            self.dodaj(x, y, ugao.cos() * brzina, ugao.sin() * brzina - 160.0);
        }
    }
    /// Sa vrha, preko cele sirine.
    pub fn konfete(&mut self, sirina: f32, koliko: usize) {
        for _ in 0..koliko {
            let (x, y) = (self.r(0.0, sirina), self.r(-160.0, -10.0));
            let (vx, vy) = (self.r(-60.0, 60.0), self.r(60.0, 220.0));
            let pre = self.v.len();
            self.dodaj(x, y, vx, vy);
            if let Some(c) = self.v.get_mut(pre) {
                c.traje += 1.2;
            }
        }
    }
    pub fn napred(&mut self, dt: f32) {
        for c in &mut self.v {
            c.t += dt;
            c.vy += 420.0 * dt;
            c.vx *= 1.0 - (0.8 * dt).min(0.5);
            c.x += c.vx * dt;
            c.y += c.vy * dt;
        }
        self.v.retain(|c| c.t < c.traje);
    }
    pub fn ocisti(&mut self) {
        self.v.clear();
    }
    pub fn prazno(&self) -> bool {
        self.v.is_empty()
    }
    pub fn scena(&self, o: &mut Vec<Crtez>) {
        for c in &self.v {
            let a = ((c.traje - c.t) / 0.35).clamp(0.0, 1.0);
            if let Some(ime) = KLIKERI.get(c.vrsta as usize) {
                let v = c.velicina;
                o.push(Crtez::Duh((*ime).into(), c.x - v / 2.0, c.y - v / 2.0, v, v, a));
            } else {
                // papiric se okrece oko sebe, pa mu se sirina menja
                let w = c.velicina * (0.25 + 0.75 * (c.t * 9.0 + c.velicina).sin().abs());
                o.push(Crtez::Veo(PAPIRICI[(c.vrsta as usize - 5) % 6], a, c.x - w / 2.0, c.y - c.velicina / 2.0, w, c.velicina));
            }
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn sve_prodje_i_nikad_ih_nema_previse() {
        let mut c = Cestice::default();
        for _ in 0..30 {
            c.iskre(300.0, 300.0, 40);
            c.konfete(800.0, 40);
        }
        let mut o = vec![];
        c.scena(&mut o);
        assert_eq!(o.len(), NAJVISE);
        (0..200).for_each(|_| c.napred(0.02));
        assert!(c.prazno());
    }
}
