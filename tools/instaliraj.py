"""Postavlja igru u ~/Games i dodaje je u meni, na desktop, u Lutris i u Steam.
Upotreba: instaliraj.py IZVOR ODREDISTE
Pokretanje vise puta samo osvezava postojece stavke. Pre izmene Lutris i Steam baze pravi se kopija."""
import os, shutil, sqlite3, struct, subprocess, sys, time, zlib
IME, ID = 'Upotrebi klikere', 'klikeri-linux'
H = os.path.expanduser('~'); LUT = H + '/.local/share/lutris'; STEAM = H + '/.local/share/Steam/userdata'
MENI = f'{H}/.local/share/applications/{ID}.desktop'
def radi(ime): return subprocess.run(['pgrep', '-x', ime], stdout=subprocess.DEVNULL).returncode == 0
def sacuvaj(f):   # kopija od pre prve instalacije se nikad ne prepisuje
    if not os.path.exists(f + '.pre-klikeri'): shutil.copy2(f, f + '.pre-klikeri')
def desktop_dir():
    r = subprocess.run(['xdg-user-dir', 'DESKTOP'], capture_output=True, text=True).stdout.strip(); return r if os.path.isdir(r) else H + '/Desktop'

def kopiraj(iz, u):
    from PIL import Image
    os.makedirs(u, exist_ok=True)
    shutil.copy2(iz + '/target/release/klikeri', u + '/klikeri.novo'); os.replace(u + '/klikeri.novo', u + '/klikeri'); os.chmod(u + '/klikeri', 0o755)
    subprocess.run(['rsync', '-a', '--delete', iz + '/data/', u + '/data/'], check=True)
    subprocess.run(['rsync', '-a', '--delete', '--exclude=/target', '--exclude=__pycache__', '--exclude=/data', iz + '/', u + '/izvorni-kod/'], check=True)
    if not os.path.lexists(u + '/izvorni-kod/data'): os.symlink('../data', u + '/izvorni-kod/data')   # testovi traze podatke
    shutil.copy2(iz + '/CITAJ-ME.txt', u + '/CITAJ-ME.txt')

def ikonice(u):
    for n in (32, 48, 64, 128, 256, 512):
        d = f'{H}/.local/share/icons/hicolor/{n}x{n}/apps'; os.makedirs(d, exist_ok=True)
        shutil.copy2(f'{u}/data/omoti/ikona_{n}.png', f'{d}/{ID}.png')

def meni(u):
    t = f'''[Desktop Entry]
Type=Application
Version=1.0
Name={IME}
GenericName=Kviz
Comment=Kviz znanja: pitanja, klikeri, slagalica i BumBam
Exec="{u}/klikeri"
Path={u}
Icon={ID}
Terminal=false
Categories=Game;KidsGame;LogicGame;
Keywords=klikeri;kviz;kvark;slagalica;
StartupWMClass=klikeri
Actions=Prozor;

[Desktop Action Prozor]
Name=Pokreni u prozoru
Exec="{u}/klikeri" --prozor
'''
    for p in (MENI, f'{desktop_dir()}/{ID}.desktop'):
        open(p, 'w').write(t); os.chmod(p, 0o755)
    subprocess.run(['update-desktop-database', os.path.dirname(MENI)], stderr=subprocess.DEVNULL)
    subprocess.run(['kbuildsycoca6'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

def lutris(u):
    from PIL import Image
    if radi('lutris'): return 'Lutris je otvoren; zatvori ga i pokreni ovo ponovo'
    baza = LUT + '/pga.db'; sacuvaj(baza)
    cfg = ID + '-1'
    open(f'{LUT}/games/{cfg}.yml', 'w').write(f'game:\n  exe: {u}/klikeri\n  working_dir: {u}\ngame_slug: {ID}\nname: {IME}\nslug: {ID}\nversion: Native\n')
    for v, d in (('zaglavlje', 'banners'), ('omot', 'coverart')): Image.open(f'{u}/data/omoti/{v}.png').convert('RGB').save(f'{LUT}/{d}/{ID}.jpg', quality=93)
    shutil.copy2(f'{u}/data/omoti/ikona_128.png', f'{H}/.local/share/icons/hicolor/128x128/apps/lutris_{ID}.png')
    c = sqlite3.connect(baza)
    v = dict(name=IME, slug=ID, runner='linux', platform='Linux', executable=u + '/klikeri', directory=u, installed=1, installed_at=int(time.time()), updated=time.strftime('%Y-%m-%d %H:%M:%S'), year=2002, configpath=cfg, has_custom_banner=1, has_custom_icon=1, has_custom_coverart_big=1)
    ima = c.execute('select id from games where slug=?', (ID,)).fetchone()
    if ima: c.execute('update games set ' + ','.join(f'{k}=?' for k in v) + ' where id=?', (*v.values(), ima[0]))
    else: c.execute(f"insert into games ({','.join(v)}) values ({','.join('?' * len(v))})", tuple(v.values()))
    c.commit(); n = c.execute('select id from games where slug=?', (ID,)).fetchone()[0]; c.close(); return f'Lutris stavka broj {n}'

# --- binarni format Steam precica
def citaj(d, i=0):
    o = []
    while d[i] != 8:
        t = d[i]; e = d.index(b'\0', i + 1); k = d[i + 1:e]; i = e + 1
        if t == 0: v, i = citaj(d, i)
        elif t == 1: e = d.index(b'\0', i); v = d[i:e]; i = e + 1
        elif t == 2: v = d[i:i + 4]; i += 4
        else: raise ValueError(f'nepoznat tip {t}')
        o.append((t, k, v))
    return o, i + 1
def pisi(o): return b''.join(bytes([t]) + k + b'\0' + (pisi(v) if t == 0 else v + b'\0' if t == 1 else v) for t, k, v in o) + b'\x08'

def steam(u):
    if radi('steam'): return 'Steam je otvoren; zatvori ga i pokreni ovo ponovo'
    from PIL import Image
    r = []
    for kor in os.listdir(STEAM):
        f = f'{STEAM}/{kor}/config/shortcuts.vdf'
        if kor == '0' or not os.path.exists(f): continue
        d = open(f, 'rb').read(); x, kraj = citaj(d)
        assert pisi(x) == d[:kraj], 'fajl se ne moze verno procitati; nista nije menjano'
        sacuvaj(f)
        exe = f'"{u}/klikeri"'; aid = zlib.crc32((exe + IME).encode()) | 0x80000000
        l = x[0][2]; l = [z for z in l if not any(k == b'appid' and v == struct.pack('<I', aid) for _, k, v in z[2])]
        S = lambda k, v: (1, k.encode(), v.encode()); I = lambda k, v: (2, k.encode(), struct.pack('<I', v))
        nov = [I('appid', aid), S('AppName', IME), S('Exe', exe), S('StartDir', f'"{u}"'), S('icon', f'{u}/data/omoti/ikona_256.png'), S('ShortcutPath', MENI), S('LaunchOptions', ''), I('IsHidden', 0), I('AllowDesktopConfig', 1), I('AllowOverlay', 1), I('OpenVR', 0), I('Devkit', 0), S('DevkitGameID', ''), I('DevkitOverrideAppID', 0), I('LastPlayTime', 0), S('FlatpakAppID', ''), (0, b'tags', [])]
        l.append((0, b'', nov)); l = [(t, str(i).encode(), v) for i, (t, _, v) in enumerate(l)]; x[0] = (0, x[0][1], l)
        n = pisi(x); assert citaj(n)[0] == x
        open(f + '.novo', 'wb').write(n + d[kraj:]); os.replace(f + '.novo', f)
        g = f'{STEAM}/{kor}/config/grid'; os.makedirs(g, exist_ok=True)
        for v, s in (('omot', 'p'), ('zaglavlje', ''), ('baner', '_hero')): Image.open(f'{u}/data/omoti/{v}.png').save(f'{g}/{aid}{s}.png')
        shutil.copy2(f'{u}/data/omoti/ikona_256.png', f'{g}/{aid}_icon.png'); r.append(f'Steam nalog {kor}: stavka {aid}, ukupno {len(l)} precica')
    return '; '.join(r)

if __name__ == '__main__':
    iz, u = map(os.path.abspath, sys.argv[1:3])
    kopiraj(iz, u); print('igra je u', u); ikonice(u); meni(u); print('meni i desktop:', MENI); print(lutris(u)); print(steam(u))
