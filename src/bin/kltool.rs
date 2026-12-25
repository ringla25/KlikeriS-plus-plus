//! Alat za pakovanje: sirovi yuv420p kadrovi -> KLV, sirovi s16le -> KLA.
use klikeri::{audio_kodek, video_kodek::*};
use std::io::{Read, Write};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let br = |i: usize| a[i].parse::<f32>().expect("broj");
    match a.first().map(String::as_str) {
        // video SIRINA VISINA FPS Q IZLAZ  < yuv420p
        Some("video") => {
            let (w, h, q) = (br(1) as usize, br(2) as usize, br(4));
            let (mut st, mut telo, mut n) = (Stanje::new(w, h, q), Vec::new(), 0);
            let mut k = Kadar::new(w, h);
            let mut ul = std::io::stdin().lock();
            while k.p.iter_mut().all(|p| ul.read_exact(p).is_ok()) {
                let d = st.kodiraj(&k);
                telo.extend((d.len() as u32).to_le_bytes());
                telo.extend(d);
                n += 1;
            }
            let mut o = zaglavlje(w, h, br(3) as u32, q, n);
            o.extend(telo);
            println!("{} kadrova={n} bajtova={}", a[5], o.len());
            std::fs::write(&a[5], o).expect("pisanje");
        }
        // zvuk HZ IZLAZ < s16le mono
        Some("zvuk") => {
            let mut b = Vec::new();
            std::io::stdin().read_to_end(&mut b).expect("citanje");
            let s: Vec<i16> = b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
            let o = audio_kodek::kodiraj(&s, br(1) as u32);
            assert!(audio_kodek::dekodiraj(&o).unwrap().1 == s, "provera zvuka nije prosla");
            std::fs::write(&a[2], o).expect("pisanje");
        }
        // prikazi ULAZ > yuv420p (za proveru kodeka)
        Some("prikazi") => {
            let mut v = Video::otvori(std::fs::read(&a[1]).expect("citanje")).expect("format");
            let mut o = std::io::stdout().lock();
            while let Some(k) = v.sledeci() {
                k.p.iter().for_each(|p| o.write_all(p).expect("pisanje"));
            }
        }
        // slusaj ULAZ > s16le
        Some("slusaj") => {
            let (_, s) = audio_kodek::dekodiraj(&std::fs::read(&a[1]).expect("citanje")).expect("format");
            let b: Vec<u8> = s.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::io::stdout().write_all(&b).expect("pisanje");
        }
        _ => eprintln!("kltool video|zvuk|prikazi ..."),
    }
}
