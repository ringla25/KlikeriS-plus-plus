//! Filteri slike: jedna linearna promena boja koja se primeni kad se slika ucitava, pa crtanje ostaje jednako brzo
//! i radi isto na svakoj kartici, sa svakim SDL crtacem.

/// Red po red za R, G i B: tegovi za R, G, B i dodatak (0..1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boje(pub [[f32; 4]; 3]);

pub const FILTERI: [&str; 7] = ["Isključeno", "Toplo", "Hladno", "Živopisno", "Stara fotografija", "Crno-belo", "Noćno"];
const L: [f32; 3] = [0.299, 0.587, 0.114];
const ISTO: Boje = Boje([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);

impl Boje {
    /// Prvo `self`, pa `b`.
    fn pa(self, b: Boje) -> Boje {
        let mut o = [[0.0; 4]; 3];
        for (r, red) in o.iter_mut().enumerate() {
            for (k, v) in red.iter_mut().enumerate() {
                *v = (0..3).map(|j| b.0[r][j] * self.0[j][k]).sum::<f32>() + if k == 3 { b.0[r][3] } else { 0.0 };
            }
        }
        Boje(o)
    }
    fn zasicenost(s: f32) -> Boje {
        let mut m = ISTO.0;
        for (r, red) in m.iter_mut().enumerate() {
            for (k, l) in L.iter().enumerate() {
                red[k] = l * (1.0 - s) + if r == k { s } else { 0.0 };
            }
        }
        Boje(m)
    }
    fn puta(k: [f32; 3], d: [f32; 3]) -> Boje {
        let mut m = ISTO.0;
        for r in 0..3 {
            (m[r][r], m[r][3]) = (k[r], d[r]);
        }
        Boje(m)
    }
    /// `filter` iz spiska; osvetljenost, kontrast i zasicenost od -5 do 5.
    pub fn za(filter: u8, osvetljenost: i8, kontrast: i8, zasicenost: i8) -> Boje {
        let f = match filter {
            1 => Boje::puta([1.06, 1.0, 0.86], [0.02, 0.005, 0.0]),
            2 => Boje::puta([0.88, 0.98, 1.06], [0.0, 0.0, 0.02]),
            3 => Boje::zasicenost(1.35).pa(Boje::puta([1.06; 3], [-0.03; 3])),
            4 => Boje::zasicenost(0.0).pa(Boje::puta([1.0, 0.86, 0.66], [0.06, 0.04, 0.02])),
            5 => Boje::zasicenost(0.0),
            6 => Boje::puta([0.72, 0.6, 0.42], [0.0; 3]),
            _ => ISTO,
        };
        let (o, k, z) = (osvetljenost as f32 / 5.0 * 0.18, 1.0 + kontrast as f32 / 5.0 * 0.35, 1.0 + zasicenost as f32 / 5.0 * 0.8);
        f.pa(Boje::zasicenost(z)).pa(Boje::puta([k; 3], [0.5 * (1.0 - k) + o; 3]))
    }
    pub fn isto(&self) -> bool {
        self.0.iter().flatten().zip(ISTO.0.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-4)
    }
    pub fn boja(&self, b: [u8; 3]) -> [u8; 3] {
        let v = b.map(|x| x as f32);
        [0, 1, 2].map(|r| (self.0[r][0] * v[0] + self.0[r][1] * v[1] + self.0[r][2] * v[2] + self.0[r][3] * 255.0 + 0.5).clamp(0.0, 255.0) as u8)
    }
    /// RGBA sa vec premnozenom providnoscu.
    pub fn slika(&self, px: &mut [u8]) {
        if self.isto() {
            return;
        }
        for p in px.chunks_exact_mut(4).filter(|p| p[3] > 0) {
            let (a, v) = (p[3] as f32, [p[0] as f32, p[1] as f32, p[2] as f32]);
            for r in 0..3 {
                let m = &self.0[r];
                p[r] = (m[0] * v[0] + m[1] * v[1] + m[2] * v[2] + m[3] * a + 0.5).clamp(0.0, a) as u8;
            }
        }
    }
    /// Kadar snimka u YUV 4:2:0 (BT.601, uzak opseg). Boja se racuna iz srednjeg svetla cetiri tacke.
    pub fn kadar(&self, p: &mut [Vec<u8>; 3], w: usize, h: usize) {
        if self.isto() || w < 2 || h < 2 {
            return;
        }
        let (cw, ch) = (w / 2, h / 2);
        for y in 0..ch {
            for x in 0..cw {
                let c = y * cw + x;
                let (u, v) = (p[1][c] as f32 - 128.0, p[2][c] as f32 - 128.0);
                let rgb = |l: f32| [l + 1.596 * v, l - 0.392 * u - 0.813 * v, l + 2.017 * u];
                let m = |b: [f32; 3]| [0, 1, 2].map(|r| self.0[r][0] * b[0] + self.0[r][1] * b[1] + self.0[r][2] * b[2] + self.0[r][3] * 255.0);
                let mut zbir = 0.0;
                for i in [0, 1, w, w + 1].map(|d| 2 * y * w + 2 * x + d) {
                    let l = (p[0][i] as f32 - 16.0) * 1.164;
                    zbir += l;
                    let b = m(rgb(l));
                    p[0][i] = (16.5 + 0.257 * b[0] + 0.504 * b[1] + 0.098 * b[2]).clamp(16.0, 235.0) as u8;
                }
                let b = m(rgb(zbir / 4.0));
                p[1][c] = (128.5 - 0.148 * b[0] - 0.291 * b[1] + 0.439 * b[2]).clamp(16.0, 240.0) as u8;
                p[2][c] = (128.5 + 0.439 * b[0] - 0.368 * b[1] - 0.071 * b[2]).clamp(16.0, 240.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn bez_filtera_nista_se_ne_menja() {
        assert!(Boje::za(0, 0, 0, 0).isto());
        for f in 1..FILTERI.len() as u8 {
            assert!(!Boje::za(f, 0, 0, 0).isto(), "{f}");
        }
        assert_eq!(Boje::za(0, 0, 0, 0).boja([10, 200, 77]), [10, 200, 77]);
    }
    #[test]
    fn crno_belo_nema_boje_ni_u_slici_ni_u_snimku() {
        let b = Boje::za(5, 0, 0, 0);
        let mut px = vec![200, 40, 90, 255, 60, 20, 10, 128, 0, 0, 0, 0];
        b.slika(&mut px);
        assert!(px.chunks(4).all(|p| p[0].abs_diff(p[1]) <= 1 && p[1].abs_diff(p[2]) <= 1 && p[0] <= p[3]));
        let mut k = [vec![120; 16], vec![60; 4], vec![200; 4]];
        b.kadar(&mut k, 4, 4);
        assert!(k[1].iter().chain(&k[2]).all(|v| v.abs_diff(128) <= 1), "{k:?}");
    }
    #[test]
    fn slika_i_snimak_dobijaju_istu_boju() {
        for f in 0..FILTERI.len() as u8 {
            let b = Boje::za(f, 1, 1, -1);
            // siva tacka: ista u RGB i YUV
            let rgb = b.boja([128; 3]);
            let mut k = [vec![126; 4], vec![128; 1], vec![128; 1]];
            b.kadar(&mut k, 2, 2);
            let l = (k[0][0] as f32 - 16.0) * 1.164;
            let r = l + 1.596 * (k[2][0] as f32 - 128.0);
            assert!((r - rgb[0] as f32).abs() < 5.0, "{f}: {r} {rgb:?}");
        }
    }
}
