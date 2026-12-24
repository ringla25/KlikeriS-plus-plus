//! Robot igra cele partije kroz isti ulaz kao covek (mis i tastatura) i proverava svaku sliku i zvuk.
use klikeri::igra::*;
use klikeri::pravila::*;
use std::collections::HashSet;
use std::path::PathBuf;

fn podaci() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data")
}
fn nova(ist: Istorija, seme: u64) -> Igra {
    let p = ucitaj_pitanja(&std::fs::read_to_string(podaci().join("pitanja.txt")).unwrap());
    Igra::nova(Katalog::ucitaj(&podaci()).unwrap(), p, ist, 20000, seme)
}
struct Robot {
    r: Slucaj,
    /// procenat tacnih odgovora
    znanje: usize,
    slike: HashSet<String>,
    zvuci: HashSet<String>,
    paneli: HashSet<String>,
    kraj: bool,
    sacuvano: usize,
}
impl Robot {
    fn new(seme: u64, znanje: usize) -> Self {
        Robot { r: Slucaj::new(seme + 77), znanje, slike: HashSet::new(), zvuci: HashSet::new(), paneli: HashSet::new(), kraj: false, sacuvano: 0 }
    }
    /// Klik na mesto iz originalnog rasporeda, gde god da je ono u trenutnom prikazu.
    fn klik(&mut self, g: &mut Igra, x: f32, y: f32) {
        let (x, y) = g.na_ekranu(x, y);
        g.mis(x, y);
        self.vidi(g);
        g.pritisak(x, y);
        self.vidi(g);
        g.otpust(x, y);
        g.mis(1.0, 598.0);
    }
    fn vidi(&mut self, g: &mut Igra) {
        for c in g.scena() {
            if let Crtez::Slika(i, _, _, w, h, d) = c {
                assert!(w != 0.0 && h > 0.0 || h == -1.0 || i == "UI_IMGSKALA", "{i} {w}x{h}");
                assert!(d.iter().all(|v| (0.0..=1.0).contains(v)));
                self.slike.insert(i);
            }
        }
        for d in g.dogadjaji.drain(..) {
            match d {
                Dogadjaj::Efekat(n) => {
                    self.zvuci.insert(format!("SFX{n}"));
                }
                Dogadjaj::Govor(s) | Dogadjaj::Snimak(s) | Dogadjaj::Najava(s) => {
                    self.zvuci.insert(s);
                }
                Dogadjaj::Sacuvaj => self.sacuvano += 1,
                Dogadjaj::Kraj => self.kraj = true,
                _ => {}
            }
        }
        self.paneli.insert(format!("{:?}", g.panel));
    }
    /// Jedan potez ako je igrac na redu.
    fn igraj(&mut self, g: &mut Igra) {
        let zna = self.r.br(100) < self.znanje;
        if !g.sakriven_prozor() {
            return self.klik(g, 230.0, 145.0); // zatvori rezultate
        }
        if g.unos_ukljucen {
            if self.r.br(100) >= self.znanje.max(60) {
                return; // pusta da istekne
            }
            let t = if zna { g.trenutno_pitanje().odgovor.split(';').next().unwrap().to_string() } else { "999".into() };
            t.chars().for_each(|c| g.taster(Taster::Slovo(c)));
            if self.r.br(2) == 0 {
                g.taster(Taster::Potvrda);
            } else {
                self.klik(g, 255.0, 560.0);
            }
        } else if g.panel == Panel::Izbor && g.dozvoljen_izbor {
            let i = self.r.br(9);
            self.klik(g, 222. + [56., 196., 340.][i % 3] + 50., 139. + [53., 165., 269.][i / 3] + 30.);
        } else if g.stavlja() {
            if self.r.br(2) == 0 {
                let (x, y) = (self.r.br(5), self.r.br(5));
                self.klik(g, 222. + [101., 173., 245., 315., 381.][x] + 16., 139. + [68., 125., 180., 236., 292.][y] + 16.);
            } else {
                let k = [Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole, Taster::Potvrda][self.r.br(5)];
                g.taster(k);
            }
        } else if g.panel == Panel::Slagalica && g.slag_otkljucana {
            if zna && self.r.br(40) == 0 {
                // skrati posao: jedan potez pre kraja
                g.slag = Slagalica([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 15]);
                self.klik(g, 222. + 228. + 3.5 * 55., 139. + 81. + 3.5 * 55.);
                assert!(g.slag.slozena());
            } else {
                let k = [Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole][self.r.br(4)];
                g.taster(k);
            }
        } else if g.panel == Panel::BumBam && g.sat_radi {
            let tacno = g.bb[g.bb_n - 1].2;
            let da = tacno == (self.r.br(100) < self.znanje.max(50));
            match self.r.br(3) {
                0 => g.taster(Taster::Slovo(if da { 'd' } else { 'n' })),
                1 => g.taster(if da { Taster::Levo } else { Taster::Desno }),
                _ => self.klik(g, 222. + 443., 139. + if da { 105. } else { 155. }),
            }
        }
    }
    /// Vraca virtuelno vreme jedne partije.
    fn partija(&mut self, g: &mut Igra) -> f64 {
        let od = g.t;
        while g.nivo != 6 {
            g.napred(0.2);
            self.igraj(g);
            self.vidi(g);
            assert!(g.t - od < 3.0 * 3600.0, "partija se zaglavila: nivo {} {:?} anim {:?}", g.nivo, g.panel, g.anim);
        }
        for _ in 0..400 {
            g.napred(0.2);
            self.vidi(g);
        }
        g.t - od
    }
}
fn partije(od: u64) {
    let mut slike = HashSet::new();
    let mut zvuci = HashSet::new();
    for seme in od..od + 10 {
        let znanje = [0, 30, 60, 90, 100][seme as usize % 5];
        let mut g = nova(Istorija::default(), seme);
        let mut b = Robot::new(seme, znanje);
        g.pocni(seme % 2 == 0);
        g.nacin = Nacin::SVI[seme as usize % 3].0;
        for krug in 0..3 {
            let traje = b.partija(&mut g);
            let p = *g.ist.partije.last().unwrap();
            println!("seme {seme} znanje {znanje}% : {p:?} za {:.0} min", traje / 60.0);
            assert_eq!(p[0], p[1..].iter().sum::<i32>());
            assert_eq!(p[0], g.prikaz);
            assert!(p[1..].iter().all(|x| *x >= 0), "{p:?}");
            assert!(p[1] >= if znanje == 100 { 25 } else { 0 });
            assert_eq!(b.sacuvano, krug + 1);
            assert_eq!(g.ist, Istorija::citaj(&g.ist.pisi()));
            b.klik(&mut g, 770.0, 160.0); // Ponovo
            assert_eq!((g.nivo, g.prikaz), (6, 0));
            g.napred(0.2);
        }
        assert_eq!(b.paneli.len(), 7);
        slike.extend(b.slike);
        zvuci.extend(b.zvuci);
    }
    for i in &slike {
        assert!(podaci().join(format!("img/{i}.png")).exists(), "nema slike {i}");
    }
    for z in &zvuci {
        assert!(podaci().join(format!("zvuk/{z}.kla")).exists(), "nema zvuka {z}");
    }
    println!("razlicitih slika {} i zvukova {}", slike.len(), zvuci.len());
}
#[test]
fn cele_partije_a() {
    partije(0);
}
#[test]
fn cele_partije_b() {
    partije(100);
}
#[test]
fn cele_partije_c() {
    partije(205);
}

#[test]
fn sva_pitanja_imaju_slike_i_zvuk() {
    let g = nova(Istorija::default(), 1);
    let ima = |s: String| assert!(podaci().join(&s).exists(), "nema {s}");
    for p in &g.pitanja {
        let (n, o) = (p.nivo, format!("{:02}_{:02}", p.kategorija, p.broj));
        if n == 5 {
            ima(format!("img/N5_P{:02}.png", p.kategorija));
            continue;
        }
        ["P", "S", "R"].iter().for_each(|v| ima(format!("img/N{n}_{v}{o}.png")));
        if p.ponudjeni {
            ima(format!("img/N{n}_O{o}.png"));
        }
        ima(format!("zvuk/N{n}_P{o}.kla"));
        if p.komentar > 0 {
            ima(format!("img/KOMENT_K{:02}.png", p.komentar));
        }
    }
    assert_eq!(g.kat.bumbam.len(), 181);
    assert_eq!(g.kat.mozaika, 10);
    assert_eq!(g.pitanja.len(), 375);
    for (k, q, _) in &g.kat.bumbam {
        ima(format!("zvuk/N3_A{k:02}_{q:02}.kla"));
    }
    assert_eq!(g.kat.anim.len(), 122);
    assert_eq!(g.kat.anim.values().map(|v| v.len()).sum::<usize>(), 241);
}

/// Nasumicno lupanje po svemu u svakom trenutku: igra ne sme da pukne niti da se zaglavi.
#[test]
fn majmun() {
    for seme in 0..60 {
        let mut g = nova(Istorija::default(), seme);
        let mut b = Robot::new(seme, 70);
        g.pocni(true);
        g.nacin = Nacin::SVI[seme as usize % 3].0;
        let mut r = Slucaj::new(seme ^ 0xabc);
        for _ in 0..4000 {
            g.napred(r.br(100) as f64 / 40.0);
            match r.br(12) {
                0 => g.taster([Taster::Levo, Taster::Dole, Taster::Potvrda, Taster::Brisi, Taster::Razmak, Taster::Slovo('đ')][r.br(6)]),
                1 | 2 => {
                    let (x, y) = (r.br(800) as f32, r.br(600) as f32);
                    // sve sem dugmeta za izlaz
                    if x < 750.0 || y > 60.0 {
                        b.klik(&mut g, x, y);
                    }
                }
                3 => g.mis(r.br(800) as f32, r.br(600) as f32),
                4 => g.pritisak(770.0, 320.0),
                5 => g.otpust(770.0, 320.0),
                6 if r.br(60) == 0 => b.klik(&mut g, 770.0, 160.0),
                _ => b.igraj(&mut g),
            }
            b.vidi(&mut g);
            if b.kraj {
                break;
            }
        }
        // posle svega mora da moze da se zavrsi partija
        if !g.izlazi {
            g.mini_prozor(false);
            b.partija(&mut g);
        }
    }
}

#[test]
fn izlaz_i_uvod() {
    let mut g = nova(Istorija::default(), 5);
    g.pocni(true);
    assert!(g.u_uvodu());
    g.taster(Taster::Izlaz);
    assert!(g.u_uvodu());
    g.taster(Taster::Izlaz);
    assert!(!g.u_uvodu());
    assert_eq!(g.anim, Some(1));
    g.napred(100.0);
    assert_eq!((g.nivo, g.panel), (1, Panel::Izbor));
    g.taster(Taster::Izlaz);
    g.napred(3.0);
    assert_eq!(g.dogadjaji.last(), Some(&Dogadjaj::Kraj));
}

/// Mini igra zamrzava glavnu: ni sat ni voditelj ne smeju da se pomere dok je otvorena.
#[test]
fn mini_igra_zaustavlja_glavnu() {
    for (n, _) in Nacin::SVI {
        let mut g = nova(Istorija::default(), 9);
        let mut b = Robot::new(9, 100);
        g.pocni(false);
        g.nacin = n;
        while !g.unos_ukljucen || !g.sat_radi {
            g.napred(0.2);
            if g.panel == Panel::Izbor {
                b.igraj(&mut g);
            }
        }
        g.napred(1.3);
        let (sek, anim, t) = (g.sekunde, g.anim, g.t);
        b.klik(&mut g, 770.0, 240.0);
        assert!(g.mini_otvoren, "{n:?}");
        g.napred(500.0);
        assert_eq!((g.sekunde, g.anim, g.t), (sek, anim, t));
        // prva ikona, pa jedan potez na kuli: leva -> srednja
        b.klik(&mut g, 222. + 80., 139. + 90.);
        assert_eq!(g.mini.igra, Some(0));
        b.klik(&mut g, 222. + 32. + 0.84 * 100., 139. + 58. + 0.84 * 220.);
        b.klik(&mut g, 222. + 32. + 0.84 * 262., 139. + 58. + 0.84 * 160.);
        assert_eq!((g.mini.potezi, g.mini.s[0]), (1, 1));
        g.taster(Taster::Izlaz);
        g.taster(Taster::Izlaz);
        assert!(!g.mini_otvoren);
        g.napred(3.0);
        assert!(g.sekunde < sek);
    }
}
/// Dugme za prikaz ide u krug i svako dugme se pogadja u svakom prikazu.
#[test]
fn prikazi_u_krug() {
    let mut g = nova(Istorija::default(), 4);
    let mut b = Robot::new(4, 100);
    g.pocni(false);
    for ocekivano in [Nacin::Razvuceno, Nacin::Siroko, Nacin::Original] {
        b.klik(&mut g, 770.0, 410.0);
        assert_eq!(g.nacin, ocekivano);
        assert_eq!(Nacin::iz(g.nacin.ime()), Some(g.nacin));
        b.klik(&mut g, 770.0, 320.0);
        assert!(!g.sakriven_prozor(), "Rezultati {ocekivano:?}");
        b.klik(&mut g, 300.0, 200.0);
        assert!(g.sakriven_prozor());
    }
}
/// Svako pitanje, staro ili novo, u istoj kategoriji nosi isto: isto vreme, iste poene i isti broj klikera.
#[test]
fn nova_pitanja_vrede_isto_kao_stara() {
    let sva = nova(Istorija::default(), 1).pitanja.clone();
    let iz = |n: u8, k: u8| sva.iter().filter(|p| p.nivo == n && p.kategorija == k).cloned().collect::<Vec<_>>();
    let krugova = (1..=9).flat_map(|k| [iz(1, k).len(), iz(4, k).len()]).max().unwrap();
    let vidjeno = std::sync::Mutex::new(HashSet::new());
    let poeni = |g: &Igra| g.opis().split("poeni=").nth(1).unwrap().split(' ').next().unwrap().parse::<i32>().unwrap();
    std::thread::scope(|s| {
        for nit in 0..3 {
            let (iz, sva, vidjeno) = (&iz, &sva, &vidjeno);
            s.spawn(move || {
                for krug in (nit..krugova).step_by(3) {
                    let mut g = nova(Istorija::default(), krug as u64);
                    g.pitanja = [1u8, 4].iter().flat_map(|n| (1..=9).map(|k| iz(*n, k)[krug % iz(*n, k).len()].clone())).collect();
                    g.pitanja.extend(sva.iter().filter(|p| p.nivo == 5).cloned());
                    let mut b = Robot::new(krug as u64, 100);
                    g.pocni(false);
                    let mut ceka: Option<(u8, u8, u16, i32)> = None;
                    while g.nivo != 5 {
                        g.napred(0.1);
                        if g.panel == Panel::Pitanje && g.unos_ukljucen && ceka.is_none() {
                            let p = g.trenutno_pitanje().clone();
                            assert_eq!(g.sekunde, 10 + 10 * ((p.kategorija as i32 - 1) / 2 + 1), "{p:?}");
                            ceka = Some((p.nivo, p.kategorija, p.broj as u16, poeni(&g)));
                        }
                        if let Some((n, k, br, pre)) = ceka {
                            let sad = poeni(&g);
                            if sad != pre {
                                let grupa = (k as i32 - 1) / 2 + 1;
                                assert_eq!(sad - pre, grupa * if n == 4 { 2 } else { 1 }, "nivo {n} kategorija {k} broj {br}");
                                vidjeno.lock().unwrap().insert((n, k, br));
                                ceka = None;
                            }
                        }
                        b.igraj(&mut g);
                        b.vidi(&mut g);
                    }
                }
            });
        }
    });
    let v = vidjeno.into_inner().unwrap();
    println!("odigrano pitanja: {} u {krugova} krugova", v.len());
    for p in sva.iter().filter(|p| p.nivo != 5) {
        assert!(v.contains(&(p.nivo, p.kategorija, p.broj as u16)), "nije odigrano {p:?}");
    }

}

/// Pregled za oko: po jedna scena od svake vrste ekrana, u sva tri prikaza. Crta ih tools/pregled.py.
/// KLIKERI_SCENE=fajl cargo test --release --test bot -- --ignored scene_za_pregled
#[test]
#[ignore]
fn scene_za_pregled() {
    use std::fmt::Write;
    let mut ima = HashSet::new();
    let mut o = String::new();
    for seme in 0..4 {
        let mut g = nova(Istorija::default(), seme);
        let mut b = Robot::new(seme, 90);
        g.pocni(false);
        while g.nivo != 6 {
            g.napred(0.2);
            b.igraj(&mut g);
            b.vidi(&mut g);
            let vrsta = if g.panel == Panel::Pitanje || g.panel == Panel::Pet { g.trenutno_pitanje().odgovor.len() % 2 } else { 0 };
            let k = format!("{}-{:?}-{}-{}-{}", g.nivo, g.panel, g.unos_ukljucen as u8, g.stavlja() as u8, vrsta);
            if g.t > 20.0 && ima.insert(k.clone()) {
                for (n, ime) in Nacin::SVI {
                    let pre = std::mem::replace(&mut g.nacin, n);
                    writeln!(o, "# {k} {ime} {:?}", n.platno()).unwrap();
                    g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
                    g.nacin = pre;
                }
            }
        }
    }
    let f = std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl");
    std::fs::write(f, o).unwrap();
}
