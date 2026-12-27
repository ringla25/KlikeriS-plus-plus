//! Jedino mesto koje zna za SDL3. Zamena biblioteke znaci zamenu samo ovog fajla.
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr::null_mut;

type P = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Okvir {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RectI {
    x: c_int,
    y: c_int,
    w: c_int,
    h: c_int,
}
#[repr(C)]
struct Zvucni {
    format: u32,
    kanala: c_int,
    hz: c_int,
}
#[repr(C)]
struct Vrsta(*const c_char, *const c_char);
type Izabrano = extern "C" fn(P, *const *const c_char, c_int);
/// sta je korisnik izabrao u sistemskom prozoru; odgovor moze da stigne iz druge niti
static IZBOR: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
extern "C" fn izabrano(_: P, l: *const *const c_char, _: c_int) {
    let s = unsafe { if l.is_null() || (*l).is_null() { return } else { tekst(*l) } };
    *IZBOR.lock().unwrap() = Some(s);
}
type Povratni = extern "C" fn(P, P, c_int, c_int);

#[link(name = "SDL3")]
extern "C" {
    fn SDL_Init(f: u32) -> bool;
    fn SDL_Quit();
    fn SDL_GetError() -> *const c_char;
    fn SDL_SetHint(a: *const c_char, b: *const c_char) -> bool;
    fn SDL_SetAppMetadata(a: *const c_char, b: *const c_char, c: *const c_char) -> bool;
    fn SDL_CreateWindow(t: *const c_char, w: c_int, h: c_int, f: u64) -> P;
    fn SDL_SetWindowFullscreen(w: P, da: bool) -> bool;
    fn SDL_SetWindowMinimumSize(w: P, a: c_int, b: c_int) -> bool;
    fn SDL_GetWindowSize(w: P, a: *mut c_int, b: *mut c_int) -> bool;
    fn SDL_SetWindowIcon(w: P, s: P) -> bool;
    fn SDL_CreateSurfaceFrom(w: c_int, h: c_int, f: u32, p: *mut c_void, pitch: c_int) -> P;
    fn SDL_DestroySurface(s: P);
    fn SDL_CreateRenderer(w: P, ime: *const c_char) -> P;
    fn SDL_GetRendererName(r: P) -> *const c_char;
    fn SDL_GetCurrentVideoDriver() -> *const c_char;
    fn SDL_GetCurrentAudioDriver() -> *const c_char;
    fn SDL_SetRenderVSync(r: P, v: c_int) -> bool;
    fn SDL_GetRenderOutputSize(r: P, w: *mut c_int, h: *mut c_int) -> bool;
    fn SDL_CreateTexture(r: P, f: u32, a: c_int, w: c_int, h: c_int) -> P;
    fn SDL_DestroyTexture(t: P);
    fn SDL_SetTextureBlendMode(t: P, m: u32) -> bool;
    fn SDL_SetTextureAlphaMod(t: P, a: u8) -> bool;
    fn SDL_GetGamepads(n: *mut c_int) -> *mut u32;
    fn SDL_OpenGamepad(id: u32) -> P;
    fn SDL_CloseGamepad(g: P);
    fn SDL_GetGamepadFromID(id: u32) -> P;
    fn SDL_RumbleGamepad(g: P, nisko: u16, visoko: u16, ms: u32) -> bool;
    fn SDL_SetTextureColorMod(t: P, r: u8, g: u8, b: u8) -> bool;
    fn SDL_UpdateTexture(t: P, r: *const c_void, p: *const c_void, pitch: c_int) -> bool;
    fn SDL_UpdateYUVTexture(t: P, r: *const c_void, y: *const u8, yp: c_int, u: *const u8, up: c_int, v: *const u8, vp: c_int) -> bool;
    fn SDL_RenderTexture(r: P, t: P, a: *const Okvir, b: *const Okvir) -> bool;
    fn SDL_SetRenderDrawBlendMode(r: P, m: u32) -> bool;
    fn SDL_SetRenderDrawColor(r: P, a: u8, b: u8, c: u8, d: u8) -> bool;
    fn SDL_RenderFillRect(r: P, o: *const Okvir) -> bool;
    fn SDL_RenderClear(r: P) -> bool;
    fn SDL_RenderPresent(r: P) -> bool;
    fn SDL_RenderReadPixels(r: P, o: *const c_void) -> P;
    fn SDL_SaveBMP(s: P, f: *const c_char) -> bool;
    fn SDL_PollEvent(e: *mut u8) -> bool;
    fn SDL_StartTextInput(w: P) -> bool;
    fn SDL_StopTextInput(w: P) -> bool;
    fn SDL_SetTextInputArea(w: P, r: *const RectI, cursor: c_int) -> bool;
    fn SDL_ScreenKeyboardShown(w: P) -> bool;
    fn SDL_GetRenderSafeArea(r: P, rect: *mut RectI) -> bool;
    fn SDL_GetClipboardText() -> *mut c_char;
    fn SDL_free(p: P);
    fn SDL_ShowOpenFileDialog(cb: Izabrano, u: P, w: P, f: *const Vrsta, n: c_int, gde: *const c_char, vise: bool);
    fn SDL_ShowOpenFolderDialog(cb: Izabrano, u: P, w: P, gde: *const c_char, vise: bool);
    fn SDL_CreateSystemCursor(i: c_int) -> P;
    fn SDL_SetCursor(c: P) -> bool;
    fn SDL_ShowSimpleMessageBox(f: u32, a: *const c_char, b: *const c_char, w: P) -> bool;
    fn SDL_OpenAudioDeviceStream(d: u32, s: *const Zvucni, cb: Povratni, u: P) -> P;
    fn SDL_ResumeAudioStreamDevice(s: P) -> bool;
    fn SDL_DestroyAudioStream(s: P);
    fn SDL_PutAudioStreamData(s: P, b: *const c_void, n: c_int) -> bool;
}

const RGBA: u32 = 376840196;
const YUV420: u32 = 1448433993;
const PREMNOZENO: u32 = 0x10;
const MNOZI: u32 = 0x4;

fn c(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap()
}
fn tekst(p: *const c_char) -> String {
    if p.is_null() { "?".into() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into() }
}
pub fn greska() -> String {
    tekst(unsafe { SDL_GetError() })
}
/// Prozorcic sa porukom, za slucaj kad igra ne moze ni da se pokrene.
pub fn poruka(s: &str) {
    unsafe { SDL_ShowSimpleMessageBox(0x10, c("KlikeriS++").as_ptr(), c(s).as_ptr(), null_mut()) };
}

/// Na telefonu nema terminala, pa poruke idu u sistemski dnevnik (adb logcat -s Klikeri).
#[cfg(target_os = "android")]
pub fn dnevnik(s: &str) {
    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(vaznost: c_int, ko: *const c_char, sta: *const c_char) -> c_int;
    }
    unsafe { __android_log_write(6, c("Klikeri").as_ptr(), c(s).as_ptr()) };
}

#[derive(Debug, Clone, PartialEq)]
pub enum Ulaz {
    Zatvori,
    Velicina,
    IzgubljeneTeksture,
    /// kod tastera, ctrl, alt, ponavljanje
    Taster(u32, bool, bool, bool),
    Tekst(String),
    /// fajl ili folder prevucen u prozor
    Fajl(String),
    /// polozaj u delovima prozora (0..1), pa radi i kad je ekran skaliran
    Mis(f32, f32),
    MisNapolju,
    /// prozor vise nije onaj sa kojim se radi
    BezFokusa,
    /// dugme na dzojstiku (raspored kao Xbox, brojevi iz SDL-a) i da li je pritisnuto
    Dzojstik(u8, bool),
    /// osa dzojstika od -1 do 1: levi stik 0 i 1, desni 2 i 3
    Osa(u8, f32),
    Pritisak(f32, f32),
    Otpust(f32, f32),
}

pub struct Tekstura {
    t: P,
    pub w: usize,
    pub h: usize,
}
impl Drop for Tekstura {
    fn drop(&mut self) {
        unsafe { SDL_DestroyTexture(self.t) }
    }
}

pub struct Ekran {
    prozor: P,
    r: P,
    ruka: P,
    strelica: P,
    kursor_ruka: bool,
    pub ceo: bool,
}
impl Ekran {
    pub fn otvori(ceo: bool, w: i32, h: i32) -> Result<Ekran, String> {
        unsafe {
            SDL_SetAppMetadata(c("KlikeriS++").as_ptr(), c(env!("CARGO_PKG_VERSION")).as_ptr(), c("klikeri").as_ptr());
            // Prvo prirodni put na Plasmi (Wayland, Vulkan, PipeWire), pa rezerve.
            // na Windowsu SDL sam bira najbolje
            if cfg!(target_os = "linux") {
                SDL_SetHint(c("SDL_VIDEO_DRIVER").as_ptr(), c("wayland,x11").as_ptr());
                SDL_SetHint(c("SDL_AUDIO_DRIVER").as_ptr(), c("pipewire,pulseaudio,alsa").as_ptr());
                SDL_SetHint(c("SDL_RENDER_DRIVER").as_ptr(), c("vulkan,gpu,opengl,software").as_ptr());
            }
            SDL_SetHint(c("SDL_ANDROID_TRAP_BACK_BUTTON").as_ptr(), c("1").as_ptr());
            // daljinski ostaje tastatura, inace bi ga SDL prijavio kao dzojstik
            SDL_SetHint(c("SDL_TV_REMOTE_AS_JOYSTICK").as_ptr(), c("0").as_ptr());
            SDL_SetHint(c("SDL_ORIENTATIONS").as_ptr(), c(if cfg!(feature = "tv") { "LandscapeLeft LandscapeRight" } else { "LandscapeLeft LandscapeRight Portrait PortraitUpsideDown" }).as_ptr());
            SDL_SetHint(c("SDL_AUDIO_DEVICE_STREAM_ROLE").as_ptr(), c("Game").as_ptr());
            if !SDL_Init(32) {
                return Err(greska());
            }
            // bez dzojstika igra radi dalje
            SDL_Init(0x2000);
            let prozor = SDL_CreateWindow(c("KlikeriS++").as_ptr(), w, h, 32 | 8192 | ceo as u64);
            if prozor.is_null() {
                return Err(greska());
            }
            SDL_SetWindowMinimumSize(prozor, 400, 400);
            let r = SDL_CreateRenderer(prozor, std::ptr::null());
            if r.is_null() {
                return Err(greska());
            }
            SDL_SetRenderVSync(r, 1);
            SDL_SetRenderDrawBlendMode(r, 1);
            // na telefonu bi ovo otvorilo tastaturu preko cele igre; tamo igra crta svoju
            if cfg!(not(target_os = "android")) {
                SDL_StartTextInput(prozor);
            }
            Ok(Ekran { prozor, r, ruka: SDL_CreateSystemCursor(11), strelica: SDL_CreateSystemCursor(0), kursor_ruka: false, ceo })
        }
    }
    /// Otvara sistemski prozor za izbor; odgovor se posle uzima iz `izabrano`.
    pub fn biraj(&self, folder: bool) {
        *IZBOR.lock().unwrap() = None;
        unsafe {
            if folder {
                SDL_ShowOpenFolderDialog(izabrano, null_mut(), self.prozor, std::ptr::null(), false);
            } else {
                // SDL koristi ove tekstove i posle povratka iz funkcije, zato ostaju zauvek
                let v = Box::leak(Box::new([Vrsta(c("Originalni disk (.iso ili Setup.exe)").into_raw(), c("iso;ISO;bin;exe").into_raw())]));
                SDL_ShowOpenFileDialog(izabrano, null_mut(), self.prozor, v.as_ptr(), 1, std::ptr::null(), false);
            }
        }
    }
    pub fn izabrano(&self) -> Option<String> {
        IZBOR.lock().unwrap().take()
    }
    pub fn iz_ostave(&self) -> String {
        unsafe {
            let p = SDL_GetClipboardText();
            let s = if p.is_null() { String::new() } else { tekst(p) };
            SDL_free(p.cast());
            s
        }
    }
    pub fn opis(&self) -> String {
        unsafe { format!("prozor={} crtanje={}", tekst(SDL_GetCurrentVideoDriver()), tekst(SDL_GetRendererName(self.r))) }
    }
    pub fn ikona(&self, w: usize, h: usize, px: &mut [u8]) {
        unsafe {
            let s = SDL_CreateSurfaceFrom(w as i32, h as i32, RGBA, px.as_mut_ptr().cast(), w as i32 * 4);
            if !s.is_null() {
                SDL_SetWindowIcon(self.prozor, s);
                SDL_DestroySurface(s);
            }
        }
    }
    pub fn ceo_ekran(&mut self, da: bool) {
        self.ceo = da;
        unsafe { SDL_SetWindowFullscreen(self.prozor, da) };
    }
    /// Velicina slike u pravim pikselima.
    pub fn velicina(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        unsafe { SDL_GetRenderOutputSize(self.r, &mut w, &mut h) };
        (w.max(1), h.max(1))
    }
    /// Ukljucuje ili gasi sistemsku ekran-tastaturu (Android TV IME) i zadaje oblast polja za unos.
    pub fn tekst_unos(&self, da: bool, oblast: Option<Okvir>) {
        unsafe {
            if da {
                if let Some(o) = oblast {
                    let r = RectI { x: o.x.round() as c_int, y: o.y.round() as c_int, w: o.w.round().max(1.0) as c_int, h: o.h.round().max(1.0) as c_int };
                    SDL_SetTextInputArea(self.prozor, &r, 0);
                }
                SDL_StartTextInput(self.prozor);
            } else {
                SDL_StopTextInput(self.prozor);
            }
        }
    }
    /// Da li Android trenutno prikazuje sistemsku tastaturu na ekranu.
    pub fn ekran_tastatura_vidljiva(&self) -> bool {
        unsafe { SDL_ScreenKeyboardShown(self.prozor) }
    }
    /// Koliko piksela pri dnu ekrana zauzima sistemski element (npr. Android TV tastatura), po SDL safe area.
    pub fn bezbedno_dole(&self) -> f32 {
        let (_, h) = self.velicina();
        let mut r = RectI::default();
        if unsafe { SDL_GetRenderSafeArea(self.r, &mut r) } && r.h > 0 {
            (h - (r.y + r.h)).max(0) as f32
        } else {
            0.0
        }
    }
    pub fn vsync(&self, da: bool) {
        unsafe { SDL_SetRenderVSync(self.r, da as c_int) };
    }
    pub fn vibriraj(&self, jacina: f32, ms: u32) {
        let v = (jacina.clamp(0.0, 1.0) * 65535.0) as u16;
        unsafe {
            let mut n = 0;
            let l = SDL_GetGamepads(&mut n);
            for i in 0..if l.is_null() { 0 } else { n as usize } {
                let g = SDL_GetGamepadFromID(*l.add(i));
                if !g.is_null() {
                    SDL_RumbleGamepad(g, v, v / 2, ms);
                }
            }
            SDL_free(l.cast());
        }
    }
    /// Poruka Java delu na telefonu: 0 slobodno, 1 polozeno, 2 uspravno.
    #[cfg(target_os = "android")]
    pub fn polozaj(&self, p: u8) {
        extern "C" {
            fn SDL_SendAndroidMessage(command: u32, param: c_int) -> bool;
        }
        unsafe { SDL_SendAndroidMessage(0x8001, p as c_int) };
    }
    #[cfg(not(target_os = "android"))]
    pub fn polozaj(&self, _: u8) {}
    /// Providnost cele slike 0..1; boje su premnozene, pa se menjaju zajedno sa njom.
    /// Isto za snimak, cija slika nije premnozena providnoscu.
    pub fn providnost_snimka(&self, t: &Tekstura, a: f32) {
        unsafe { SDL_SetTextureAlphaMod(t.t, (a.clamp(0.0, 1.0) * 255.0) as u8) };
    }
    pub fn providnost(&self, t: &Tekstura, a: f32) {
        let v = (a.clamp(0.0, 1.0) * 255.0) as u8;
        unsafe {
            SDL_SetTextureAlphaMod(t.t, v);
            SDL_SetTextureColorMod(t.t, v, v, v);
        }
    }
    pub fn pokazi_ruku(&mut self, da: bool) {
        if da != self.kursor_ruka {
            self.kursor_ruka = da;
            unsafe { SDL_SetCursor(if da { self.ruka } else { self.strelica }) };
        }
    }

    /// Slika sa vec premnozenom providnoscu.
    pub fn slika(&self, w: usize, h: usize, px: &[u8]) -> Option<Tekstura> {
        assert_eq!(px.len(), w * h * 4);
        unsafe {
            let t = SDL_CreateTexture(self.r, RGBA, 0, w as i32, h as i32);
            if t.is_null() {
                return None;
            }
            SDL_UpdateTexture(t, std::ptr::null(), px.as_ptr().cast(), w as i32 * 4);
            SDL_SetTextureBlendMode(t, PREMNOZENO);
            Some(Tekstura { t, w, h })
        }
    }
    /// Slika koja sve ispod sebe pomnozi svojom bojom.
    pub fn slika_mnozi(&self, w: usize, h: usize, px: &[u8]) -> Option<Tekstura> {
        self.slika(w, h, px).inspect(|t| unsafe { _ = SDL_SetTextureBlendMode(t.t, MNOZI) })
    }
    /// Nova sadrzina iste velicine.
    pub fn osvezi(&self, t: &Tekstura, px: &[u8]) {
        assert_eq!(px.len(), t.w * t.h * 4);
        unsafe { SDL_UpdateTexture(t.t, std::ptr::null(), px.as_ptr().cast(), t.w as i32 * 4) };
    }
    pub fn video(&self, w: usize, h: usize) -> Option<Tekstura> {
        let t = unsafe { SDL_CreateTexture(self.r, YUV420, 1, w as i32, h as i32) };
        unsafe { SDL_SetTextureBlendMode(t, 1) };
        (!t.is_null()).then_some(Tekstura { t, w, h })
    }
    pub fn kadar(&self, t: &Tekstura, p: &[Vec<u8>; 3]) {
        let w = t.w as i32;
        assert!(p[0].len() == t.w * t.h && p[1].len() == t.w * t.h / 4 && p[2].len() == t.w * t.h / 4);
        unsafe { SDL_UpdateYUVTexture(t.t, std::ptr::null(), p[0].as_ptr(), w, p[1].as_ptr(), w / 2, p[2].as_ptr(), w / 2) };
    }
    pub fn crtaj(&self, t: &Tekstura, deo: Option<Okvir>, gde: Okvir) {
        unsafe { SDL_RenderTexture(self.r, t.t, deo.as_ref().map_or(std::ptr::null(), |d| d), &gde) };
    }
    pub fn oboji(&self, t: &Tekstura, b: [u8; 3]) {
        unsafe { SDL_SetTextureColorMod(t.t, b[0], b[1], b[2]) };
    }
    pub fn popuni(&self, b: [u8; 4], o: Okvir) {
        unsafe {
            SDL_SetRenderDrawColor(self.r, b[0], b[1], b[2], b[3]);
            SDL_RenderFillRect(self.r, &o);
        }
    }
    pub fn ocisti(&self) {
        unsafe {
            SDL_SetRenderDrawColor(self.r, 0, 0, 0, 255);
            SDL_RenderClear(self.r);
        }
    }
    /// Ceka osvezavanje ekrana. Vraca false ako prozor trenutno ne moze da se crta.
    pub fn prikazi(&self) -> bool {
        unsafe { SDL_RenderPresent(self.r) }
    }
    pub fn snimi(&self, fajl: &str) -> bool {
        unsafe {
            let s = SDL_RenderReadPixels(self.r, std::ptr::null());
            if s.is_null() {
                return false;
            }
            let ok = SDL_SaveBMP(s, c(fajl).as_ptr());
            SDL_DestroySurface(s);
            ok
        }
    }

    pub fn ulazi(&self) -> Vec<Ulaz> {
        #[repr(C, align(8))]
        struct Sirov([u8; 128]);
        let mut e = Sirov([0; 128]);
        let mut o = vec![];
        let (mut pw, mut ph) = (0, 0);
        unsafe { SDL_GetWindowSize(self.prozor, &mut pw, &mut ph) };
        while unsafe { SDL_PollEvent(e.0.as_mut_ptr()) } {
            let u32_ = |i: usize| u32::from_ne_bytes(e.0[i..i + 4].try_into().unwrap());
            let f = |i: usize| f32::from_bits(u32_(i));
            let xy = || (f(28) / pw.max(1) as f32, f(32) / ph.max(1) as f32);
            match u32_(0) {
                256 | 257 | 528 => o.push(Ulaz::Zatvori),
                519 | 532 | 533 => o.push(Ulaz::Velicina),
                // 259: telefon sklanja igru sa ekrana
                527 | 259 => o.push(Ulaz::BezFokusa),
                525 => o.push(Ulaz::MisNapolju),
                768 => {
                    let m = u16::from_ne_bytes([e.0[32], e.0[33]]);
                    o.push(Ulaz::Taster(u32_(28), m & 192 != 0, m & 768 != 0, e.0[37] != 0));
                }
                771 => {
                    let p = usize::from_ne_bytes(e.0[24..32].try_into().unwrap()) as *const c_char;
                    if !p.is_null() {
                        o.push(Ulaz::Tekst(tekst(p)));
                    }
                }
                1024 => o.push(Ulaz::Mis(xy().0, xy().1)),
                1025 if e.0[24] == 1 => o.push(Ulaz::Pritisak(xy().0, xy().1)),
                1026 if e.0[24] == 1 => o.push(Ulaz::Otpust(xy().0, xy().1)),
                0x1000 => {
                    let p = usize::from_ne_bytes(e.0[40..48].try_into().unwrap()) as *const c_char;
                    if !p.is_null() {
                        o.push(Ulaz::Fajl(tekst(p)));
                    }
                }
                0x650 => o.push(Ulaz::Osa(e.0[20], (i16::from_ne_bytes([e.0[24], e.0[25]]) as f32 / 32767.0).max(-1.0))),
                0x651 | 0x652 => o.push(Ulaz::Dzojstik(e.0[20], u32_(0) == 0x651)),
                0x653 => _ = unsafe { SDL_OpenGamepad(u32_(16)) },
                0x654 => unsafe {
                    let g = SDL_GetGamepadFromID(u32_(16));
                    if !g.is_null() {
                        SDL_CloseGamepad(g);
                    }
                },
                8192..=8194 => o.push(Ulaz::IzgubljeneTeksture),
                _ => {}
            }
        }
        o
    }
}

// ---------------------------------------------------------------- zvuk

/// Izvor zvuka: puni stereo uzorke (L, D, L, D...) sa 48 kHz.
pub trait Izvor: Send + Sync + 'static {
    fn puni(&self, o: &mut [f32]);
}
pub struct Zvucnik {
    s: P,
}
extern "C" fn trazi<I: Izvor>(u: P, s: P, fali: c_int, _: c_int) {
    let izvor = unsafe { &*(u as *const I) };
    let mut b = [0f32; 1024];
    let mut n = (fali.max(0) as usize).div_ceil(8) * 2;
    while n > 0 {
        let k = n.min(b.len());
        b[..k].fill(0.0);
        izvor.puni(&mut b[..k]);
        unsafe { SDL_PutAudioStreamData(s, b.as_ptr().cast(), k as i32 * 4) };
        n -= k;
    }
}
impl Zvucnik {
    /// Izvor mora da zivi koliko i program, zato 'static.
    pub fn otvori<I: Izvor>(izvor: &'static I) -> Result<Zvucnik, String> {
        unsafe {
            if !SDL_Init(16) {
                return Err(greska());
            }
            let s = SDL_OpenAudioDeviceStream(u32::MAX, &Zvucni { format: 33056, kanala: 2, hz: 48000 }, trazi::<I>, izvor as *const I as P);
            if s.is_null() {
                return Err(greska());
            }
            SDL_ResumeAudioStreamDevice(s);
            Ok(Zvucnik { s })
        }
    }
    pub fn opis(&self) -> String {
        format!("zvuk={}", tekst(unsafe { SDL_GetCurrentAudioDriver() }))
    }
}
impl Drop for Zvucnik {
    fn drop(&mut self) {
        unsafe { SDL_DestroyAudioStream(self.s) }
    }
}
pub fn ugasi() {
    unsafe { SDL_Quit() }
}
