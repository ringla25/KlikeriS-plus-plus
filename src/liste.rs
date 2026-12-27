//! Liste najboljih rezultata: po jedna za svaku mini igru, za kviz i za igru vise igraca.
use std::collections::{BTreeMap, BTreeSet};

pub const MESTA: usize = 10;
pub const IME_NAJVISE: usize = 14;
#[derive(Clone, Debug, PartialEq)]
pub struct Upis {
    pub ime: String,
    pub rezultat: u32,
    /// dana od 1. 1. 1970.
    pub dan: u32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Liste {
    v: BTreeMap<String, Vec<Upis>>,
    /// ime koje se nudi pri sledecem upisu
    pub poslednje: String,
    /// poslednja ekipa u igri za vise igraca (ime i boja) i broj zadataka po igracu
    pub drustvo: Vec<(String, u8)>,
    pub duzina: usize,
    /// neuspela kradja kosta bodove
    pub kazna: bool,
    /// kljucevi igara koje ova ekipa ne zeli
    pub bez: BTreeSet<String>,
}
impl Liste {
    pub fn lista(&self, kljuc: &str) -> &[Upis] {
        self.v.get(kljuc).map_or(&[], |x| x)
    }
    pub fn najbolji(&self, kljuc: &str) -> Option<u32> {
        self.lista(kljuc).first().map(|u| u.rezultat)
    }
    /// Mesto (od 0) koje bi rezultat dobio, ako ulazi u prvih deset. Isti rezultat ide iza ranijeg.
    pub fn mesto(&self, kljuc: &str, rezultat: u32, manje_je_bolje: bool) -> Option<usize> {
        let m = self.lista(kljuc).iter().take_while(|u| if manje_je_bolje { u.rezultat <= rezultat } else { u.rezultat >= rezultat }).count();
        (m < MESTA).then_some(m)
    }
    pub fn upisi(&mut self, kljuc: &str, u: Upis, manje_je_bolje: bool) -> Option<usize> {
        let m = self.mesto(kljuc, u.rezultat, manje_je_bolje)?;
        let l = self.v.entry(kljuc.into()).or_default();
        l.insert(m, u);
        l.truncate(MESTA);
        Some(m)
    }
    /// Jedan upis po redu: kljuc, rezultat, dan, ime. Pokvareni redovi se preskacu.
    pub fn citaj(t: &str) -> Liste {
        let mut o = Liste::default();
        for r in t.lines() {
            if let Some(i) = r.strip_prefix("ime ") {
                o.poslednje = sredi_ime(i);
                continue;
            }
            if let Some(i) = r.strip_prefix("igrac ") {
                let (b, ime) = i.split_once(' ').unwrap_or((i, ""));
                // dvoje ne sme da ima istu boju, ma sta pisalo u fajlu
                if let Some(b) = b.parse().ok().filter(|b| (1..=5).contains(b) && o.drustvo.iter().all(|x: &(String, u8)| x.1 != *b)) {
                    o.drustvo.push((sredi_ime(ime), b));
                }
                continue;
            }
            if let Some(n) = r.strip_prefix("duzina ") {
                o.duzina = n.trim().parse().unwrap_or(5);
                continue;
            }
            if r.trim() == "kazna 1" {
                o.kazna = true;
                continue;
            }
            if let Some(k) = r.strip_prefix("bez ") {
                o.bez.insert(k.trim().into());
                continue;
            }
            let mut d = r.splitn(4, ' ');
            if let (Some(k), Some(Ok(rezultat)), Some(Ok(dan))) = (d.next(), d.next().map(str::parse), d.next().map(str::parse)) {
                let l = o.v.entry(k.into()).or_default();
                if l.len() < MESTA {
                    l.push(Upis { ime: sredi_ime(d.next().unwrap_or("")), rezultat, dan });
                }
            }
        }
        o
    }
    pub fn pisi(&self) -> String {
        let mut s = format!("ime {}\n", self.poslednje);
        self.drustvo.iter().for_each(|(ime, b)| s += &format!("igrac {b} {ime}\n"));
        if self.duzina > 0 {
            s += &format!("duzina {}\n", self.duzina);
        }
        if self.kazna {
            s += "kazna 1\n";
        }
        self.bez.iter().for_each(|k| s += &format!("bez {k}\n"));
        for (k, l) in &self.v {
            l.iter().for_each(|u| s += &format!("{k} {} {} {}\n", u.rezultat, u.dan, u.ime));
        }
        s
    }
}
pub fn sredi_ime(t: &str) -> String {
    t.chars().filter(|c| !c.is_control()).take(IME_NAJVISE).collect::<String>().trim().into()
}
/// Dan od 1. 1. 1970. kao "25.12.2026."
pub fn datum(dan: u32) -> String {
    let z = dan as i64 + 719468;
    let (era, doe) = (z / 146097, z % 146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{d}.{m}.{}.", yoe + era * 400 + (m <= 2) as i64)
}

#[cfg(test)]
mod testovi {
    use super::*;
    #[test]
    fn red_i_deset_mesta() {
        let mut l = Liste::default();
        for r in [31, 40, 35, 31, 90, 33, 34, 36, 37, 38, 39, 100] {
            l.upisi("a", Upis { ime: format!("Žika {r}"), rezultat: r, dan: 20812 }, true);
        }
        let r: Vec<u32> = l.lista("a").iter().map(|u| u.rezultat).collect();
        assert_eq!(r, [31, 31, 33, 34, 35, 36, 37, 38, 39, 40]);
        assert_eq!((l.mesto("a", 40, true), l.mesto("a", 31, true), l.mesto("b", 5, false)), (None, Some(2), Some(0)));
        l.poslednje = "Žika".into();
        l.kazna = true;
        l.bez.insert("sah".into());
        assert_eq!(Liste::citaj(&l.pisi()), l);
        assert_eq!(Liste::citaj("x\na b c\nz 5 6\n").lista("z")[0], Upis { ime: "".into(), rezultat: 5, dan: 6 });
    }
    #[test]
    fn datumi() {
        assert_eq!((datum(0), datum(11016), datum(20812)), ("1.1.1970.".into(), "29.2.2000.".into(), "25.12.2026.".into()));
    }
}
