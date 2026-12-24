"""Ikonica i omoti: stakleni klikeri izracunati pracenjem zraka (sopstveni crtez, bez tudjih slika).
Upotreba: ikona.py POZADINA.png IZLAZ_DIR"""
import sys, os
import numpy as np
from PIL import Image, ImageFilter

def norm(v): return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-9)

def kliker(n, boje, uvrt=1.5, nagib=(0.5, -0.6), ss=2):
    """Kuglica od stakla precnika n; `boje` su tri obojene niti u njenoj sredini."""
    N = n * ss
    y, x = np.mgrid[0:N, 0:N]; x = (x + .5) / N * 2 - 1; y = (y + .5) / N * 2 - 1
    r2 = x * x + y * y; u = r2 < 1
    P = np.stack([x, y, np.sqrt(np.maximum(1 - r2, 0))], -1)[u]          # tacka na povrsini, z ka nama
    D = np.array([0, 0, -1.0]); Nn = P; eta = 1 / 1.45
    c = P[:, 2:3]; k = 1 - eta**2 * (1 - c**2); R = eta * D + (eta * c - np.sqrt(k)) * Nn   # prelamanje
    L = -2 * (P * R).sum(-1, keepdims=True)                               # duzina puta kroz staklo
    a, b = nagib; ca, sa, cb, sb = np.cos(a), np.sin(a), np.cos(b), np.sin(b)
    M = np.array([[1, 0, 0], [0, ca, -sa], [0, sa, ca]]) @ np.array([[cb, 0, sb], [0, 1, 0], [-sb, 0, cb]])
    boja = np.zeros_like(P); prol = np.ones((len(P), 1)); K = 80; sum_ = np.random.default_rng(1).random(len(P)); sv = norm(np.array([-.5, -.8, .7]))
    for i in range(K):
        q = (P + R * L * (i + sum_[:, None]) / K) @ M
        rho = np.hypot(q[:, 0], q[:, 1]); fi = np.arctan2(q[:, 1], q[:, 0]) + uvrt * q[:, 2]
        for j, bj in enumerate(boje):
            d = np.abs((fi - j * 2 * np.pi / len(boje) + np.pi) % (2 * np.pi) - np.pi)
            krak = rho * np.sin(np.minimum(d, np.pi / 2))                 # rastojanje od lista
            deb = .13 * np.maximum(0, 1 - (rho / .66)**2) * np.maximum(0, 1 - (np.abs(q[:, 2]) / .86)**3)
            g = (np.clip((deb - krak) / .025, 0, 1) * (d < np.pi / 2))[:, None]
            al = 1 - np.exp(-g * L / K * 34); sen = .62 + .38 * np.clip(.5 + (q @ (sv @ M))[:, None] * .9, 0, 1)
            boja += prol * al * np.array(bj) * sen; prol = prol * (1 - al)
    stak = np.array([.80, .93, .97]); dno = np.clip(.45 + .55 * (P @ norm(np.array([.45, .8, .25])))[:, None], 0, 1)
    boja += prol * stak * (.66 + .46 * dno**1.6)                          # svetlo se skuplja na suprotnoj strani
    F = .04 + .96 * (1 - c)**5; H = 2 * c * Nn + D                         # odsjaj okoline
    nebo = .62 - .33 * np.tanh(H[:, 1:2] * 2.2); boja = boja * (1 - F) + F * nebo * np.array([.9, .97, 1])
    pr = H[:, :2] / np.maximum(H[:, 2:3] + 1.0, .05)                       # prozor kao glavni odsjaj
    px, py = (pr[:, 0] + .40) / .17, (pr[:, 1] + .47) / .15; ok = np.clip((1 - np.maximum(np.abs(px), np.abs(py))) * 7, 0, 1) * np.clip(np.minimum(np.abs(px), np.abs(py)) * 22, .25, 1)
    boja += (ok * .92)[:, None] * (1 - boja)
    s2 = np.exp(-(((pr[:, 0] - .52) / .07)**2 + ((pr[:, 1] - .55) / .05)**2))[:, None]; boja += .55 * s2 * (1 - boja)
    boja *= .55 + .45 * np.clip(c * 3.2, 0, 1)                            # taman rub
    o = np.zeros((N, N, 4)); o[u, :3] = np.clip(boja, 0, 1); o[..., 3] = np.clip((1 - np.sqrt(r2)) * N / 2, 0, 1); o[..., :3][~u] = o[u, :3].mean(0) * .5
    return Image.fromarray((o * 255 + .5).astype(np.uint8), 'RGBA').resize((n, n), Image.LANCZOS)

CRV = [(.98, .20, .06), (1, .55, .05), (.85, .06, .10)]; PLA = [(.08, .28, .95), (.10, .72, .98), (.06, .12, .70)]
ZEL = [(.10, .75, .18), (.62, .92, .12), (.02, .50, .25)]; LJU = [(.80, .10, .85), (1, .42, .82), (.45, .06, .75)]; ZUT = [(1, .82, .05), (1, .60, .0), (1, .95, .45)]

def stavi(p, k, cx, cy, senka=.5):
    n = k.width; s = Image.new('RGBA', p.size); e = Image.new('RGBA', (n, max(1, n // 4)), (0, 0, 0, 0))
    y, x = np.mgrid[0:e.height, 0:n]; r = np.hypot((x / n - .5) * 2, (y / e.height - .5) * 2)
    e.putalpha(Image.fromarray((np.clip(1 - r, 0, 1)**.8 * 255 * senka).astype(np.uint8))); s.alpha_composite(e, (int(cx - n / 2 + n * .06), int(cy + n * .36)))
    p.alpha_composite(s); p.alpha_composite(k, (int(cx - n / 2), int(cy - n / 2)))

if __name__ == '__main__':
    poz, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True)
    i = Image.new('RGBA', (512, 512))
    stavi(i, kliker(350, CRV, 1.5), 196, 190, .45); stavi(i, kliker(170, ZEL, 1.7, (-.4, .9)), 122, 398, .5); stavi(i, kliker(246, PLA, 2.0, (.9, .5)), 362, 346, .55)
    i.save(out + '/ikona_512.png')
    for n in (256, 128, 64, 48, 32): i.resize((n, n), Image.LANCZOS).save(f'{out}/ikona_{n}.png')
    P = Image.open(poz).convert('RGBA'); svi = [CRV, PLA, ZEL, LJU, ZUT]; kl = [kliker(260, b, 1.3 + .2 * j, (.4 * j, .9 - .5 * j)) for j, b in enumerate(svi)]
    m = lambda j, n: kl[j].resize((n, n), Image.LANCZOS)
    # uspravni omot je deo ekrana igre u prirodnoj velicini, sa klikerima ispred
    a = P.crop((0, 0, 600, 900)); a.paste(P.crop((2, 725, 40, 900)).resize((600, 175), Image.LANCZOS).filter(ImageFilter.GaussianBlur(6)), (0, 725)); [stavi(a, m(j, n), x, y) for j, n, x, y in ((1, 150, 505, 95), (3, 128, 98, 800), (2, 150, 505, 812), (4, 118, 218, 838), (0, 176, 352, 798))]; a.convert('RGB').save(out + '/omot.png')
    h = P.crop((0, 0, 1300, 607)).resize((920, 430), Image.LANCZOS); [stavi(h, m(j, n), x, y) for j, n, x, y in ((1, 120, 470, 330), (2, 128, 720, 322), (3, 108, 840, 350), (0, 160, 595, 312))]; h.convert('RGB').save(out + '/zaglavlje.png')
    b = P.crop((0, 0, 2400, 775)).resize((1920, 620), Image.LANCZOS).filter(ImageFilter.GaussianBlur(22)); [stavi(b, kliker(n, svi[j], 1.6, (.5 * j, .4)), x, y) for j, n, x, y in ((1, 300, 760, 400), (2, 320, 1420, 390), (4, 250, 1700, 440), (3, 230, 520, 450), (0, 420, 1090, 340))]; b.convert('RGB').save(out + '/baner.png')
