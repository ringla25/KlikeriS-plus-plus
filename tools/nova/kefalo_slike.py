#!/usr/bin/env python3
"""Uvecava slike mini igara iz "Imas li kefalo" istim modelom kao i ostatak igre, pa ih svodi na 3x uz vracanje originalnih boja.
upotreba: kefalo_slike.py pripremi|zavrsi KEFALO_DIR RADNI_DIR [IZLAZ_DIR]"""
import sys,os,glob,re
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
k,K,R=sys.argv[1:4]; IGRE=(1,2,3,5,6,7,11,12,13,14,15,20); P=8
def lista():
    for i in IGRE:
        for f in sorted(glob.glob(f'{K}/Igre/I{i:02d}/*.bmp')):
            n=os.path.basename(f)[:-4].upper()
            if n not in('ZADATAK','PRAVILA'): yield f'MI{i:02d}_{n}',f
        yield f'MI{i:02d}_IKONA',f'{K}/Igre/Ikone/IkoIgra{i:02d}L.bmp'
    for f in sorted(glob.glob(f'{K}/Kefalo[ABC]/Pitanja/[Pp]*.bmp')):
        g=f.split('/Kefalo')[-1][0]; n=os.path.basename(f)[1:-4]
        if (g+n) in BIRANE: yield f'Q{g}{n}',f
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from peti import BIRANE
if k=='pripremi':
    os.makedirs(R+'/in',exist_ok=True); n=0
    for ime,f in lista():
        a=np.asarray(Image.open(f).convert('RGB')); Image.fromarray(np.pad(a,((P,P),(P,P),(0,0)),'edge')).save(f'{R}/in/{ime}.png'); n+=1
    print(n)
else:
    O=sys.argv[4]; os.makedirs(O,exist_ok=True); n=0
    for ime,f in lista():
        o=np.asarray(Image.open(f).convert('RGB')).astype(np.float32); h,w,_=o.shape
        B=np.asarray(Image.open(f'{R}/x4/{ime}.png').convert('RGB')).astype(np.float32)[P*4:(P+h)*4,P*4:(P+w)*4]
        for _ in range(2):
            d=gaussian_filter(o-B.reshape(h,4,w,4,3).mean((1,3)),(1.2,1.2,0),mode='nearest')
            B=np.clip(B+np.stack([np.asarray(Image.fromarray(d[...,c]).resize((w*4,h*4),Image.BICUBIC)) for c in range(3)],-1),0,255)
        Image.fromarray((B+.5).astype(np.uint8)).resize((w*3,h*3),Image.LANCZOS).save(f'{O}/{ime}.png',optimize=ime[0]=='M'); n+=1
    print(n)
