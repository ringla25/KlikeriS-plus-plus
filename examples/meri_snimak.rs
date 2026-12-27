//! Koliko traje dekodovanje jednog kadra: cargo run --release --example meri_snimak -- fajl.klv
use klikeri::video_kodek::Video;
fn main() {
    for f in std::env::args().skip(1) {
        let mut v = Video::otvori(std::fs::read(&f).unwrap()).unwrap();
        let (mut n, mut naj, mut zbir) = (0u32, 0f64, 0u64);
        let t = std::time::Instant::now();
        loop {
            let p = std::time::Instant::now();
            let Some(k) = v.sledeci() else { break };
            zbir = k.p.iter().flatten().step_by(7).fold(zbir, |a, b| a.wrapping_mul(31).wrapping_add(*b as u64));
            naj = naj.max(p.elapsed().as_secs_f64());
            n += 1;
        }
        println!("{f}: {}x{} {} sl/s, {n} kadrova, prosek {:.2} ms, najduze {:.2} ms, otisak {zbir:x}", v.w, v.h, v.fps, t.elapsed().as_secs_f64() * 1000.0 / n as f64, naj * 1000.0);
    }
}
