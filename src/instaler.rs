//! Ekran instalera, po ugledu na instalaciju iz 2002: isti raspored na crnoj podlozi. Ovde nema ni diska ni prozora,
//! samo stanje, klikovi i slika; sta treba uraditi javlja se kroz `radnje`.
use crate::igra::{Crtez, Taster};
use crate::original::Nalaz;
use crate::ploca::{natpis, pasus_u, sirina, sredina, u, Polje, CELA};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Faza {
    Pocetak,
    Folder,
    Disk,
    Izdanje,
    Radi,
    Kraj,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dugme {
    Napred,
    Prekid,
    Putanja,
    Puna,
    Remake,
    Telefon,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Radnja {
    BirajFolder,
    BirajDisk,
    /// da li igra moze da se stavi u taj folder
    ProveriFolder(String),
    ProveriDisk(String),
    Instaliraj,
    /// napravi paket za telefon od upravo instalirane igre
    Telefon,
    Pokreni,
    Izadji,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Disk {
    Trazi,
    Kuca(f32),
    Proverava,
    Dobar,
    Los(Nalaz),
}
#[derive(Clone, PartialEq, Debug)]
pub enum Telefon {
    Ne,
    /// 0..1
    Pravi(f32),
    /// gde je paket
    Gotov(String),
}
#[derive(Clone, PartialEq, Debug)]
enum Poruka {
    GdeJe,
    NijeOriginal,
    Greska(String),
}
/// donji zuti list; visina zavisi od koraka
const P: Polje = (389.0, 222.0, 363.0, 363.0);
const CRVENO: [u8; 3] = [200, 16, 50];

pub struct Instaler {
    pub faza: Faza,
    pub folder: String,
    pub original: String,
    pub disk: Disk,
    /// gde se igra posle nalazi u meniju
    pub meni: String,
    /// 0..1
    pub gotovo: f32,
    /// samo ono sto je bilo u igri 2002
    pub remake: bool,
    pub telefon: Telefon,
    pub radnje: Vec<Radnja>,
    poruka: Option<(Poruka, f32)>,
    /// posle greske u kopiranju ostaje samo izlaz
    neuspeh: bool,
    /// putanja je otkucana: dok korisnik kuca, prozorcici bi samo smetali
    kucano: bool,
    pritisnuto: Option<Dugme>,
    t: f32,
}
impl Instaler {
    pub fn novi(folder: String, meni: String) -> Instaler {
        Instaler { faza: Faza::Pocetak, folder, original: String::new(), disk: Disk::Trazi, meni, gotovo: 0.0, remake: false, telefon: Telefon::Ne, radnje: vec![], poruka: None, neuspeh: false, kucano: false, pritisnuto: None, t: 0.0 }
    }
    /// Dugme, mesto na koje se klikce (kugla i natpis iznad nje) i slika pritisnute kugle.
    fn dugmad(&self) -> Vec<(Dugme, Polje, &'static str)> {
        let par = |y: f32| vec![(Dugme::Napred, (P.0 + 81.0, y - 34.0, 80.0, 56.0), "NAST"), (Dugme::Prekid, (P.0 + 208.0, y - 34.0, 80.0, 56.0), "PREK")];
        let karta = |i: f32| (P.0 + 28.0, P.1 + 60.0 + 114.0 * i, 305.0, 104.0);
        let mut o = match self.faza {
            Faza::Pocetak => par(257.0),
            Faza::Folder => par(P.1 + 257.0),
            Faza::Disk | Faza::Izdanje => par(P.1 + 327.0),
            Faza::Radi => vec![],
            Faza::Kraj => par(P.1 + 337.0),
        };
        match self.faza {
            Faza::Folder => o.push((Dugme::Putanja, (P.0 + 146.0, P.1 + 154.0, 80.0, 56.0), "PUT")),
            Faza::Disk => o.push((Dugme::Putanja, (P.0 + 252.0, P.1 + 28.0, 80.0, 56.0), "PUT")),
            Faza::Kraj => o.push((Dugme::Telefon, (P.0 + 252.0, P.1 + 225.0, 80.0, 56.0), "TEL")),
            Faza::Izdanje => o.extend([(Dugme::Puna, karta(0.0), ""), (Dugme::Remake, karta(1.0), "")]),
            _ => {}
        }
        o
    }
    fn na(&self, x: f32, y: f32) -> Option<Dugme> {
        self.dugmad().into_iter().find(|d| u(d.1, x, y)).map(|d| d.0)
    }
    pub fn klikabilno(&self, x: f32, y: f32) -> bool {
        self.poruka.is_some() || self.na(x, y).is_some()
    }
    pub fn moze_izlaz(&self) -> bool {
        self.faza != Faza::Radi && !matches!(self.telefon, Telefon::Pravi(_)) || self.neuspeh
    }
    pub fn pritisak(&mut self, x: f32, y: f32) {
        if self.poruka.is_some() {
            return self.skloni_poruku();
        }
        self.pritisnuto = self.na(x, y);
    }
    pub fn otpust(&mut self, x: f32, y: f32) {
        let d = self.pritisnuto.take();
        if d.is_some() && d == self.na(x, y) {
            self.uradi(d.unwrap());
        }
    }
    fn skloni_poruku(&mut self) {
        self.poruka = None;
        if self.neuspeh {
            self.radnje.push(Radnja::Izadji);
        }
    }
    fn uradi(&mut self, d: Dugme) {
        match (self.faza, d) {
            (Faza::Radi, _) => {}
            // paket se ne prekida na pola, a traje samo nekoliko sekundi
            (Faza::Kraj, _) if matches!(self.telefon, Telefon::Pravi(_)) => {}
            (_, Dugme::Telefon) => {
                self.telefon = Telefon::Pravi(0.0);
                self.radnje.push(Radnja::Telefon);
            }
            (_, Dugme::Prekid) => self.radnje.push(Radnja::Izadji),
            (_, Dugme::Puna) => self.remake = false,
            (_, Dugme::Remake) => self.remake = true,
            (Faza::Pocetak, _) => self.faza = Faza::Folder,
            (Faza::Folder, Dugme::Putanja) => self.radnje.push(Radnja::BirajFolder),
            (Faza::Folder, _) => self.radnje.push(Radnja::ProveriFolder(self.folder.trim().into())),
            (Faza::Disk, Dugme::Putanja) => self.radnje.push(Radnja::BirajDisk),
            (Faza::Disk, _) => match self.disk {
                Disk::Dobar => self.faza = Faza::Izdanje,
                Disk::Los(n) => self.poruka = Some((Self::za_nalaz(n), 0.0)),
                Disk::Trazi => self.poruka = Some((Poruka::GdeJe, 0.0)),
                Disk::Kuca(_) | Disk::Proverava => {}
            },
            (Faza::Izdanje, _) => {
                self.faza = Faza::Radi;
                self.radnje.push(Radnja::Instaliraj);
            }
            (Faza::Kraj, _) => self.radnje.push(Radnja::Pokreni),
        }
    }
    fn za_nalaz(n: Nalaz) -> Poruka {
        if n == Nalaz::Nije { Poruka::NijeOriginal } else { Poruka::GdeJe }
    }
    /// Odgovor na `ProveriFolder`: prazno znaci da moze.
    pub fn folder_proveren(&mut self, greska: Option<String>) {
        match greska {
            None if self.faza == Faza::Folder => self.faza = Faza::Disk,
            None => {}
            Some(g) => self.poruka = Some((Poruka::Greska(g), 0.0)),
        }
    }
    pub fn izabran_disk(&mut self, put: String) {
        self.kucano = false;
        self.original = put;
        self.disk = Disk::Proverava;
        self.radnje.push(Radnja::ProveriDisk(self.original.clone()));
    }
    /// `sam`: disk je pronadjen bez korisnika, pa los nalaz ne treba prijavljivati prozorcicem.
    pub fn disk_proveren(&mut self, put: &str, n: Nalaz, sam: bool) {
        if self.faza != Faza::Disk || !sam && put != self.original || sam && !self.original.is_empty() {
            return;
        }
        match n {
            Nalaz::Original => (self.original, self.disk) = (put.into(), Disk::Dobar),
            _ if sam => {}
            _ => {
                self.disk = Disk::Los(n);
                if !self.kucano {
                    self.poruka = Some((Self::za_nalaz(n), 0.0));
                }
            }
        }
    }
    /// Paket za telefon je gotov; ako nije uspeo, igra na racunaru je i dalje u redu, pa se moze dalje.
    pub fn telefon_gotov(&mut self, r: Result<String, String>) {
        self.telefon = match r {
            Ok(f) => Telefon::Gotov(f),
            Err(g) => {
                self.poruka = Some((Poruka::Greska(g), 0.0));
                Telefon::Ne
            }
        };
    }
    pub fn neuspeh(&mut self, g: String) {
        (self.poruka, self.neuspeh) = (Some((Poruka::Greska(g), 0.0)), true);
    }
    /// Uneto slovo ili zalepljen tekst.
    pub fn tekst(&mut self, s: &str) {
        let s: String = s.lines().next().unwrap_or("").chars().filter(|c| !c.is_control()).collect();
        if self.poruka.is_some() || s.is_empty() {
            return;
        }
        match self.faza {
            Faza::Folder => self.folder.push_str(&s),
            Faza::Disk => {
                self.original.push_str(&s);
                self.disk = Disk::Kuca(0.0);
            }
            _ => {}
        }
    }
    pub fn taster(&mut self, t: Taster) {
        if self.poruka.is_some() {
            return self.skloni_poruku();
        }
        match (t, self.faza) {
            (Taster::Potvrda, f) if f != Faza::Radi => self.uradi(Dugme::Napred),
            (Taster::Izlaz, f) if f != Faza::Radi => self.uradi(Dugme::Prekid),
            (Taster::Gore | Taster::Dole, Faza::Izdanje) => self.remake = t == Taster::Dole,
            (Taster::Brisi, Faza::Folder) => _ = self.folder.pop(),
            (Taster::Brisi, Faza::Disk) => {
                self.original.pop();
                self.disk = if self.original.is_empty() { Disk::Trazi } else { Disk::Kuca(0.0) };
            }
            _ => {}
        }
    }
    pub fn napred(&mut self, dt: f32) {
        self.t += dt;
        // poruke stoje tri sekunde, kao u originalu, a greske dok ih korisnik ne procita
        if let Some((p, t)) = &mut self.poruka {
            *t += dt;
            if *t > 3.0 && !matches!(p, Poruka::Greska(_)) {
                self.poruka = None;
            }
        }
        if let Disk::Kuca(t) = &mut self.disk {
            *t += dt;
            if *t > 0.9 {
                self.izabran_disk(self.original.clone());
                self.kucano = true;
            }
        }
    }
    pub fn scena(&self) -> Vec<Crtez> {
        let mut o = vec![Crtez::Slika("INST_POCETAK".into(), 0.0, 0.0, 800.0, 600.0, CELA)];
        let (slika, v) = match self.faza {
            Faza::Pocetak => ("", 0.0),
            Faza::Folder => ("FOLDER", 297.0),
            Faza::Disk => (if self.disk == Disk::Dobar { "DISK_MOZE" } else { "DISK" }, 363.0),
            Faza::Izdanje => (if self.remake { "IZDANJE_ORIG" } else { "IZDANJE" }, 363.0),
            Faza::Radi => ("RADI", 363.0),
            Faza::Kraj => ("KRAJ", 363.0),
        };
        if v > 0.0 {
            o.push(Crtez::Slika(format!("INST_{slika}"), P.0, P.1, P.2, v, CELA));
        }
        let polje = |o: &mut Vec<Crtez>, t: &str, (x, y, w): (f32, f32, f32)| {
            let v = 15.0;
            // vidi se kraj putanje, tamo gde se kuca
            let mut s: String = t.into();
            while sirina(&s, v) > w - 16.0 {
                s = format!("...{}", s.strip_prefix("...").unwrap_or(&s).chars().skip(1).collect::<String>());
            }
            if self.t % 1.0 < 0.55 && self.poruka.is_none() && self.faza != Faza::Kraj {
                s.push('|');
            }
            natpis(o, &s, P.0 + x + 6.0, P.1 + y + 2.5, v, [0, 0, 0]);
        };
        match self.faza {
            Faza::Pocetak | Faza::Izdanje => {}
            Faza::Folder => polje(&mut o, &self.folder, (42.0, 122.0, 281.0)),
            Faza::Disk => {
                polje(&mut o, &self.original, (57.0, 53.0, 190.0));
                let (t, b) = match self.disk {
                    Disk::Trazi => (format!("Tražim disk{}", &"..."[..(self.t * 2.0) as usize % 4]), [0, 40, 200]),
                    Disk::Kuca(_) | Disk::Proverava => ("Proveravam...".into(), [0, 40, 200]),
                    Disk::Dobar => ("To je to, pravi originalni Klikeri!".into(), [0, 110, 30]),
                    Disk::Los(Nalaz::Nema) => ("Na toj putanji nema ničega.".into(), CRVENO),
                    Disk::Los(_) => ("Ovo nisu originalni Klikeri.".into(), CRVENO),
                };
                sredina(&mut o, &t, (P.0 + 20.0, P.1 + 252.0, P.2 - 40.0, 28.0), 21.0, b);
            }
            Faza::Radi => pita(&mut o, P.0 + 180.0, P.1 + 158.0, 78.0, self.gotovo),
            Faza::Kraj => {
                sredina(&mut o, &self.meni, (P.0 + 50.0, P.1 + 179.0, 262.0, 31.0), 17.0, [0, 0, 0]);
                match &self.telefon {
                    Telefon::Ne => {}
                    Telefon::Pravi(d) => polje(&mut o, &format!("Pravim paket: {} %", (d * 100.0) as u32), (38.0, 249.0, 200.0)),
                    Telefon::Gotov(f) => {
                        polje(&mut o, f, (38.0, 249.0, 200.0));
                        natpis(&mut o, "Prebaci ga na telefon i otvori.", P.0 + 38.0, P.1 + 276.0, 15.0, [0, 110, 30]);
                    }
                }
            }
        }
        if let Some((d, (x, y, w, h), n)) = self.dugmad().into_iter().find(|d| Some(d.0) == self.pritisnuto) {
            if !n.is_empty() && !(d == Dugme::Napred && self.faza == Faza::Disk && self.disk != Disk::Dobar) {
                o.push(Crtez::Slika(format!("INST_D_{n}"), x + (w - 33.0) / 2.0, y + h - 33.0 - (w - 33.0) / 2.0, 33.0, 33.0, CELA));
            }
        }
        if let Some((p, _)) = &self.poruka {
            let q = (174.5, 232.0, 451.0, 135.0);
            let ime = match p {
                Poruka::GdeJe => "CD",
                Poruka::NijeOriginal => "NIJE",
                Poruka::Greska(_) => "GRESKA",
            };
            o.push(Crtez::Slika(format!("INST_{ime}"), q.0, q.1, q.2, q.3, CELA));
            if let Poruka::Greska(g) = p {
                pasus_u(&mut o, g, (q.0 + 232.0, q.1 + 14.0, 194.0, 106.0), 15.5, [0, 0, 0]);
            }
        }
        o
    }
}
/// Crvena pita na crnoj podlozi, kao pokazivac u originalu, nacrtana red po red.
fn pita(o: &mut Vec<Crtez>, cx: f32, cy: f32, r: f32, deo: f32) {
    let deo = deo.clamp(0.0, 1.0);
    let k = 0.5;
    let mut y = -r;
    while y < r {
        let s = (r * r - (y + k / 2.0).powi(2)).max(0.0).sqrt();
        o.push(Crtez::Boja([48, 0, 0], cx - s, cy + y, 2.0 * s, k));
        // popunjeni deo reda: tacke ciji je ugao od vrha, u smeru kazaljke, manji od `deo`
        let mut od = None;
        let mut x = -s;
        while x <= s + k {
            let u = ((x.atan2(-(y + k / 2.0))) / std::f32::consts::TAU).rem_euclid(1.0);
            let unutra = x <= s && u < deo;
            match (od, unutra) {
                (None, true) => od = Some(x),
                (Some(a), false) => {
                    o.push(Crtez::Boja([213, 0, 0], cx + a, cy + y, x.min(s) - a, k));
                    od = None;
                }
                _ => {}
            }
            x += k;
        }
        y += k;
    }
    sredina(o, &format!("{} %", (deo * 100.0) as u32), (cx - 40.0, cy - 16.0, 80.0, 32.0), 30.0, [255, 255, 255]);
}

#[cfg(test)]
mod testovi {
    use super::*;
    fn klik(i: &mut Instaler, d: Dugme) -> Vec<Radnja> {
        let p = i.dugmad().into_iter().find(|x| x.0 == d).unwrap().1;
        let (x, y) = (p.0 + p.2 / 2.0, p.1 + p.3 / 2.0);
        i.pritisak(x, y);
        i.scena();
        i.otpust(x, y);
        std::mem::take(&mut i.radnje)
    }
    #[test]
    fn bez_originala_nema_instalacije() {
        let mut i = Instaler::novi("/x".into(), "Meni".into());
        assert!(klik(&mut i, Dugme::Napred).is_empty() && i.faza == Faza::Folder);
        assert_eq!(klik(&mut i, Dugme::Napred), [Radnja::ProveriFolder("/x".into())]);
        i.folder_proveren(Some("pun je".into()));
        i.pritisak(0.0, 0.0);
        i.folder_proveren(None);
        assert_eq!(i.faza, Faza::Disk);
        // bez diska
        assert!(klik(&mut i, Dugme::Napred).is_empty() && i.faza == Faza::Disk && i.poruka.is_some());
        i.napred(3.1);
        assert!(i.poruka.is_none());
        // pogresan disk
        i.izabran_disk("/a.iso".into());
        assert_eq!(std::mem::take(&mut i.radnje), [Radnja::ProveriDisk("/a.iso".into())]);
        i.disk_proveren("/a.iso", Nalaz::Nije, false);
        i.napred(3.1);
        assert!(klik(&mut i, Dugme::Napred).is_empty() && i.faza == Faza::Disk);
        i.napred(3.1);
        // kucanje ponistava raniji nalaz i samo pokrece novu proveru
        i.izabran_disk("/b.iso".into());
        i.disk_proveren("/b.iso", Nalaz::Original, false);
        assert_eq!(i.disk, Disk::Dobar);
        i.tekst("x");
        assert!(matches!(i.disk, Disk::Kuca(_)));
        i.napred(1.0);
        assert_eq!(i.radnje.last(), Some(&Radnja::ProveriDisk("/b.isox".into())));
        // nedovrsena putanja ne sme da otvori prozorcic koji bi progutao ostatak kucanja
        i.disk_proveren("/b.isox", Nalaz::Nema, false);
        assert!(i.disk == Disk::Los(Nalaz::Nema) && i.poruka.is_none());
        i.taster(Taster::Brisi);
        i.tekst("x");
        i.napred(1.0);
        // zakasneo odgovor za staru putanju ne vazi
        i.disk_proveren("/b.iso", Nalaz::Original, false);
        assert_eq!(i.disk, Disk::Proverava);
        i.disk_proveren("/b.isox", Nalaz::Original, false);
        i.radnje.clear();
        assert!(klik(&mut i, Dugme::Napred).is_empty() && i.faza == Faza::Izdanje && !i.remake);
        klik(&mut i, Dugme::Remake);
        assert!(i.remake);
        assert_eq!(klik(&mut i, Dugme::Napred), [Radnja::Instaliraj]);
        assert!(i.remake);
        i.taster(Taster::Izlaz);
        assert!(i.radnje.is_empty(), "kopiranje se ne prekida na pola");
        i.faza = Faza::Kraj;
        assert_eq!(klik(&mut i, Dugme::Telefon), [Radnja::Telefon]);
        assert!([Dugme::Telefon, Dugme::Napred, Dugme::Prekid].into_iter().all(|d| klik(&mut i, d).is_empty()));
        i.telefon_gotov(Err("nema mesta".into()));
        assert!(i.poruka.is_some());
        i.pritisak(0.0, 0.0);
        i.telefon_gotov(Ok("/home/pera/a.apk".into()));
        i.scena();
        assert_eq!(klik(&mut i, Dugme::Napred), [Radnja::Pokreni]);
        assert_eq!(klik(&mut i, Dugme::Prekid), [Radnja::Izadji]);
    }
    /// KLIKERI_SCENE=fajl, za tools/pregled.py
    #[test]
    #[ignore]
    fn instaler_za_pregled() {
        let mut o = String::new();
        let mut i = Instaler::novi("/home/pera/.local/share/klikeri-igra".into(), "Meni > Igre > KlikeriS++".into());
        let mut slikaj = |i: &Instaler, k: &str| {
            o += &format!("# {k} original (800.0, 600.0)\n");
            i.scena().iter().for_each(|c| o += &format!("{c:?}\n"));
        };
        slikaj(&i, "pocetak");
        i.faza = Faza::Folder;
        slikaj(&i, "folder");
        i.faza = Faza::Disk;
        slikaj(&i, "trazi");
        i.poruka = Some((Poruka::GdeJe, 0.0));
        slikaj(&i, "gde");
        i.poruka = None;
        (i.original, i.disk) = ("/run/media/pera/KLIKERIS".into(), Disk::Dobar);
        slikaj(&i, "dobar");
        i.faza = Faza::Izdanje;
        slikaj(&i, "izdanje");
        (i.faza, i.gotovo) = (Faza::Radi, 0.37);
        slikaj(&i, "radi");
        i.faza = Faza::Kraj;
        slikaj(&i, "kraj");
        i.telefon = Telefon::Pravi(0.45);
        slikaj(&i, "telefon");
        i.telefon = Telefon::Gotov("/home/pera/Preuzimanja/KlikeriS++-2.0.0.apk".into());
        slikaj(&i, "telefon2");
        i.poruka = Some((Poruka::Greska("Disk je oštećen: ne može da se pročita P01_07.BMP i još 3. Obriši ga mekom krpom ili napravi ISO sliku, pa probaj ponovo.".into()), 0.0));
        slikaj(&i, "greska");
        std::fs::write(std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl"), o).unwrap();
    }
    #[test]
    fn pronadjen_disk_popunjava_polje() {
        let mut i = Instaler::novi("/x".into(), String::new());
        i.faza = Faza::Disk;
        i.disk_proveren("/run/media/a/KLIKERIS", Nalaz::Original, true);
        assert_eq!((i.disk, i.original.as_str()), (Disk::Dobar, "/run/media/a/KLIKERIS"));
    }
}
