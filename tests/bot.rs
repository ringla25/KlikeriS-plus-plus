//! Robot igra cele partije kroz isti ulaz kao covek (mis i tastatura) i proverava svaku sliku i zvuk.
use klikeri::disk::Izvori;
use klikeri::igra::*;
use klikeri::pravila::*;
use std::collections::HashSet;

fn podaci() -> &'static Izvori {
    static I: std::sync::OnceLock<Izvori> = std::sync::OnceLock::new();
    I.get_or_init(Izvori::za_probu)
}
fn ima_sliku(i: &str) {
    assert!(podaci().velicina(i).is_some(), "nema slike {i}");
}
fn ima_zvuk(z: &str) {
    static T: std::sync::OnceLock<std::collections::HashMap<String, f64>> = std::sync::OnceLock::new();
    // pitanja dodata posle verzije 1.1.0 nemaju glas, samo slova
    let bez_glasa = {
        let s = z.replace("N3_A", "N3_");
        (z.contains("_P") || z.starts_with("N3_A")) && ![s.clone(), format!("{s}_0"), format!("{s}_1")].iter().any(|i| podaci().sa_originala(i))
    };
    assert!(bez_glasa || T.get_or_init(|| podaci().trajanja()).contains_key(z), "nema zvuka {z}");
}
fn nova(ist: Istorija, seme: u64) -> Igra {
    let iz = podaci();
    Igra::nova(Katalog::ucitaj(iz), iz.pitanja(), ist, 20000, seme)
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
                self.slike.insert(i.split('@').next().unwrap().into());
            }
        }
        for d in g.dogadjaji.drain(..) {
            match d {
                Dogadjaj::Efekat(n) => {
                    self.zvuci.insert(format!("SFX{n}"));
                }
                Dogadjaj::Govor(s) | Dogadjaj::Snimak(s) | Dogadjaj::Najava(s) | Dogadjaj::Lice(s) => {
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
        if g.moze_da_preskoci() && self.r.br(3) == 0 {
            if self.r.br(2) == 0 {
                g.taster(Taster::Preskoci);
            } else {
                self.klik(g, 591., 563.);
            }
            return self.vidi(g);
        }
        if g.pauza {
            g.taster(Taster::Slovo('P'));
            assert!(!g.pauza);
            return self.vidi(g);
        }
        let zna = self.r.br(100) < self.znanje;
        if g.mini_otvoren || g.podesava {
            // preko table je otvoren prozor: nekad ga zatvori, nekad klikce po njemu
            if self.r.br(3) == 0 {
                g.taster(Taster::Izlaz);
            } else {
                let (x, y) = (222. + self.r.br(518) as f32, 139. + self.r.br(390) as f32);
                self.klik(g, x, y);
            }
            return;
        }
        if !g.sakriven_prozor() {
            return self.klik(g, 230.0, 145.0); // zatvori rezultate
        }
        if g.lista_otvorena() {
            return g.taster(Taster::Izlaz);
        }
        if g.unos_ukljucen {
            if self.r.br(100) >= self.znanje.max(60) {
                return; // pusta da istekne
            }
            if let Some(p) = g.ponudjeni() {
                // dugme se klikne, ili se izabere strelicama
                let tacan = klikeri::ponuda::izabran(&g.trenutno_pitanje().slovo).unwrap();
                let i = if zna { tacan } else { (tacan + 1 + self.r.br(3)) % 4 };
                assert!(!p[i].is_empty() && !g.trazi_tekst());
                if self.r.br(2) == 0 {
                    let m = klikeri::ponuda::mesto(i);
                    self.klik(g, 222. + m.0 + m.2 / 2., 139. + m.1 + m.3 / 2.);
                } else {
                    (0..=i).for_each(|_| g.taster(Taster::Dole));
                    self.vidi(g);
                    g.taster(Taster::Potvrda);
                }
                assert!(!g.unos_ukljucen, "odgovor {} nije primljen", p[i]);
                return;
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
            // preko slagalice moze da stoji drugi ekran; tada klik nije njen
            if zna && !(g.drustvo_otvoreno || g.mini_otvoren || g.podesava) && self.r.br(40) == 0 {
                // skrati posao: jedan potez pre kraja
                g.slag = Slagalica([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 15]);
                self.klik(g, 222. + 228. + 3.5 * 55., 139. + 81. + 3.5 * 55.);
                assert!(g.slag.slozena());
            } else {
                let k = [Taster::Levo, Taster::Desno, Taster::Gore, Taster::Dole, Taster::Slovo('w'), Taster::Slovo('A'), Taster::Slovo('s'), Taster::Slovo('D')][self.r.br(8)];
                g.taster(k);
            }
        } else if g.panel == Panel::BumBam && g.sat_radi {
            let tacno = g.bb[g.bb_n - 1].2;
            let da = tacno == (self.r.br(100) < self.znanje.max(50));
            match self.r.br(3) {
                0 => g.taster(Taster::Slovo(if da { ['d', 'Y'] } else { ['n', 'x'] }[self.r.br(2)])),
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
        g.op.prikaz = Nacin::SVI[seme as usize % 3].0;
        g.op.preskoci = seme % 2 == 1;
        g.op.obrnute_strelice = seme % 4 == 1;
        g.op.crt = (seme % 7) as u8;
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
            // svaka druga partija upisuje ime, ostale odmah krecu ispocetka
            let na_listi = g.mini.liste.lista("kviz").len();
            if krug == 1 && p[0] > 0 && !podaci().remake {
                "Ćira".chars().for_each(|c| g.taster(Taster::Slovo(c)));
                b.vidi(&mut g);
                g.taster(Taster::Potvrda);
                b.vidi(&mut g);
                assert!(g.mini.liste.lista("kviz").iter().any(|u| u.ime == "Ćira" && u.rezultat == p[0] as u32));
            }
            b.klik(&mut g, 770.0, 160.0); // Ponovo
            assert_eq!(g.mini.liste.lista("kviz").len(), na_listi + (p[0] > 0 && !podaci().remake) as usize);
            assert_eq!((g.nivo, g.prikaz), (6, 0));
            g.napred(0.2);
        }
        assert_eq!(b.paneli.len(), 7);
        slike.extend(b.slike);
        zvuci.extend(b.zvuci);
    }
    for i in &slike {
        ima_sliku(i);
    }
    for z in &zvuci {
        ima_zvuk(z);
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
    let ima = |s: String| ima_sliku(&s);
    for p in &g.pitanja {
        let (n, o) = (p.nivo, format!("{:02}_{:02}", p.kategorija, p.broj));
        if n == 5 {
            ima(format!("N5_P{:02}", p.kategorija));
            continue;
        }
        ["P", "S", "R"].iter().for_each(|v| ima(format!("N{n}_{v}{o}")));
        if p.ponudjeni {
            ima(format!("N{n}_O{o}"));
        }
        // nova pitanja u javnom paketu nemaju glas
        if podaci().sa_originala(&format!("N{n}_P{o}")) {
            ima_zvuk(&format!("N{n}_P{o}"));
        }
        if p.komentar > 0 {
            ima(format!("KOMENT_K{:02}", p.komentar));
        }
    }
    let licni = podaci().ima("img");
    let ocekivano = if podaci().remake { (131, 5, 239) } else if licni { (181, 15, 408) } else { (g.kat.bumbam.len().max(150), g.kat.mozaika.max(10), g.pitanja.len().max(330)) };
    assert_eq!((g.kat.bumbam.len(), g.kat.mozaika, g.pitanja.len()), ocekivano);
    let manila = g.kat.bumbam.iter().find(|t| (t.0, t.1) == (7, 5));
    assert_eq!(manila.map(|t| t.2), manila.map(|_| !podaci().remake), "Manila jeste glavni grad Filipina");
    for t in &g.kat.bumbam {
        ima(klikeri::igra::slika_tvrdnje(*t));
    }
    for (k, q, _) in &g.kat.bumbam {
        if podaci().sa_originala(&format!("N3_{k:02}_{q:02}_0")) || podaci().sa_originala(&format!("N3_{k:02}_{q:02}_1")) {
            ima_zvuk(&format!("N3_A{k:02}_{q:02}"));
        }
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
        g.op.prikaz = Nacin::SVI[seme as usize % 3].0;
        g.op.preskoci = seme % 2 == 0;
        let mut r = Slucaj::new(seme ^ 0xabc);
        for _ in 0..4000 {
            g.napred(r.br(100) as f64 / 40.0);
            match r.br(13) {
                0 => g.taster([Taster::Levo, Taster::Dole, Taster::Potvrda, Taster::Brisi, Taster::Razmak, Taster::Slovo('đ')][r.br(6)]),
                1 | 2 => {
                    let (x, y) = (r.br(800) as f32, r.br(600) as f32);
                    // sve sem dugmeta za izlaz
                    if x < 750.0 || y > 60.0 {
                        b.klik(&mut g, x, y);
                    }
                }
                3 => g.mis(r.br(800) as f32, r.br(600) as f32),
                12 => g.taster(Taster::Preskoci),
                4 => g.pritisak(770.0, 320.0),
                5 => g.otpust(770.0, 320.0),
                6 if r.br(60) == 0 => b.klik(&mut g, 770.0, 160.0),
                7 if r.br(30) == 0 => g.drustvo_prozor(false),
                _ => b.igraj(&mut g),
            }
            b.vidi(&mut g);
            if b.kraj {
                break;
            }
        }
        // posle svega mora da moze da se zavrsi partija
        if !g.izlazi {
            g.drustvo_prozor(false);
            g.mini_prozor(false);
            g.podesavanja(false);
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
        g.op.prikaz = n;
        while !g.unos_ukljucen || !g.sat_radi {
            g.napred(0.2);
            if g.panel == Panel::Izbor {
                b.igraj(&mut g);
            }
        }
        g.napred(1.3);
        let (sek, anim, t) = (g.sekunde, g.anim, g.t);
        b.klik(&mut g, 770.0, 240.0);
        assert_eq!(g.mini_otvoren, !podaci().remake, "{n:?}");
        if podaci().remake {
            continue;
        }
        g.napred(500.0);
        assert_eq!((g.sekunde, g.anim, g.t), (sek, anim, t));
        // prva ikona, pa jedan potez na kuli: leva -> srednja
        b.klik(&mut g, 222. + 73., 139. + 85.);
        assert_eq!(g.mini.igra, g.kat.mini.first().copied());
        if g.kat.mini[0] > 0 {
            continue; // potezi ispod su za kulu, a nje nema bez licnog paketa
        }
        // raspored je svaki put drugi, pa se proba dok neki potez ne prodje
        for (iz, na) in [(100., 262.), (262., 100.), (100., 424.), (424., 100.), (262., 424.), (424., 262.)] {
            if g.mini.rezultat() == 0 {
                [iz, na].iter().for_each(|x| b.klik(&mut g, 222. + 34. + 0.72 * x, 139. + 58. + 0.72 * 220.));
            }
        }
        assert_eq!(g.mini.rezultat(), 1);
        g.taster(Taster::Izlaz);
        g.taster(Taster::Izlaz);
        assert!(!g.mini_otvoren);
        g.napred(3.0);
        assert!(g.sekunde < sek);
    }
}
/// Podesavanja se otvaraju u svakom prikazu, zaustavljaju glavnu igru i menjaju prikaz.
#[test]
fn podesavanja_rade_u_svakom_prikazu() {
    let mut g = nova(Istorija::default(), 4);
    let mut b = Robot::new(4, 100);
    g.pocni(false);
    // otvori karticu u kojoj je red, pa klikni u njegovo polje
    let red = |g: &mut Igra, b: &mut Robot, x: f32, r: usize| {
        let (k, y) = klikeri::opcije::mesto_reda(&g.op, r).unwrap();
        let (a, c) = klikeri::opcije::sredina_kartice(k);
        b.klik(g, 222. + a, 139. + c);
        b.klik(g, 222. + x, 139. + y);
    };
    for ocekivano in [Nacin::Razvuceno, Nacin::Siroko, Nacin::Original] {
        b.klik(&mut g, 770.0, 410.0);
        assert!(g.podesava);
        let t = g.t;
        g.napred(100.0);
        assert_eq!(g.t, t);
        red(&mut g, &mut b, 380., 0);
        assert_eq!(g.op.prikaz, ocekivano);
        assert_eq!(Nacin::iz(g.op.prikaz.ime()), Some(g.op.prikaz));
        // klizac muzike do kraja i do nule
        for (x, j) in [(460., 10), (302., 0)] {
            red(&mut g, &mut b, x, 6);
            assert_eq!(g.op.jacine[2], j);
        }
        let pre = g.op.grafika;
        red(&mut g, &mut b, 380., 3);
        let koliko = g.kat.grafika + 1;
        assert_eq!(g.op.grafika, (pre.min(koliko - 1) + 1) % koliko);
        let pre = g.op.preskoci;
        red(&mut g, &mut b, 380., 7);
        assert_ne!(g.op.preskoci, pre);
        // dugme za rezultate zatvara podesavanja i otvara svoj prozor
        b.klik(&mut g, 770.0, 320.0);
        assert!(!g.podesava && !g.sakriven_prozor(), "Rezultati {ocekivano:?}");
        b.klik(&mut g, 300.0, 200.0);
        assert!(g.sakriven_prozor());
    }
    b.klik(&mut g, 770.0, 410.0);
    b.klik(&mut g, 222. + 100., 139. + 332.);
    assert_eq!(g.op, klikeri::opcije::Opcije { krupno: false, ima_ai_glas: g.op.ima_ai_glas, ..klikeri::opcije::Opcije::za(g.op.grafika_do, if podaci().remake { 0 } else { 4 }) });
    b.klik(&mut g, 222. + 428., 139. + 332.);
    assert!(!g.podesava);
    for i in &b.slike {
        ima_sliku(i);
    }
}
/// Sa ukljucenim dugmetom jedan pritisak vodi pravo do odgovaranja; bez njega taster ne radi nista.
#[test]
fn preskakanje_vodi_do_odgovora() {
    for ukljuceno in [false, true] {
        for seme in 0..30 {
            let mut g = nova(Istorija::default(), seme);
            let mut b = Robot::new(seme, 100);
            g.pocni(false);
            while g.panel != Panel::Pitanje {
                g.napred(0.2);
                b.igraj(&mut g);
                b.vidi(&mut g);
            }
            g.op.preskoci = ukljuceno;
            let t = g.t;
            g.taster(Taster::Preskoci);
            assert_eq!(g.unos_ukljucen, ukljuceno, "seme {seme} {}", g.opis());
            assert_eq!(g.t, t);
            b.vidi(&mut g);
            if ukljuceno {
                // vreme krece od pune vrednosti i broji se kao i inace
                let s = g.sekunde;
                g.napred(2.5);
                assert!(g.sekunde < s && g.sekunde >= s - 3, "{s} {}", g.sekunde);
                b.partija(&mut g);
            }
        }
    }
}
/// Obrnute strelice i W A S D pomeraju istu plocicu kao i odgovarajuca strelica.
#[test]
fn tasteri_slagalice() {
    let parovi = [(Taster::Levo, 'a', Taster::Desno), (Taster::Desno, 'D', Taster::Levo), (Taster::Gore, 'w', Taster::Dole), (Taster::Dole, 'S', Taster::Gore)];
    let mut g = nova(Istorija::default(), 3);
    let mut b = Robot::new(3, 60);
    g.pocni(false);
    while !(g.panel == Panel::Slagalica && g.slag_otkljucana) {
        g.napred(0.2);
        b.igraj(&mut g);
        b.vidi(&mut g);
    }
    let sred = Slagalica([1, 2, 3, 4, 5, 0, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
    let mut posle = |t: Taster, obrnuto: bool| {
        g.slag = Slagalica(sred.0);
        g.op.obrnute_strelice = obrnuto;
        g.taster(t);
        g.slag.0
    };
    for (strelica, slovo, suprotna) in parovi {
        let o = posle(strelica, false);
        assert_ne!(o, sred.0);
        assert_eq!(o, posle(Taster::Slovo(slovo), false));
        assert_eq!(o, posle(suprotna, true));
        assert_ne!(o, posle(strelica, true));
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
            if g.unos_ukljucen && ima.insert("pauza".into()) {
                let i = g.pitanja.iter().position(|p| (p.nivo, p.kategorija, p.broj) == (1, 4, 23));
                if let (Some(i), Panel::Pitanje) = (i, g.panel) {
                    g.mesta.iter_mut().for_each(|m| m.pitanje = i);
                }
                for (n, ime) in Nacin::SVI {
                    g.op.prikaz = n;
                    let (x, y) = if n == Nacin::Siroko { (-1.0, -1.0) } else { (108.0, 497.0) };
                    g.mis(x, y);
                    for p in [false, true] {
                        g.pauziraj(p);
                        writeln!(o, "# {}zad {ime} {:?}", if p { "pauza" } else { "" }, n.platno()).unwrap();
                        g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
                    }
                    g.pauziraj(false);
                }
                g.op.prikaz = Nacin::Original;
            }
            if g.t > 20.0 && ima.insert(k.clone()) {
                for (n, ime) in Nacin::SVI {
                    let pre = std::mem::replace(&mut g.op.prikaz, n);
                    writeln!(o, "# {k} {ime} {:?}", n.platno()).unwrap();
                    g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
                    g.op.prikaz = pre;
                }
            }
        }
        if seme == 0 {
            (0..60).for_each(|_| g.napred(0.2));
            let mut dodaj = |g: &Igra, k: &str| {
                writeln!(o, "# {k} original {:?}", g.op.prikaz.platno()).unwrap();
                g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
            };
            g.op.prikaz = Nacin::Original;
            "Žika".chars().for_each(|c| g.taster(Taster::Slovo(c)));
            dodaj(&g, "upis");
            g.taster(Taster::Potvrda);
            dodaj(&g, "lista");
            b.klik(&mut g, 772., 324.);
            dodaj(&g, "nagrada");
        }
    }
    let f = std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl");
    std::fs::write(f, o).unwrap();
}

#[test]
fn svaki_zvuk_se_cita_i_nije_tih() {
    let mut n = 0;
    for (ime, traje) in podaci().trajanja() {
        let x = podaci().zvuk(&ime).unwrap_or_else(|| panic!("{ime} ne moze da se procita"));
        let vrh = x.iter().map(|u| (*u as f32).abs()).fold(0., f32::max);
        let sek = x.len() as f32 / 48000.0;
        assert!((sek - traje as f32).abs() < 0.3, "{ime}: {sek} s, a u zaglavlju pise {traje}");
        assert!(vrh > 0., "{ime} je potpuno tih");
        assert!(sek > 0.02 && (!ime.starts_with('N') || (0.5..60.).contains(&sek)), "{ime} traje {sek} s");
        n += 1;
    }
    assert!(n > 600, "samo {n} zvukova");
}

/// Po jedna scena iz svake faze igre u drustvu, za oko. KLIKERI_SCENE=fajl, crta ih tools/pregled.py.
#[test]
#[ignore]
fn drustvo_za_pregled() {
    use klikeri::partija::Faza;
    use std::fmt::Write;
    let mut o = String::new();
    for (igraca, n) in [(5, Nacin::Original), (3, Nacin::Siroko), (1, Nacin::Siroko)] {
        let mut dodaj = |g: &Igra, k: &str| {
            writeln!(o, "# {k}{igraca} {} {:?}", n.ime(), n.platno()).unwrap();
            g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
        };
        let mut g = nova(Istorija::default(), 3 + igraca as u64);
        g.op.prikaz = n;
        g.pocni(false);
        let mut b = Robot::new(3, 50);
        dodaj(&g, "kviz");
        b.klik(&mut g, 773.0, 412.0);
        dodaj(&g, "podesi");
        b.klik(&mut g, 773.0, 240.0);
        dodaj(&g, "mini");
        b.klik(&mut g, 773.0, 95.0);
        g.drustvo.igraci = (0..igraca).map(|i| (["Žika", "Đorđe", "Milica", "Ćira", "Pera"][i].into(), i as u8 + 1)).collect();
        dodaj(&g, "ulaz");
        g.taster(Taster::Potvrda);
        let mut ima = HashSet::new();
        for k in 0..60000 {
            let Some(p) = g.drustvo.p.as_ref() else {
                let (x, y) = (222. + b.r.br(500) as f32, 139. + b.r.br(380) as f32);
                b.klik(&mut g, x, y);
                continue;
            };
            let f = p.faza;
            let koliko = p.otvorenih();
            if (k % 7 == 6) && (ima.insert(format!("{f:?}")) || koliko > 6 && matches!(f, Faza::Izbor | Faza::Postavlja) && ima.insert(format!("{f:?}2"))) {
                dodaj(&g, &format!("{f:?}"));
            }
            if f == Faza::Kraj {
                break;
            }
            if f == Faza::Zadatak && b.r.br(3) > 0 {
                g.drustvo.p.as_mut().unwrap().za_probu_resi();
            } else {
                let (x, y) = (222. + b.r.br(500) as f32, 179. + b.r.br(315) as f32);
                b.klik(&mut g, x, y);
            }
            g.napred(0.4);
        }
    }
    std::fs::write(std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl"), o).unwrap();
}

/// Cele partije za jednog do pet igraca kroz pravi mis i tastaturu, sa proverom svake slike i zvuka.
fn drustvo(igraca: usize, duzina: usize, prikaz: Nacin, seme: u64) -> Igra {
    use klikeri::partija::Faza;
    let mut g = nova(Istorija::default(), seme);
    g.op.prikaz = prikaz;
    g.pocni(false);
    let mut b = Robot::new(seme, 50);
    b.klik(&mut g, 773.0, 95.0);
    assert!(g.drustvo_otvoreno, "dugme ne otvara igru");
    g.drustvo.igraci = (0..igraca).map(|i| (["Ana", "Bane", "Žika Šarenica", "", "Đorđe"][i].to_string(), i as u8 + 1)).collect();
    g.drustvo.duzina = duzina;
    g.drustvo.kazna = seme % 2 == 0;
    let p = |x: f32, y: f32| (222.0 + x, 139.0 + y);
    let (x, y) = p(390.0, 170.0);
    b.klik(&mut g, x, y);
    assert!(g.drustvo.p.is_some(), "partija nije pocela");
    let mut koraka = 0;
    let mut vidjeno = HashSet::new();
    while let Some(f) = g.drustvo.p.as_ref().map(|p| p.faza) {
        koraka += 1;
        assert!(koraka < 60_000, "zaglavljeno u {f:?}");
        vidjeno.insert(format!("{f:?}"));
        if f == Faza::Kraj {
            break;
        }
        match f {
            Faza::Redosled | Faza::Najava | Faza::Ishod => g.taster(Taster::Potvrda),
            Faza::Nudi if b.r.br(2) == 0 => {
                let (x, y) = p(320.0, 230.0);
                b.klik(&mut g, x, y);
            }
            Faza::Nudi => g.taster(Taster::Potvrda),
            Faza::Zadatak if b.r.br(12) == 0 => {
                // odustajanje dugmetom, na sva mesta na kojima moze da stoji
                for q in [(457.0, 253.0), (63.0, 335.0), (418.0, 422.0)] {
                    let (x, y) = p(q.0, q.1);
                    b.klik(&mut g, x, y);
                }
            }
            // nasumican igrac tesko resi nesto, pa mu se svaki cas prizna resenje
            Faza::Zadatak if b.r.br(8) == 0 => g.drustvo.p.as_mut().unwrap().za_probu_resi(),
            Faza::Zadatak if b.r.br(4) == 0 => {
                let k = [Taster::Levo, Taster::Desno, Taster::Dole, Taster::Slovo('a'), Taster::Slovo('1'), Taster::Potvrda, Taster::Brisi][b.r.br(7)];
                g.taster(k);
            }
            _ => {
                let (x, y) = p(b.r.br(500) as f32, 40.0 + b.r.br(395) as f32);
                b.klik(&mut g, x, y);
            }
        }
        b.vidi(&mut g);
        g.napred([0.05, 0.4, 3.0][b.r.br(3)]);
        b.vidi(&mut g);
    }
    for s in &b.slike {
        ima_sliku(s);
    }
    for z in &b.zvuci {
        ima_zvuk(z);
    }
    let q = g.drustvo.p.as_ref().unwrap();
    assert!(q.polja.iter().all(|z| z.otvoreno) && vidjeno.contains("Postavlja"), "{vidjeno:?}");
    assert_eq!(b.sacuvano, 0, "igra vise igraca ne sme da dira rezultate kviza");
    g
}
#[test]
fn drustvo_cele_partije_a() {
    if podaci().remake {
        return;
    }
    drustvo(2, 6, Nacin::Original, 11);
    drustvo(5, 3, Nacin::Siroko, 12);
}
#[test]
fn drustvo_cele_partije_b() {
    if podaci().remake {
        return;
    }
    drustvo(3, 4, Nacin::Siroko, 13);
    drustvo(4, 3, Nacin::Original, 14);
}
#[test]
fn drustvo_za_jednog_ide_na_listu() {
    if podaci().remake {
        return;
    }
    let mut g = drustvo(1, 10, Nacin::Original, 15);
    // prvo se jos malo gleda tabla
    (0..6).for_each(|_| g.napred(1.0));
    let bod = g.drustvo.p.as_ref().unwrap().igraci[0].bodovi as u32;
    "Mira".chars().for_each(|c| g.taster(Taster::Slovo(c)));
    g.taster(Taster::Potvrda);
    let l = g.mini.liste.lista("solo10");
    assert_eq!((l.len(), l[0].rezultat, l[0].ime.as_str()), (1, bod, "AnaMira"));
    // ekipa se pamti
    let k = klikeri::liste::Liste::citaj(&g.mini.liste.pisi());
    assert_eq!((k.duzina, k.drustvo[0].0.as_str()), (10, "Ana"));
    // Enter zatvara listu, Esc vraca u kviz
    g.taster(Taster::Potvrda);
    g.taster(Taster::Izlaz);
    assert!(!g.drustvo_otvoreno);
}
#[test]
fn drustvo_se_prekida_tek_uz_potvrdu() {
    if podaci().remake {
        return;
    }
    let mut g = nova(Istorija::default(), 3);
    g.pocni(false);
    g.drustvo_prozor(true);
    g.taster(Taster::Potvrda);
    g.taster(Taster::Potvrda);
    g.pritisak(222.0 + 60.0, 139.0 + 80.0);
    g.taster(Taster::Izlaz);
    assert!(g.drustvo.prekid.is_some() && g.drustvo_otvoreno);
    g.taster(Taster::Izlaz);
    assert!(g.drustvo.prekid.is_none() && g.drustvo.p.is_some());
    // podesavanja se otvaraju preko partije i vracaju u nju, a sat za to vreme stoji
    g.taster(Taster::Potvrda);
    let pre = g.drustvo.p.as_ref().unwrap().ostalo;
    g.podesavanja(true);
    g.napred(5.0);
    assert_eq!(g.drustvo.p.as_ref().unwrap().ostalo, pre);
    g.podesavanja(false);
    assert!(g.drustvo_otvoreno);
}
/// Po jedna slika svake faze, za pregled: KLIKERI_SCENE=fajl.
#[test]
#[ignore]
fn drustvo_scene() {
    use klikeri::partija::*;
    let Some(f) = std::env::var_os("KLIKERI_SCENE") else { return };
    let mut s = String::new();
    for (prikaz, n, d) in [(Nacin::Siroko, 3, 4), (Nacin::Original, 5, 3), (Nacin::Siroko, 5, 10), (Nacin::Original, 1, 7)] {
        let mut g = nova(Istorija::default(), 5 + n as u64);
        g.op.prikaz = prikaz;
        g.pocni(false);
        let mut zapisi = |g: &Igra, ime: &str| {
            s += &format!("# {n}x{d}-{ime} {} {:?}\n", prikaz.ime(), prikaz.platno());
            g.scena().iter().for_each(|c| s += &format!("{c:?}\n"));
        };
        zapisi(&g, "kviz");
        g.drustvo_prozor(true);
        g.drustvo.igraci = (0..n).map(|i| (["Ana", "Bane", "Žika Šarenica", "", "Đorđe"][i].to_string(), i as u8 + 1)).collect();
        g.drustvo.duzina = d;
        zapisi(&g, "meni");
        g.pritisak(if prikaz == Nacin::Siroko { 859.0 } else { 612.0 }, if prikaz == Nacin::Siroko { 286.0 } else { 309.0 });
        zapisi(&g, "redosled");
        let mut r = Slucaj::new(3);
        let mut vrste: Vec<String> = vec![];
        while g.drustvo.p.as_ref().unwrap().faza != Faza::Kraj {
            let p = g.drustvo.p.as_mut().unwrap();
            let (faza, ko) = (p.faza, p.igra);
            let m = match faza {
                Faza::Redosled | Faza::Najava | Faza::Ishod | Faza::Providan => Poruka::Dalje,
                Faza::Izbor => Poruka::Polje((0..p.polja.len()).filter(|i| !p.polja[*i].otvoreno).nth(0).unwrap()),
                Faza::Nudi => if r.br(3) > 0 { Poruka::Pokusaj } else { Poruka::Preskoci },
                Faza::Postavlja => {
                    let v: Vec<usize> = (0..p.mreza.p.len()).filter(|i| p.mreza.p[*i] == 0).collect();
                    let i = v[r.br(v.len().min(9))];
                    Poruka::Stavi(i % p.mreza.n, i / p.mreza.n)
                }
                _ => Poruka::Odustani,
            };
            if faza == Faza::Zadatak {
                // malo vremena, pa resenje kad se zna: pola zadataka treba da bude reseno
                for _ in 0..90 { p.primi(ko, &Poruka::Vreme(250)); }
            }
            let v = format!("{faza:?}{:?}", std::mem::discriminant(&p.zad().vrsta));
            let sredina = matches!(faza, Faza::Izbor | Faza::Postavlja) && p.otvorenih() * 2 > p.polja.len();
            if !vrste.contains(&v) || sredina && !vrste.contains(&format!("{faza:?}2")) {
                vrste.push(if vrste.contains(&v) { format!("{faza:?}2") } else { v });
                zapisi(&g, &format!("{faza:?}"));
            }
            let p = g.drustvo.p.as_mut().unwrap();
            if faza == Faza::Zadatak && r.br(2) == 0 {
                p.za_probu_resi();
            } else {
                p.primi(ko, &m);
            }
        }
        zapisi(&g, "Kraj");
    }
    std::fs::write(f, s).unwrap();
}

/// Svaka tabla iz kviza u drustvu, na zadatom platnu: KLIKERI_SCENE=fajl, KLIKERI_PLATNO=1280x720.
#[test]
#[ignore]
fn drustvo_table() {
    use klikeri::partija::*;
    let Some(f) = std::env::var_os("KLIKERI_SCENE") else { return };
    let (w, h) = std::env::var("KLIKERI_PLATNO").ok().and_then(|p| p.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((1280, 720));
    let mut s = String::new();
    let mut zapisi = |g: &Igra, ime: String| {
        s += &format!("# {ime} p {:?}\n", g.platno());
        g.scena().iter().for_each(|c| s += &format!("{c:?}\n"));
    };
    let mut kljucevi: Vec<String> = klikeri::partija::IZ_KVIZA.iter().map(|x| x.0.to_string()).collect();
    kljucevi.extend(klikeri::igraonica::OPISI.iter().map(|o| o.kljuc.to_string()));
    for (k, n) in [("pitanja", 2), ("pitanja", 3), ("mozgalice", 2), ("dane", 1), ("slagalica", 4)] {
        for seme in 0..40 {
            let mut g = nova(Istorija::default(), 60 + seme);
            g.op.prikaz = if w * 3 > h * 4 || h > w { Nacin::Siroko } else { Nacin::Original };
            g.dodir = h > w || w > 2 * h;
    g.op.krupno = g.dodir || std::env::var_os("KRUPNO").is_some();
            g.pocni(false);
            g.ekran(w, h);
            g.drustvo_prozor(true);
            g.drustvo.igraci = (0..n).map(|i| (["Ana", "Bane", "Žika Šarenica", "", "Đorđe"][i].to_string(), i as u8 + 1)).collect();
            g.drustvo.bez = kljucevi.iter().filter(|x| *x != k).cloned().collect();
            if n == 4 {
                zapisi(&g, "meni".into());
            }
            g.taster(Taster::Potvrda);
            g.taster(Taster::Potvrda);
            while g.drustvo.p.is_none() { g.taster(Taster::Potvrda); }
            let p = g.drustvo.p.as_mut().unwrap();
            p.primi(0, &Poruka::Dalje);
            p.primi(0, &Poruka::Polje(0));
            if n == 2 && k == "pitanja" {
                zapisi(&g, "najava".into());
            }
            let p = g.drustvo.p.as_mut().unwrap();
            p.primi(0, &Poruka::Dalje);
            (0..200).for_each(|_| _ = p.primi(0, &Poruka::Vreme(80)));
            // prvo pitanje neka bude sa ponudjenim odgovorima, a drugo bez njih
            if k == "pitanja" && p.zadatak.as_ref().unwrap().trazi_tekst() == (n == 2) && seme < 39 {
                continue;
            }
            p.primi(0, &Poruka::Taster(Taster::Dole));
            g.napred(0.1);
            zapisi(&g, format!("{k}{n}"));
            let p = g.drustvo.p.as_mut().unwrap();
            p.primi(0, &Poruka::Odustani);
            zapisi(&g, format!("{k}{n}-posle"));
            let p = g.drustvo.p.as_mut().unwrap();
            while p.faza == Faza::Nudi { let i = p.igra; p.primi(i, &Poruka::Preskoci); }
            zapisi(&g, format!("{k}{n}-ishod"));
            break;
        }
    }
    let mut g = nova(Istorija::default(), 3);
    g.op.prikaz = if w * 3 > h * 4 || h > w { Nacin::Siroko } else { Nacin::Original };
    g.dodir = h > w || w > 2 * h;
    g.op.krupno = g.dodir || std::env::var_os("KRUPNO").is_some();
    g.pocni(false);
    g.ekran(w, h);
    g.drustvo_prozor(true);
    let (x, y) = g.na_ekranu(222.0 + 390.0, 139.0 + 205.0);
    g.pritisak(x, y);
    for i in [2, 6, 7] {
        let (x, y) = g.na_ekranu(222.0 + 65.0 + 91.0 * (i % 5) as f32, 139.0 + 75.0 + 88.0 * (i / 5) as f32);
        g.pritisak(x, y);
    }
    zapisi(&g, "izbor".into());
    // i sam kviz: pitanje sa ponudjenim odgovorima, pre i posle pogresnog odgovora
    for seme in [5, 6, 9] {
        let mut g = nova(Istorija::default(), seme);
        g.op.prikaz = if w * 3 > h * 4 || h > w { Nacin::Siroko } else { Nacin::Original };
        g.dodir = h > w || w > 2 * h;
        g.op.krupno = g.dodir || std::env::var_os("KRUPNO").is_some();
        let ima: HashSet<(u8, u8)> = g.pitanja.iter().filter(|p| !p.slovo.is_empty()).map(|p| (p.nivo, p.kategorija)).collect();
        g.pitanja.retain(|p| !p.slovo.is_empty() || !ima.contains(&(p.nivo, p.kategorija)));
        g.pocni(false);
        g.ekran(w, h);
        let mut b = Robot::new(seme, 100);
        while !(g.unos_ukljucen && g.ponudjeni().is_some()) {
            g.napred(0.2);
            if !(g.unos_ukljucen && g.ponudjeni().is_some()) {
                b.igraj(&mut g);
            }
        }
        g.taster(Taster::Dole);
        g.napred(0.1);
        zapisi(&g, format!("kviz{seme}"));
        g.taster(Taster::Potvrda);
        (0..60).for_each(|_| g.napred(0.05));
        zapisi(&g, format!("kviz{seme}-posle"));
    }
    std::fs::write(f, s).unwrap();
}

/// Pauza na svakom koraku partije ne sme da pomeri sat ni da izgubi stanje, a strelicama moze da se bira pitanje.
#[test]
fn olaksice_ne_menjaju_kviz() {
    let mut g = nova(Istorija::default(), 11);
    let mut r = Robot::new(11, 100);
    g.op.spice = false;
    g.pocni(false);
    let mut pauza = 0;
    let mut izabrano = false;
    let mut ponovljeno = false;
    for k in 0..60_000 {
        g.napred(0.05);
        r.vidi(&mut g);
        if k % 40 == 0 {
            let pre = (g.opis(), g.scena());
            g.pauziraj(true);
            if g.pauza {
                pauza += 1;
                g.napred(500.0);
                r.vidi(&mut g);
                // jedan klik samo nastavlja igru, ma gde da je
                let (x, y) = g.na_ekranu(400.0, 300.0);
                g.pritisak(x, y);
                g.otpust(x, y);
                assert!(!g.pauza);
            }
            assert_eq!(pre.0, g.opis());
            // prelazi i konfete teku i u pauzi, a sve ostalo mora da stoji
            let bez_ukrasa = |s: &[Crtez]| s.iter().filter(|c| !matches!(c, Crtez::Veo(..) | Crtez::Duh(..))).count();
            assert_eq!(bez_ukrasa(&pre.1), bez_ukrasa(&g.scena()));
        }
        if g.panel == Panel::Izbor && g.dozvoljen_izbor {
            for t in [Taster::Desno, Taster::Dole, Taster::Potvrda] {
                g.taster(t);
            }
            izabrano |= !g.dozvoljen_izbor && g.scena().iter().any(|c| matches!(c, Crtez::Slika(i, ..) if i.starts_with("OKRUZ_AUPIT")));
        }
        if g.panel == Panel::Pitanje && !ponovljeno {
            let (x, y) = g.na_ekranu(400.0, 260.0);
            if g.klikabilno(x, y) {
                g.dogadjaji.clear();
                g.pritisak(x, y);
                assert!(g.dogadjaji.iter().any(|d| matches!(d, Dogadjaj::Govor(_))));
                ponovljeno = true;
            }
        }
        if ponovljeno && pauza > 20 {
            break;
        }
    }
    assert!(izabrano && ponovljeno && pauza > 20, "{izabrano} {ponovljeno} {pauza}");
    // vidjena pitanja prezive izlazak iz igre
    let i = Istorija::citaj(&g.ist.pisi());
    assert!(i.bila.len() >= 9 && i == g.ist);
}

/// Na telefonu nema tastature: ceo kviz mora da moze da se odigra samo prstom, u svakom prikazu.
fn prstom(g: &mut Igra, b: &mut Robot, t: Taster) {
    let (x, y) = g.mesto_dirke(t).unwrap_or_else(|| panic!("nema dirke {t:?}"));
    g.pritisak(x, y);
    b.vidi(g);
    g.otpust(x, y);
}
#[test]
fn telefon_se_igra_samo_prstom() {
    for (n, ime) in Nacin::SVI {
        let mut g = nova(Istorija::default(), 11);
        (g.dodir, g.op.prikaz) = (true, n);
        g.ekran(2400, 1080);
        assert_eq!(g.platno().0 > 1300.0, n == Nacin::Siroko);
        let mut b = Robot::new(11, 100);
        g.pocni(false);
        let mut otkucano = 0;
        for _ in 0..60000 {
            g.napred(0.2);
            assert!(!g.trazi_tekst() || g.unos_ukljucen || g.nivo == 6);
            if g.nivo == 6 && g.trazi_tekst() {
                "ĐORĐE".chars().for_each(|c| prstom(&mut g, &mut b, Taster::Slovo(c)));
                assert!(g.scena().iter().any(|c| matches!(c, Crtez::Tekst(t, ..) if t.starts_with("Đorđe"))), "{ime}: ime nije upisano kako treba");
                prstom(&mut g, &mut b, Taster::Potvrda);
                assert!(!g.trazi_tekst());
                break;
            }
            if g.unos_ukljucen && g.ponudjeni().is_none() {
                let bilo = g.trenutno_pitanje().odgovor.split(';').next().unwrap().to_uppercase();
                assert!(g.trazi_tekst(), "{ime}: nema tastature za {bilo}");
                for c in bilo.chars() {
                    prstom(&mut g, &mut b, match c { ' ' => Taster::Razmak, '.' => Taster::Slovo(','), c => Taster::Slovo(c) });
                }
                prstom(&mut g, &mut b, Taster::Potvrda);
                assert!(!g.unos_ukljucen, "{ime}: odgovor {bilo} nije primljen");
                otkucano += 1;
            } else {
                b.igraj(&mut g);
            }
            b.vidi(&mut g);
        }
        assert!(otkucano > 3 && g.nivo == 6, "{ime}: otkucano {otkucano}, nivo {}", g.nivo);
        b.slike.iter().for_each(|s| ima_sliku(s));
    }
}
#[test]
#[ignore]
fn telefon_za_pregled() {
    use std::fmt::Write;
    let mut o = String::new();
    let mut dodaj = |g: &Igra, k: &str| {
        writeln!(o, "# {k} dugo {:?}", g.platno()).unwrap();
        g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
    };
    let mut ima = HashSet::new();
    let mut g = nova(Istorija::default(), 5);
    (g.dodir, g.op.prikaz) = (true, Nacin::Siroko);
    g.ekran(2400, 1080);
    let mut b = Robot::new(5, 100);
    g.pocni(false);
    while g.nivo != 6 {
        g.napred(0.2);
        if g.t > 20.0 && ima.insert(format!("{}-{:?}-{}", g.nivo, g.panel, g.unos_ukljucen)) {
            dodaj(&g, &format!("{}-{:?}-{}", g.nivo, g.panel, g.unos_ukljucen));
        }
        b.igraj(&mut g);
    }
    let mut g = nova(Istorija::default(), 5);
    (g.dodir, g.op.prikaz) = (true, Nacin::Siroko);
    g.ekran(2400, 1080);
    g.pocni(false);
    b.klik(&mut g, 773.0, 412.0);
    dodaj(&g, "podesi");
    b.klik(&mut g, 773.0, 240.0);
    dodaj(&g, "mini");
    b.klik(&mut g, 773.0, 95.0);
    g.drustvo.igraci = (0..5).map(|i| (["Žika", "Đorđe", "Milica", "Ćira", "Pera"][i].into(), i as u8 + 1)).collect();
    dodaj(&g, "ulaz");
    g.taster(Taster::Dole);
    dodaj(&g, "imena");
    g.taster(Taster::Izlaz);
    std::fs::write(std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl"), o).unwrap();
}

/// Dzojstikom se upravlja kao daljinskim, a mis i tastatura vracaju obicno upravljanje; nista ne nestaje iz menija.
#[test]
fn dzojstik_ne_sklanja_igre() {
    let mut g = nova(Istorija::default(), 3);
    let igara = g.kat.mini.len();
    g.pocni(false);
    g.postavi_dzojstik(true);
    assert!(g.daljinski && !g.op.tv_rezim && g.kat.mini.len() == igara);
    while g.panel != Panel::Izbor || !g.dozvoljen_izbor {
        g.napred(0.2);
    }
    g.taster(Taster::Potvrda);
    while !g.unos_ukljucen {
        g.napred(0.2);
    }
    assert!(g.trazi_tekst(), "dzojstikom se kuca na nasoj tastaturi");
    g.taster(Taster::Izlaz);
    assert!(g.tv_meni_otvoren());
    g.taster(Taster::Izlaz);
    let odgovor = g.trenutno_pitanje().odgovor.split(';').next().unwrap().to_string();
    g.postavi_dzojstik(false);
    assert!(!g.trazi_tekst());
    odgovor.chars().for_each(|c| g.taster(if c == ' ' { Taster::Razmak } else { Taster::Slovo(c) }));
    g.postavi_dzojstik(true);
    g.dogadjaji.clear();
    g.taster(Taster::Desno);
    g.postavi_dzojstik(false);
    g.taster(Taster::Potvrda);
    assert!(!g.unos_ukljucen);
}
/// Telefon se okrece i usred igre: u svakom polozaju sve staje na platno, a dugmad i dirke se pogadjaju.
#[test]
fn krupan_i_uspravan_raspored() {
    for (w, h) in [(1080, 2400), (1080, 1920), (1600, 2560), (2400, 1080), (1920, 1080), (1280, 800)] {
        let mut g = nova(Istorija::default(), 9);
        (g.dodir, g.op.prikaz, g.op.krupno) = (true, Nacin::Siroko, true);
        g.ekran(w, h);
        assert_eq!(g.raspored() == klikeri::igra::Raspored::Uspravno, h > w);
        g.pocni(false);
        while g.panel != Panel::Izbor || !g.dozvoljen_izbor {
            g.napred(0.2);
        }
        let mut b = Robot::new(9, 100);
        b.klik(&mut g, 773.0, 412.0);
        assert!(g.podesava, "{w}x{h}: dugme za podesavanja");
        g.podesavanja(false);
        b.klik(&mut g, 300.0, 220.0);
        while !g.unos_ukljucen {
            g.napred(0.2);
        }
        let (pw, ph) = g.platno();
        for t in "1234567890QWERTZUIOPŠĐASDFGHJKLČĆŽYXCVBNM".chars().map(Taster::Slovo).chain([Taster::Brisi, Taster::Razmak]) {
            let (x, y) = g.mesto_dirke(t).unwrap_or_else(|| panic!("{w}x{h}: nema dirke {t:?}"));
            assert!((0.0..pw).contains(&x) && (0.0..ph).contains(&y), "{w}x{h} {t:?} {x} {y}");
        }
        for c in g.scena() {
            if let Crtez::Tekst(t, x, y, v, ..) = &c {
                assert!(*x >= -1.0 && *x < pw && *y >= -3.0 && y + v * 0.8 <= ph + 1.0, "{w}x{h}: {t} van platna {c:?}");
            }
            if let Crtez::Slika(i, ..) = &c {
                ima_sliku(i);
            }
        }
    }
}

/// Krupan i uspravan raspored: KLIKERI_EKRAN=SxV[tv]
#[test]
#[ignore]
fn krupno_za_pregled() {
    use std::fmt::Write;
    let e = std::env::var("KLIKERI_EKRAN").unwrap_or("1920x1080tv".into());
    let tv = e.ends_with("tv");
    let (w, h) = e.trim_end_matches("tv").split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
    let novi = || {
        let mut g = nova(Istorija::default(), 5);
        (g.dodir, g.op.prikaz, g.op.krupno) = (!tv, Nacin::Siroko, true);
        if tv {
            g.postavi_tv();
        }
        g.ekran(w, h);
        g.pocni(false);
        g
    };
    let mut o = String::new();
    let mut dodaj = |g: &Igra, k: &str| {
        writeln!(o, "# {k} krupno {:?}", g.platno()).unwrap();
        g.scena().iter().for_each(|c| writeln!(o, "{c:?}").unwrap());
    };
    let mut ima = HashSet::new();
    let (mut g, mut b) = (novi(), Robot::new(5, 100));
    while g.nivo != 6 {
        g.napred(0.2);
        if g.t > 20.0 && ima.insert(format!("{}-{:?}-{}", g.nivo, g.panel, g.unos_ukljucen)) {
            dodaj(&g, &format!("{}-{:?}-{}", g.nivo, g.panel, g.unos_ukljucen));
        }
        b.igraj(&mut g);
    }
    let mut g = novi();
    g.podesavanja(true);
    (0..4).for_each(|i| {
        g.napred(0.5);
        dodaj(&g, &format!("podesi{i}"));
        g.taster(Taster::Desno);
    });
    g.podesavanja(false);
    g.mini_prozor(true);
    g.napred(0.5);
    dodaj(&g, "mini");
    for i in [0, 14, 20, 24, 28, 30, 31, 32, 33, 34, 35, 36] {
        if let Some(i) = g.mini.igrive.get(i).copied() {
            g.mini.pregled(i);
            g.napred(0.3);
            dodaj(&g, &format!("igra{i}"));
        }
    }
    g.mini_prozor(false);
    g.drustvo_prozor(true);
    g.drustvo.igraci = (0..5).map(|i| (["Žika", "Đorđe", "Milica", "Ćira", "Pera"][i].into(), i as u8 + 1)).collect();
    dodaj(&g, "ulaz");
    g.taster(Taster::Dole);
    g.taster(Taster::Potvrda);
    dodaj(&g, "imena");
    std::fs::write(std::env::var("KLIKERI_SCENE").expect("KLIKERI_SCENE=fajl"), o).unwrap();
}

#[test]
fn izlaz_i_dugmad_dok_je_pauza() {
    let mut g = nova(Istorija::default(), 7);
    let mut b = Robot::new(7, 100);
    g.pocni(false);
    while g.panel != Panel::Izbor {
        g.napred(0.2);
    }
    g.pauziraj(true);
    assert!(g.pauza);
    // dugme Mini mora da radi i dok je igra pauzirana, a zatvaranje ne sme da pusti zvuk pauzirane igre
    if !podaci().remake {
        b.klik(&mut g, 770.0, 240.0);
        assert!(g.mini_otvoren);
        g.dogadjaji.clear();
        g.mini_prozor(false);
        assert!(!g.mini_otvoren && g.pauza);
        assert_eq!(g.dogadjaji.last(), Some(&Dogadjaj::Pauza(true)));
    }
    // rezultati otvaraju prozor vidljivo (skidaju pauzu)
    b.klik(&mut g, 770.0, 320.0);
    assert!(!g.pauza && !g.sakriven_prozor());
    b.klik(&mut g, 300.0, 200.0);
    assert!(g.sakriven_prozor());
    // Ponovo tokom pauze mora da skine pauzu i krene iz pocetka
    g.pauziraj(true);
    assert!(g.pauza);
    b.klik(&mut g, 770.0, 160.0);
    assert!(!g.pauza);
    let t = g.t;
    g.napred(1.0);
    assert!(g.t > t);
    // izlaz tokom pauze mora da zavrsi zatamnjenje i posalje Dogadjaj::Kraj
    while g.panel != Panel::Izbor {
        g.napred(0.2);
    }
    g.pauziraj(true);
    assert!(g.pauza);
    g.izadji();
    assert!(!g.pauza && g.izlazi);
    g.napred(2.0);
    assert!(g.dogadjaji.contains(&Dogadjaj::Kraj));
}

#[test]
fn obrnute_strelice_u_drustvu() {
    use klikeri::partija::{Faza, Vrsta};
    if podaci().remake {
        return;
    }
    let mut g = nova(Istorija::default(), 5);
    g.pocni(false);
    g.drustvo_prozor(true);
    g.drustvo.igraci = vec![("Ana".into(), 1)];
    g.drustvo.duzina = 1;
    // samo slagalice
    g.drustvo.bez = klikeri::partija::IZ_KVIZA.iter().map(|x| x.0).chain(klikeri::igraonica::OPISI.iter().map(|o| o.kljuc)).filter(|k| *k != "slagalica").map(String::from).collect();
    g.taster(Taster::Potvrda);
    g.taster(Taster::Potvrda);
    // postavi slagalicu na prvo polje
    {
        let p = g.drustvo.p.as_mut().unwrap();
        p.polja[0].vrsta = Vrsta::Slozi;
        p.primi(0, &klikeri::partija::Poruka::Polje(0));
        p.zadatak = Some(Box::new(klikeri::pitalice::Slozi::nova(1, 1)));
        p.primi(0, &klikeri::partija::Poruka::Dalje);
        assert_eq!(p.faza, Faza::Zadatak);
    }
    let scena = |g: &Igra| {
        let mut o = vec![];
        g.drustvo.p.as_ref().unwrap().zadatak.as_ref().unwrap().scena(&mut o, &klikeri::ploca::Mesto { x: 0.0, y: 0.0, k: 1.0, suf: "" });
        o
    };
    let poc = scena(&g);
    g.op.obrnute_strelice = false;
    g.taster(Taster::Levo);
    let posle_levo = scena(&g);
    // ako se pomaklo levo, sa obrnutim strelicama isti taster Levo (koji sad deluje kao Desno) vraca nazad
    if posle_levo != poc {
        g.op.obrnute_strelice = true;
        g.taster(Taster::Levo);
        assert_eq!(scena(&g), poc);
    } else {
        g.taster(Taster::Desno);
        let posle_desno = scena(&g);
        assert_ne!(posle_desno, poc);
        g.op.obrnute_strelice = true;
        g.taster(Taster::Desno);
        assert_eq!(scena(&g), poc);
    }
}

/// Navigacija po ekran-tastaturi iskljucivo D-pad strelicama + Potvrda (bez misa i fizicke tastature).
fn tv_kucaj_tastaturu(g: &mut Igra, tekst: &str, potvrdi: bool) {
    const RED: [&[&str]; 4] = [
        &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "Briši"],
        &["Q", "W", "E", "R", "T", "Z", "U", "I", "O", "P", "Š", "Đ"],
        &["A", "S", "D", "F", "G", "H", "J", "K", "L", "Č", "Ć", "Ž"],
        &["Y", "X", "C", "V", "B", "N", "M", ",", "Razmak", "U redu"],
    ];
    let sirina = |s: &str| if matches!(s, "Briši" | "Razmak" | "U redu") { 2.0 } else { 1.0 };
    let centar = |r: usize, c: usize| -> f32 {
        let mut x = 0.0;
        for &s in &RED[r][..c] {
            x += sirina(s);
        }
        x + sirina(RED[r][c]) / 2.0
    };
    let nadji = |meta: &str| -> Option<(usize, usize)> {
        for (r, red) in RED.iter().enumerate() {
            for (c, &s) in red.iter().enumerate() {
                if s == meta {
                    return Some((r, c));
                }
            }
        }
        None
    };
    // citamo gde je trenutno kursor iz pozicije zlatnog okvira [255, 210, 0] ili ga pomeramo korak po korak
    let trenutni = |g: &Igra| -> (usize, usize) {
        let mut najbolji = (0, 0);
        let mut min_d = f32::MAX;
        let sc = g.scena();
        // okvir na tastaturi je 4 crteza Boja([255, 210, 0], ...)
        let mut okviri = sc.iter().filter_map(|c| match c {
            Crtez::Boja([255, 200 | 210, 0], x, y, w, h) if *w > *h => Some((*x + *w / 2.0, *y)),
            _ => None,
        });
        if let (Some((ox, oy1)), Some((_, oy2))) = (okviri.next(), okviri.next()) {
            let cy = (oy1 + oy2) / 2.0;
            for (r, red) in RED.iter().enumerate() {
                for (c, &s) in red.iter().enumerate() {
                    let t = match s {
                        "Briši" => Taster::Brisi,
                        "Razmak" => Taster::Razmak,
                        "U redu" => Taster::Potvrda,
                        _ => Taster::Slovo(s.chars().next().unwrap()),
                    };
                    if let Some((kx, ky)) = g.mesto_dirke(t).map(|m| g.u_traku(m)) {
                        let d = (kx - ox).abs() + (ky - cy).abs();
                        if d < min_d {
                            min_d = d;
                            najbolji = (r, c);
                        }
                    }
                }
            }
        }
        najbolji
    };
    let pritisni = |g: &mut Igra, meta: &str| {
        let (tr, tc) = nadji(meta).unwrap_or_else(|| panic!("nema dirke {meta}"));
        for _ in 0..32 {
            let (r, c) = trenutni(g);
            if (r, c) == (tr, tc) {
                g.taster(Taster::Potvrda);
                return;
            }
            if r != tr {
                let dole = (tr + 4 - r) % 4;
                let gore = (r + 4 - tr) % 4;
                g.taster(if dole <= gore { Taster::Dole } else { Taster::Gore });
            } else {
                let len = RED[r].len();
                let desno = (tc + len - c) % len;
                let levo = (c + len - tc) % len;
                g.taster(if desno <= levo { Taster::Desno } else { Taster::Levo });
            }
            let _ = centar(r, c);
        }
        panic!("nije stigao do dirke {meta}");
    };
    for ch in tekst.chars() {
        if ch == ' ' {
            pritisni(g, "Razmak");
        } else if ch == '\u{8}' {
            pritisni(g, "Briši");
        } else {
            let up = ch.to_uppercase().to_string();
            if nadji(&up).is_some() {
                pritisni(g, &up);
            }
        }
    }
    if potvrdi {
        pritisni(g, "U redu");
    }
}

#[test]
fn tv_daljinski_ceo_kviz() {
    let mut g = nova(Istorija::default(), 42);
    let mut b = Robot::new(42, 100);
    g.op.prikaz = Nacin::Siroko;
    g.op.preskoci = true;
    g.postavi_tv();
    g.ekran(1920, 1080);
    g.pocni(true);
    assert!(g.u_uvodu());
    // samo Potvrda preskace uvod
    g.taster(Taster::Potvrda);
    g.taster(Taster::Potvrda);
    assert!(!g.u_uvodu());

    // testiraj TV brzi meni: otvori na Izlaz, udji u Podesavanja, promeni stavku, zatvori
    while g.panel != Panel::Izbor || !g.dozvoljen_izbor {
        g.napred(0.2);
        if g.moze_da_preskoci() {
            g.taster(Taster::Potvrda);
        }
        b.vidi(&mut g);
    }
    g.taster(Taster::Izlaz);
    assert!(g.tv_meni_otvoren());
    b.vidi(&mut g);
    // Nastavi, [Drustvo, Mini], Podesavanja
    let koraka_podesi = if podaci().remake { 1 } else { 3 };
    for _ in 0..koraka_podesi {
        g.taster(Taster::Dole);
    }
    g.taster(Taster::Potvrda);
    assert!(g.podesava && !g.tv_meni_otvoren());
    b.vidi(&mut g);
    g.taster(Taster::Dole);
    g.taster(Taster::Desno);
    g.taster(Taster::Izlaz);
    assert!(!g.podesava);

    // otvori Rezultate preko Meni tastera -> Potvrda otvara Najboljih deset -> Potvrda zatvara
    g.taster(Taster::Meni);
    assert!(g.tv_meni_otvoren());
    for _ in 0..(koraka_podesi + 1) {
        g.taster(Taster::Dole);
    }
    g.taster(Taster::Potvrda);
    assert!(!g.sakriven_prozor());
    b.vidi(&mut g);
    g.taster(Taster::Potvrda);
    b.vidi(&mut g);
    if !podaci().remake {
        // sada je otvorena lista najboljih; jos jedna Potvrda je zatvara
        g.taster(Taster::Potvrda);
    }
    assert!(g.sakriven_prozor());

    // odigraj celu partiju (nivoi 1..=5) iskljucivo daljinskim
    let mut kucao_brisi = false;
    let mut poteza = 0;
    while g.nivo != 6 {
        g.napred(0.2);
        b.vidi(&mut g);
        poteza += 1;
        assert!(poteza < 40_000, "TV partija se zaglavila: nivo {} {:?} anim {:?}", g.nivo, g.panel, g.anim);
        if g.moze_da_preskoci() {
            g.taster(Taster::Potvrda);
            continue;
        }
        if g.unos_ukljucen {
            if g.ponudjeni().is_some() {
                assert!(!g.trazi_tekst());
                let i = klikeri::ponuda::izabran(&g.trenutno_pitanje().slovo).unwrap();
                (0..=i).for_each(|_| g.taster(Taster::Dole));
                g.taster(Taster::Potvrda);
                continue;
            }
            assert!(g.trazi_tekst(), "ekran-tastatura mora biti aktivna na TV-u");
            let odg = g.trenutno_pitanje().odgovor.split(';').next().unwrap().to_string();
            if !kucao_brisi {
                // proveri da Brisi radi na TV tastaturi
                tv_kucaj_tastaturu(&mut g, "A\u{8}", false);
                kucao_brisi = true;
            }
            tv_kucaj_tastaturu(&mut g, &odg, true);
        } else if g.panel == Panel::Izbor && g.dozvoljen_izbor {
            g.taster(Taster::Desno);
            g.taster(Taster::Potvrda);
        } else if g.stavlja() {
            // u TV rezimu kursor vec stoji na praznom polju; probaj Potvrda, pa ako je zauzeto pomeri se strelicama
            g.taster(Taster::Potvrda);
            if g.stavlja() {
                for dy in 0..5 {
                    for dx in 0..5 {
                        if !g.stavlja() {
                            break;
                        }
                        g.taster(if dx > 0 { Taster::Desno } else { Taster::Dole });
                        let _ = dy;
                        g.taster(Taster::Potvrda);
                    }
                }
            }
        } else if g.panel == Panel::Slagalica && g.slag_otkljucana {
            // skrati slagalicu na 1 potez do resenja i gurni plocicu daljinskim
            g.slag = Slagalica([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 15]);
            g.taster(if g.op.obrnute_strelice { Taster::Desno } else { Taster::Levo });
            assert!(g.slag.slozena());
        } else if g.panel == Panel::BumBam && g.sat_radi {
            let tacno = g.bb[g.bb_n - 1].2;
            // proveri da rade i Gore/Dole i Levo/Desno
            g.taster(if tacno {
                if g.bb_n % 2 == 0 { Taster::Gore } else { Taster::Levo }
            } else if g.bb_n % 2 == 0 {
                Taster::Dole
            } else {
                Taster::Desno
            });
        }
    }
    assert!(kucao_brisi);
    for _ in 0..250 {
        g.napred(0.2);
        b.vidi(&mut g);
    }
    // upis imena na kraju partije iskljucivo daljinskim
    if !podaci().remake && g.prikaz > 0 {
        assert!(g.trazi_tekst(), "na kraju partije TV tastatura mora biti otvorena za upis imena");
        tv_kucaj_tastaturu(&mut g, "TV IGRAC", true);
        b.vidi(&mut g);
        assert!(g.mini.liste.lista("kviz").iter().any(|u| u.ime == "Tv Igrac"));
        g.taster(Taster::Potvrda); // zatvori listu
    }
    // izlaz iz igre preko TV brzog menija (poslednja stavka = Gore sa 0)
    g.taster(Taster::Izlaz);
    assert!(g.tv_meni_otvoren());
    g.taster(Taster::Gore);
    g.taster(Taster::Potvrda);
    assert!(g.izlazi);
    g.napred(2.0);
    b.vidi(&mut g);
    assert!(b.kraj);
}

#[test]
fn tv_daljinski_mini_igre() {
    if podaci().remake {
        return;
    }
    let mut g = nova(Istorija::default(), 13);
    let mut b = Robot::new(13, 100);
    g.op.prikaz = Nacin::Siroko;
    g.postavi_tv();
    g.ekran(1920, 1080);
    g.pocni(false);
    // otvori Mini igre preko TV menija (Nastavi=0, Drustvo=1, Mini=2)
    g.taster(Taster::Izlaz);
    g.taster(Taster::Dole);
    g.taster(Taster::Dole);
    g.taster(Taster::Potvrda);
    assert!(g.mini_otvoren);
    b.vidi(&mut g);

    // prosetaj kroz vise strana menija i proveri otvaranje, poteze i TV meni (Izlaz) u svakom tipu mini igre
    // (ukljucujuci Krugovi, Sah, Parovi, Ponovi, Kombinacija, Broj, Rec, Pogodi, Razlike, Sudoku, Ukrstenica, Mine, Slika)
    let ukupno = g.kat.mini.len();
    let mut otvorenih = 0;
    for korak in 0..ukupno {
        if korak > 0 {
            g.taster(Taster::Desno);
        }
        b.vidi(&mut g);
        g.taster(Taster::Potvrda);
        assert!(g.mini.igra.is_some(), "mini igra nije otvorena na koraku {korak}");
        otvorenih += 1;
        g.napred(0.5);
        b.vidi(&mut g);

        // ako je igra sa tekstualnim unosom (Ukrstenica), kucaj preko ekran-tastature; inace D-pad + Potvrda
        if g.trazi_tekst() {
            tv_kucaj_tastaturu(&mut g, "A", true);
        } else {
            for t in [Taster::Desno, Taster::Dole, Taster::Potvrda, Taster::Levo, Taster::Gore, Taster::Potvrda] {
                g.taster(t);
                g.napred(0.1);
                b.vidi(&mut g);
            }
        }

        // Izlaz otvara TV meni u mini igri (0=Nastavi, 1=Ispocetka, 2=Lista, 3=Nazad u meni)
        g.taster(Taster::Izlaz);
        b.vidi(&mut g);
        if korak == 0 {
            // probaj Ispocetka
            g.taster(Taster::Dole);
            g.taster(Taster::Potvrda);
            assert!(g.mini.igra.is_some());
            // probaj Listu najboljih pa zatvori
            g.taster(Taster::Izlaz);
            g.taster(Taster::Dole);
            g.taster(Taster::Dole);
            g.taster(Taster::Potvrda);
            b.vidi(&mut g);
            g.taster(Taster::Potvrda);
            // sad Nazad u meni
            g.taster(Taster::Izlaz);
        }
        g.taster(Taster::Gore); // wrap na stavku 3 = Nazad u meni
        g.taster(Taster::Potvrda);
        assert!(g.mini.igra.is_none(), "nije se vratio u meni mini igara");
    }
    assert_eq!(otvorenih, ukupno);
    // zatvori prozor mini igara
    g.taster(Taster::Izlaz);
    assert!(!g.mini_otvoren);
}

#[test]
fn tv_daljinski_drustvo() {
    use klikeri::partija::Faza;
    if podaci().remake {
        return;
    }
    let mut g = nova(Istorija::default(), 21);
    let mut b = Robot::new(21, 100);
    g.op.prikaz = Nacin::Siroko;
    g.postavi_tv();
    g.ekran(1920, 1080);
    g.pocni(false);

    // otvori Igraj u drustvu preko TV menija (Nastavi=0, Drustvo=1)
    g.taster(Taster::Izlaz);
    g.taster(Taster::Dole);
    g.taster(Taster::Potvrda);
    assert!(g.drustvo_otvoreno);
    b.vidi(&mut g);

    // pomocnik koji cita polozaj zlatnog fokusa [255, 210, 0] na ekranu, kao gledalac na TV-u
    let fokus_centar = |g: &Igra| -> (f32, f32) {
        let sc = g.scena();
        let mut okviri = sc.iter().filter_map(|c| match c {
            Crtez::Boja([255, 200 | 210, 0], x, y, w, h) if *w > *h => Some((*x + *w / 2.0, *y)),
            _ => None,
        });
        let (x, y1) = okviri.next().expect("zlatni fokus mora biti vidljiv na TV-u");
        let (_, y2) = okviri.next().expect("zlatni okvir ima dve vodoravne ivice");
        (x, (y1 + y2) / 2.0)
    };
    let idi_na = |g: &mut Igra, tx: f32, ty: f32| {
        let (ex, ey) = g.u_traku(g.na_ekranu(222.0 + tx, 139.0 + ty));
        for _ in 0..20 {
            let (cx, cy) = fokus_centar(g);
            if (cx - ex).abs() < 25.0 && (cy - ey).abs() < 20.0 {
                return;
            }
            if (cy - ey).abs() > 16.0 {
                g.taster(if ey < cy { Taster::Gore } else { Taster::Dole });
            } else {
                g.taster(if ex < cx { Taster::Levo } else { Taster::Desno });
            }
        }
        panic!("nije stigao na dugme ({tx}, {ty}), fokus je na {:?}", fokus_centar(g));
    };

    // promeni boju prvog igraca (kliker je na (36, 65))
    let stara_boja = g.drustvo.igraci[0].1;
    idi_na(&mut g, 36.0, 65.0);
    g.taster(Taster::Potvrda);
    assert_ne!(g.drustvo.igraci[0].1, stara_boja);

    // predji desno na polje imena prvog igraca -> Potvrda otvara ekran-tastaturu -> kucaj ime -> U redu zatvara
    g.taster(Taster::Desno);
    g.taster(Taster::Potvrda);
    assert!(g.trazi_tekst());
    tv_kucaj_tastaturu(&mut g, "Mika", true);
    assert!(!g.trazi_tekst());
    assert!(g.drustvo.igraci[0].0.ends_with("Mika"));

    // izaberi duzinu 1 (dugme "1" je na (317, 91)) pa "Pocni igru" na (393, 170)
    idi_na(&mut g, 317.0, 83.0);
    g.taster(Taster::Potvrda);
    assert_eq!(g.drustvo.duzina, 1);
    idi_na(&mut g, 393.0, 170.0);
    g.taster(Taster::Potvrda);
    assert!(g.drustvo.p.is_some(), "partija u drustvu mora da pocne preko TV daljinskog");
    b.vidi(&mut g);

    // Redosled -> Potvrda -> Izbor
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Redosled);
    g.taster(Taster::Potvrda);
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Izbor);
    b.vidi(&mut g);

    // izaberi prvo polje strelicom + Potvrda -> Najava -> Potvrda -> Zadatak
    g.taster(Taster::Desno);
    g.taster(Taster::Potvrda);
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Najava);
    g.taster(Taster::Potvrda);
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Zadatak);
    b.vidi(&mut g);

    // pritisni Izlaz u zadatku -> otvara se TV dijalog sa 3 dugmeta (Nastavi, Odustani od zadatka, Prekini partiju)
    g.taster(Taster::Izlaz);
    b.vidi(&mut g);
    g.taster(Taster::Dole); // Odustani od zadatka
    g.taster(Taster::Potvrda);
    b.vidi(&mut g);
    // sada drugi igrac dobija ponudu (Faza::Nudi) — probaj Desno (Preskoci) + Potvrda
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Nudi);
    g.taster(Taster::Desno);
    g.taster(Taster::Potvrda);
    b.vidi(&mut g);

    // prekini partiju i izadji u kviz preko TV dijaloga
    g.taster(Taster::Izlaz);
    g.taster(Taster::Gore); // Prekini partiju
    g.taster(Taster::Potvrda);
    assert!(!g.drustvo_otvoreno);
}

#[test]
fn tv_sistemska_tastatura_i_raspored() {
    let mut g = nova(Istorija::default(), 55);
    let mut b = Robot::new(55, 100);
    g.op.prikaz = Nacin::Siroko;
    g.op.preskoci = true;
    g.postavi_tv();
    g.ekran(1920, 1080);
    g.pocni(false);

    while g.panel != Panel::Izbor || !g.dozvoljen_izbor {
        g.napred(0.2);
        if g.moze_da_preskoci() {
            g.taster(Taster::Potvrda);
        }
    }

    // otvori Podesavanja preko TV menija i ukljuci sistemsku Android TV tastaturu (kartica Igra, red Tastatura)
    g.taster(Taster::Izlaz);
    let koraka_podesi = if podaci().remake { 1 } else { 3 };
    for _ in 0..koraka_podesi {
        g.taster(Taster::Dole);
    }
    g.taster(Taster::Potvrda);
    assert!(g.podesava && !g.op.sistemska_tastatura);
    g.taster(Taster::Levo); // kartica Igra
    (0..4).for_each(|_| g.taster(Taster::Dole)); // red Tastatura
    g.taster(Taster::Potvrda);
    assert!(g.op.sistemska_tastatura);
    let sc_pod = g.scena();
    assert!(sc_pod.iter().any(|c| matches!(c, Crtez::Tekst(t, ..) if t == "Android")));
    b.vidi(&mut g);
    g.taster(Taster::Izlaz);
    assert!(!g.podesava);

    // izaberi pitanje i dodji do unosa odgovora; kucaju se samo pitanja bez ponudjenih odgovora
    g.pitanja.retain(|p| p.slovo.is_empty());
    g.taster(Taster::Potvrda);
    while !g.unos_ukljucen {
        g.napred(0.2);
        if g.moze_da_preskoci() {
            g.taster(Taster::Potvrda);
        }
    }
    // sa sistemskom tastaturom nasa ugradjena tastatura se NE crta, a trazi_sistemski_unos je true
    assert!(!g.trazi_tekst());
    assert!(g.trazi_sistemski_unos());
    assert!(g.mesto_unosa().is_some());
    assert!(g.unos_prazan());

    // simuliraj prilagodjavanje rasporeda iznad Android TV tastature (gornjih 58% ekrana: 1920x626)
    g.ekran(1920, 626);
    assert!(g.izduzeno);
    assert_eq!(g.platno(), (4000.0 / 3.0, 600.0));
    let sc_ime = g.scena();
    assert!(sc_ime.iter().any(|c| matches!(c, Crtez::Slika(i, ..) if i == "UI_DUGO")));
    b.vidi(&mut g);

    // unesi tacan odgovor kao sto stize iz Android TV IME (Tekst + Potvrda)
    let odg = g.trenutno_pitanje().odgovor.split(';').next().unwrap().to_string();
    for ch in odg.chars() {
        g.taster(if ch == ' ' { Taster::Razmak } else { Taster::Slovo(ch) });
    }
    assert!(!g.unos_prazan());
    g.taster(Taster::Potvrda);
    assert!(!g.trazi_sistemski_unos());

    // po zatvaranju Android TV tastature ceo raspored se vraca na punih 1920x1080 (UI_SIROKO)
    g.ekran(1920, 1080);
    assert!(!g.izduzeno);
    assert_eq!(g.platno(), (3200.0 / 3.0, 600.0));
    let sc_pun = g.scena();
    assert!(sc_pun.iter().any(|c| matches!(c, Crtez::Slika(i, ..) if i == "UI_SIROKO")));
    b.vidi(&mut g);

    // i u igri u drustvu unos imena aktivira sistemski unos i MP_DUGO iznad tastature
    if !podaci().remake {
        g.drustvo_prozor(true);
        // fokusiraj polje imena preko daljinskog (boja -> desno na ime -> Potvrda)
        g.taster(Taster::Izlaz); // zatvori ako nista, ili ponovo otvori
        g.drustvo_prozor(true);
        // direktno otvori unos imena prvog igraca: pritisni Gore pa Levo dok ne udje u ime
        // brze: u drustvo meniju testiraj sa sistemskom tastaturom i vracanjem na ugradjenu
        g.drustvo.taster(Taster::Gore, &mut g.mini.liste, &g.kat, &g.pitanja, 1);
        g.ekran(1920, 626);
        let sc_mp = g.scena();
        assert!(sc_mp.iter().any(|c| matches!(c, Crtez::Slika(i, ..) if i == "MP_DUGO")));
        b.vidi(&mut g);
        g.ekran(1920, 1080);
        g.drustvo_prozor(false);
    }

    // vrati opciju na Ugradjenu tastaturu i proveri da se ona ponovo aktivira
    g.podesavanja(true);
    g.taster(Taster::Levo);
    (0..4).for_each(|_| g.taster(Taster::Dole));
    g.taster(Taster::Potvrda);
    assert!(!g.op.sistemska_tastatura);
    let sc_ugr = g.scena();
    assert!(sc_ugr.iter().any(|c| matches!(c, Crtez::Tekst(t, ..) if t == "Ugrađena u igru")));
    g.taster(Taster::Izlaz);
}

/// Voditelj iz originalnog kviza vodi i igru u drustvu: najavljuje klikere, pita gde se stavljaju i javlja kraj vremena.
#[test]
fn voditelj_u_drustvu() {
    use klikeri::partija::Faza;
    if podaci().remake {
        return;
    }
    let mut g = nova(Istorija::default(), 21);
    g.pocni(false);
    g.drustvo_prozor(true);
    g.drustvo.igraci = vec![("Ana".into(), 1), ("Bane".into(), 2)];
    g.drustvo.duzina = 6;
    g.drustvo.kazna = true;
    g.postavi_daljinski(true);
    g.taster(Taster::Potvrda);
    let (mut najave, mut efekti, mut nosi) = (HashSet::new(), HashSet::new(), 0);
    let mut r = Slucaj::new(4);
    for _ in 0..200_000 {
        let Some(f) = g.drustvo.p.as_ref().map(|p| p.faza) else { break };
        g.dogadjaji.clear();
        match f {
            Faza::Kraj => break,
            Faza::Izbor => g.taster(Taster::Potvrda),
            Faza::Zadatak if r.br(1500) == 0 => g.drustvo.p.as_mut().unwrap().za_probu_resi(),
            Faza::Postavlja if r.br(4) == 0 => g.taster([Taster::Desno, Taster::Dole, Taster::Potvrda][r.br(3)]),
            Faza::Redosled | Faza::Najava | Faza::Ishod | Faza::Nudi if r.br(20) == 0 => g.taster(Taster::Potvrda),
            _ => {}
        }
        g.napred(0.1);
        for d in &g.dogadjaji {
            match d {
                Dogadjaj::Najava(s) | Dogadjaj::Lice(s) => {
                    ima_zvuk(s);
                    nosi += (s.starts_with("K019") || s.starts_with("K02") && s[..4] <= *"K023") as usize;
                    najave.insert(s[..4].to_string());
                }
                Dogadjaj::Efekat(n) => _ = efekti.insert(*n),
                _ => {}
            }
        }
    }
    assert_eq!(g.drustvo.p.as_ref().unwrap().faza, Faza::Kraj);
    println!("{najave:?} {efekti:?} {nosi}");
    for n in ["K044", "K045", "K061", "K025", "K027"] {
        assert!(najave.contains(n), "voditelj nije rekao {n}: {najave:?}");
    }
    assert!(nosi >= 12, "najavljeno samo {nosi} polja");
    // otkucaji, pomeranje krstica, spustanje i brojanje bodova
    assert!([7, 3, 4, 2].iter().all(|n| efekti.contains(n)), "{efekti:?}");
}

/// AI glas iz verzije 1.1.0: nova pitanja se cuju, a u podesavanjima mogu da se utisaju bez ponovnog pokretanja.
#[test]
fn ai_glas_se_ukljucuje_i_iskljucuje() {
    let mut g = nova(Istorija::default(), 1);
    if g.kat.ai_glas.is_empty() {
        return;
    }
    assert!(g.op.ima_ai_glas && g.op.ai_glas);
    let ima = |g: &Igra| ["N1_P01_12", "N4_P03_17", "N3_A01_20", "M_01"].map(|i| g.kat.zvuk.contains_key(i));
    assert_eq!(ima(&g), [true; 4]);
    let svih = g.kat.zvuk.len();
    // red u kartici Zvuk
    g.podesavanja(true);
    let (k, y) = klikeri::opcije::mesto_reda(&g.op, klikeri::opcije::AI_GLAS).unwrap();
    let (a, c) = klikeri::opcije::sredina_kartice(k);
    g.pritisak(222. + a, 139. + c);
    g.pritisak(222. + 380., 139. + y);
    assert!(!g.op.ai_glas);
    assert_eq!(ima(&g), [false; 4]);
    assert!(g.op.pisi().contains("ai_glas 0"));
    g.pritisak(222. + 380., 139. + y);
    assert_eq!((g.kat.zvuk.len(), ima(&g)), (svih, [true; 4]));
}
