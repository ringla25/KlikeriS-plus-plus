//! Ponudjeni odgovori kao dugmad, u kvizu i u igri vise igraca. Tekstovi su prepisani sa originalnih slika N?_O.
use crate::igra::{Crtez, Taster};
use crate::ploca::*;
use crate::pravila::Pitanje;
use crate::slova;

/// Cetiri odgovora za ovo pitanje, ako se bira izmedju ponudjenih.
pub fn za(p: &Pitanje) -> Option<[&'static str; 4]> {
    let slovo = p.slovo.trim();
    if slovo.is_empty() {
        return None;
    }
    include_str!("podaci/ponudjeno.txt").lines().find_map(|r| {
        let d: Vec<&'static str> = r.split('|').collect();
        let moje = d.len() == 7 && d[0].parse() == Ok(p.nivo) && d[1].parse() == Ok(p.kategorija) && d[2].parse() == Ok(p.broj);
        moje.then(|| [d[3], d[4], d[5], d[6]])
    })
}
/// Mesto dugmeta u panelu 518x390: desno od slike, tamo gde su odgovori i u originalu pisali.
pub fn mesto(i: usize) -> Polje {
    (328.0, 46.0 + 49.0 * i as f32, 139.0, 43.0)
}
pub fn na(x: f32, y: f32) -> Option<usize> {
    (0..4).find(|i| u(mesto(*i), x, y))
}
pub fn slovo(i: usize) -> String {
    ((b'A' + i as u8) as char).to_string()
}
/// Koje je dugme izabrano, kad je u polju za unos samo jedno slovo.
pub fn izabran(unos: &str) -> Option<usize> {
    let mut c = unos.trim().trim_end_matches([')', '.']).chars();
    match (c.next(), c.next()) {
        (Some(c), None) => "ABCD".find(c.to_ascii_uppercase()),
        _ => None,
    }
}
/// Strelice biraju, a A do D i 1 do 4 idu pravo na odgovor. Vraca novi izbor ako je taster za to.
pub fn taster(unos: &str, t: Taster) -> Option<usize> {
    let sad = izabran(unos);
    match t {
        Taster::Dole | Taster::Desno => Some(sad.map_or(0, |i| (i + 1) % 4)),
        Taster::Gore | Taster::Levo => Some(sad.map_or(3, |i| (i + 3) % 4)),
        Taster::Slovo(c @ '1'..='4') => Some(c as usize - '1' as usize),
        _ => None,
    }
}
pub struct Izgled {
    pub izbor: Option<usize>,
    pub nad: Option<usize>,
    /// posle odgovora: tacan je zelen, a pogresno izabran crven
    pub tacan: Option<usize>,
    pub radi: bool,
    /// ovo je vec neko probao i pogresio
    pub bili: [bool; 4],
}
pub fn crtaj(o: &mut Vec<Crtez>, m: &Mesto, t: &[&str; 4], z: &Izgled) {
    for (i, t) in t.iter().enumerate() {
        let p = mesto(i);
        let boja = match z.tacan {
            Some(k) if k == i => "ZEL",
            Some(_) if z.izbor == Some(i) => "CRV",
            Some(_) => "SIV",
            None if z.bili[i] => "SIV",
            None if z.izbor == Some(i) || z.radi && z.nad == Some(i) => "ZUT",
            None => "PLA",
        };
        m.dugme(o, p, "", 10.0, boja);
        let c = (b'A' + i as u8) as char;
        m.tekst(o, &format!("{c}"), (p.0 + 6.0, p.1, 20.0, p.3), 24.0, CRV);
        // duzi odgovor ide u dva reda
        let (x, w, mut v) = (p.0 + 27.0, p.2 - 35.0, 19.0);
        let mut r = slova::redovi(slova::STRIP, t, v, w);
        while r.len() > 2 || r.iter().any(|r| slova::sirina(slova::STRIP, r, v) > w) || r.len() == 2 && v > 15.5 {
            v -= 0.5;
            r = slova::redovi(slova::STRIP, t, v, w);
        }
        for (k, red) in r.iter().enumerate() {
            m.tekst(o, red, (x, p.1 + p.3 / 2.0 + (k as f32 - r.len() as f32 / 2.0) * v * 1.05, w, v * 1.05), v, TAMNO);
        }
    }
}

#[cfg(test)]
mod testovi {
    use super::*;
    use crate::pravila::{proveri, Ocena};
    /// Slovo tacnog odgovora iz baze mora da pokazuje bas na taj tekst.
    #[test]
    fn prepisani_odgovori_odgovaraju_bazi() {
        let mut n = 0;
        for p in crate::disk::Izvori::za_probu().pitanja().iter().filter(|p| !p.slovo.is_empty()) {
            let t = za(p).unwrap_or_else(|| panic!("fali {}|{}|{} {} {}", p.nivo, p.kategorija, p.broj, p.odgovor, p.slovo));
            let i = izabran(&p.slovo).unwrap_or_else(|| panic!("cudno slovo {:?}", p.slovo));
            let bez = Pitanje { slovo: String::new(), ..p.clone() };
            let rec = t[i].split(' ').any(|r| proveri(&bez, r) == Ocena::Tacno);
            // u originalnoj bazi pise "FOLFRAM", pa se tamo slaze samo slovo
            assert!(rec || proveri(&bez, t[i]) == Ocena::Tacno || p.odgovor == "FOLFRAM", "{}|{}|{}: {} nije {}", p.nivo, p.kategorija, p.broj, t[i], p.odgovor);
            assert_eq!(proveri(p, &slovo(i)), Ocena::Tacno);
            n += 1;
        }
        eprintln!("ponudjenih {n}");
        assert!(n > 20);
    }
}
