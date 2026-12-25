#!/usr/bin/env python3
"""Dorada pozadina za igru u drustvu: bez polja za unos ljubicasta mrlja dobija svoj talasasti rub, a zuti okvir ispod obojenog nestaje.
dorada_mp.py DISK_SLIKE_1X RECEPTI.txt IMG   (menja IMG/MP_{SIROKO,DUGO,POZADINA}.png)"""
import sys
import numpy as np
from PIL import Image
from scipy.interpolate import splprep, splev
from scipy.ndimage import gaussian_filter, binary_dilation, label
from PIL import ImageDraw
sys.path.insert(0, __file__.rsplit("/", 1)[0]); import importlib
_a = sys.argv; sys.argv = [_a[0], _a[1], "", "", ""]; R = importlib.import_module("recepti"); sys.argv = _a
ORG, REC, O = sys.argv[1:4]; R.ORG = ORG
def delovi(ime):
    r, u = [], False
    for l in open(REC):
        if l[0] != ' ': u = l.split()[0] == ime; continue
        if u: p = l.split(); r.append((p[0], *map(int, p[1:5]), *map(float, p[5:])))
    return r
for ime in ('MP_SIROKO', 'MP_DUGO', 'MP_POZADINA'):
    S = np.asarray(Image.open(f'{O}/{ime}.png').convert('RGBA')).astype(np.float32); h, w = S.shape[:2]; a = S[..., 3:] / 255
    C = R.slozi(w, h, delovi(ime)); K = C * (1 - a) + S[..., :3] * a; N = K.copy()
    sir = ime != 'MP_POZADINA'; dx = {'MP_SIROKO': 0, 'MP_DUGO': 650, 'MP_POZADINA': 0}[ime]
    def t(x, y):   # tacke su merene na sirokom ekranu; stari raspored je isti crtez u drugoj meri
        return (x + dx, y) if sir else (((x / 3 - (1066.667 - 880)) / 1.1) * 3, ((y / 3 + 60) / 1.1) * 3)
    k = 1 if sir else 1 / 1.1
    lj = np.median(C[(C[..., 2] - C[..., 1] > 120) & (C[..., 0] - C[..., 1] > 55)], 0); lav = np.array([180, 182, 255], np.float32)
    # 1. donja ivica zutog okvira viri ispod obojenog: u svakom stupcu dobija boju povrsine odmah ispod nje
    zut = (K[..., 0] > 105) & (K[..., 1] > 105) & (K[..., 2] < 95) & (np.abs(K[..., 0] - K[..., 1]) < 40)
    yy, xx = np.mgrid[0:h, 0:w]; x0, y0 = map(int, t(1312, 1500)); x1, y1 = map(int, t(2850, 1600)); pun = np.zeros((h, w), bool)
    kr = np.array([y0 + np.max(np.where(zut[y0:y1, x])[0], initial=0) for x in range(x0, x1)]); dobro = kr > y0; i = np.arange(x1 - x0); kr = gaussian_filter(np.interp(i, i[dobro], kr[dobro]), 2)
    granica = t(1200 + 435, 0)[0]; raz = int(14 * k); vis = int(44 * k)
    for x, e in zip(range(x0, x1), kr.astype(int)): N[e - vis:e + raz, x] = lj if x < granica else lav; pun[e - vis:e + raz, x] = True
    # 2. talasasti rub ljubicaste mrlje preko lavande
    P = np.array([t(1200 + x, 1400 + y) for x, y in [(433, 150), (437, 192), (452, 222), (438, 254), (402, 264), (392, 290), (366, 304), (340, 322), (338, 360)]]).T
    s, _ = splprep(P, s=0); X, Y = splev(np.linspace(0, 1, 200), s)
    L, G = t(1200 + 150, 1400 + 150); y_d = t(1200, 1400 + 360)[1]
    m = Image.new('L', (w, h)); ImageDraw.Draw(m).polygon([(L, G)] + list(zip(X, Y)) + [(L, y_d)], fill=255); m = np.asarray(m) > 0
    bx0, by0 = t(1200 + 300, 1400 + 150); bx1, by1 = t(1200 + 520, 1400 + 326); kut = (xx > bx0) & (xx < bx1) & (yy > by0) & (yy < by1)
    des = kut & ~m; meko = gaussian_filter(m.astype(np.float32), 1.1)[..., None]
    sen = np.clip(gaussian_filter(np.roll(np.roll(m, int(5 * k), 0), int(5 * k), 1).astype(np.float32), 5 * k), 0, 1)[..., None] * .33
    lin = np.clip(gaussian_filter(binary_dilation(m, iterations=max(2, int(4 * k))).astype(np.float32), 1.0), 0, 1)[..., None]
    pov = lav * (1 - sen); pov = pov * (1 - lin) + np.array([30, 12, 60], np.float32) * lin; pov = pov * (1 - meko) + lj * meko
    N[kut] = pov[kut]
    # mrvice lavande usred ljubicaste
    l, n = label((np.abs(N - lav).max(2) < 40) & (yy > t(0, 1500)[1])); v = np.bincount(l.ravel()); v[0] = 0; mrv = binary_dilation((v[l] > 0) & (v[l] < 900), iterations=2); okolo = gaussian_filter((np.abs(N - lj).max(2) < 30).astype(np.float32), 14 * k); N[mrv & (okolo > .55)] = lj
    # donji svetli rub lavande (original) ostaje: ispod kutije se nista ne dira
    z = (np.abs(N - K).max(2) > 1.5) | pun; z = binary_dilation(z, iterations=1); m2 = gaussian_filter(z.astype(np.float32), .7)[..., None]; m2 = np.where(z[..., None], 1, m2)
    A = m2 + a * (1 - m2); B = np.where(A > .004, (N * m2 + S[..., :3] * a * (1 - m2)) / np.maximum(A, 1e-6), 0)
    Image.fromarray(np.dstack([B, A * 255]).clip(0, 255).round().astype(np.uint8)).save(f'{O}/{ime}.png', optimize=True)
