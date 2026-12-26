//! Podaci igre leze ili u obicnom folderu ili u .apk paketu (na telefonu), a ostatak igre ne mora to da zna.
use crate::zip::{self, Unos};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Mesto podataka u paketu; Android sve van ovog foldera smatra kodom ili slikama za sistem.
pub const U_PAKETU: &str = "assets/data/";

pub enum Skladiste {
    Folder(PathBuf),
    Paket { f: Mutex<File>, fajlovi: HashMap<String, Unos>, folderi: HashMap<String, Vec<String>> },
}
impl Skladiste {
    pub fn otvori(p: &Path) -> Skladiste {
        let paket = || {
            let mut f = File::open(p).ok().filter(|_| p.is_file())?;
            let (mut fajlovi, mut folderi) = (HashMap::new(), HashMap::<String, Vec<String>>::new());
            for u in zip::spisak(&mut f)?.0 {
                let Some(ime) = u.ime.strip_prefix(U_PAKETU).filter(|i| u.metod == 0 && !i.ends_with('/')) else { continue };
                // svaki folder na putu zna sta je u njemu
                let mut deo = ime;
                while let Some((d, i)) = deo.rsplit_once('/') {
                    let s = folderi.entry(d.to_string()).or_default();
                    if deo == ime || !s.iter().any(|x| x == i) {
                        s.push(i.to_string());
                    }
                    deo = d;
                }
                fajlovi.insert(ime.to_string(), u);
            }
            Some(Skladiste::Paket { f: Mutex::new(f), fajlovi, folderi })
        };
        paket().unwrap_or_else(|| Skladiste::Folder(p.into()))
    }
    /// Prvih `n` bajtova, ili manje ako je fajl kraci.
    pub fn pocetak(&self, ime: &str, n: usize) -> Option<Vec<u8>> {
        let mut o = vec![];
        match self {
            Skladiste::Folder(d) if n == usize::MAX => return fs::read(d.join(ime)).ok(),
            Skladiste::Folder(d) => _ = File::open(d.join(ime)).ok()?.take(n as u64).read_to_end(&mut o).ok()?,
            Skladiste::Paket { f, fajlovi, .. } => {
                let u = fajlovi.get(ime)?;
                let mut f = f.lock().unwrap();
                let poc = zip::mesto(&mut *f, u)?;
                f.seek(SeekFrom::Start(poc)).ok()?;
                o.resize(n.min(u.sazeto as usize), 0);
                f.read_exact(&mut o).ok()?;
            }
        }
        Some(o)
    }
    pub fn citaj(&self, ime: &str) -> Option<Vec<u8>> {
        self.pocetak(ime, usize::MAX)
    }
    pub fn tekst(&self, ime: &str) -> String {
        self.citaj(ime).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default()
    }
    pub fn ima(&self, ime: &str) -> bool {
        match self {
            Skladiste::Folder(d) => d.join(ime).exists(),
            Skladiste::Paket { fajlovi, .. } => fajlovi.contains_key(ime),
        }
    }
    /// Imena svega u folderu.
    pub fn spisak(&self, folder: &str) -> Vec<String> {
        match self {
            Skladiste::Folder(d) => fs::read_dir(d.join(folder)).into_iter().flatten().flatten().map(|f| f.file_name().to_string_lossy().into()).collect(),
            Skladiste::Paket { folderi, .. } => folderi.get(folder).cloned().unwrap_or_default(),
        }
    }
    /// Imena fajlova sa datim nastavkom, bez nastavka.
    pub fn sa_nastavkom(&self, folder: &str, nastavak: &str) -> Vec<String> {
        self.spisak(folder).into_iter().filter_map(|i| i.rsplit_once('.').filter(|x| x.1 == nastavak).map(|x| x.0.to_string())).collect()
    }
}
