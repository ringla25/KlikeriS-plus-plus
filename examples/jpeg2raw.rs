fn main() { let a: Vec<String> = std::env::args().collect(); let s = klikeri::jpeg::ucitaj(&std::fs::read(&a[1]).unwrap()).unwrap(); std::fs::write(&a[2], s.px).unwrap(); }
