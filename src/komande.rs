//! Traka sa uputstvima: sta koje dugme na daljinskom (ili dzojstiku) radi bas sada.
use crate::igra::Crtez;
use crate::ploca::{sirina, natpis, Polje, CELA};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum K {
    /// samo napomena, bez dugmeta
    Nista,
    Strelice,
    LevoDesno,
    GoreDole,
    Levo,
    Desno,
    Gore,
    Dole,
    Ok,
    Nazad,
    Meni,
    /// Play ili Kanal+
    Dalje,
}
pub type Komande = Vec<(K, &'static str)>;
impl K {
    fn slika(self, dzojstik: bool) -> Option<&'static str> {
        Some(match self {
            K::Nista => return None,
            K::Strelice => "KOM_STRELICE",
            K::LevoDesno => "KOM_LD",
            K::GoreDole => "KOM_GD",
            K::Levo => "KOM_L",
            K::Desno => "KOM_D",
            K::Gore => "KOM_GORE",
            K::Dole => "KOM_DOLE",
            K::Ok if dzojstik => "KOM_DZ_A",
            K::Nazad if dzojstik => "KOM_DZ_B",
            K::Meni if dzojstik => "KOM_DZ_START",
            K::Dalje if dzojstik => "KOM_DZ_X",
            K::Ok => "KOM_OK",
            K::Nazad => "KOM_NAZAD",
            K::Meni => "KOM_MENI",
            K::Dalje => "KOM_DALJE",
        })
    }
}
/// Najmanja visina slova je 60 % visine trake; ako ne staje, sve se srazmerno suzi.
pub fn traka(o: &mut Vec<Crtez>, k: &[(K, &str)], dzojstik: bool, (x, y, w, h): Polje) {
    let (v, d, razmak) = (h * 0.72, h * 0.96, h * 0.62);
    let duz = |s: f32| k.iter().map(|(t, n)| (if *t == K::Nista { 0.0 } else { d * 1.14 }) * s + sirina(n, v) * s).sum::<f32>() + razmak * s * (k.len().max(1) - 1) as f32;
    let s = (w / duz(1.0).max(1.0)).min(1.0);
    let mut a = x + (w - duz(s)) / 2.0;
    for (t, n) in k {
        if let Some(i) = t.slika(dzojstik) {
            o.push(Crtez::Slika(i.into(), a, y + (h - d * s) / 2.0, d * s, d * s, CELA));
            a += d * 1.14 * s;
        }
        natpis(o, n, a, y + h / 2.0 - v * s * 0.65, v * s, [255, 250, 225]);
        a += (sirina(n, v) + razmak) * s;
    }
}
