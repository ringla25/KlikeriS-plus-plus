//! Proverava dekoder: avi2yuv FAJL.avi > kadrovi.yuv
use std::io::Write;
fn main() {
    let f = std::env::args().nth(1).expect("avi2yuv FAJL.avi");
    let mut s = klikeri::ms_video::Snimak::otvori(std::fs::read(f).unwrap()).expect("nije AVI");
    let mut o = std::io::BufWriter::new(std::io::stdout());
    while let Some(k) = s.sledeci() {
        k.p.iter().for_each(|r| o.write_all(r).unwrap());
    }
}
