#!/usr/bin/env python3
"""Bira najbolji od snimljenih pokusaja, obradjuje ga kao originalne snimke i upisuje u data/zvuk.
upotreba: ubaci_zvuk.py ZADACI.json[,..] PREPIS.json[,..] OCENA.txt[,..] KEFALO_WAV_DIR SNIMCI_DIR...   (bez --upisi samo izvestaj)
Ocena pokusaja: koliko se prepis slaze sa zadatim tekstom, pa slicnost glasa sa originalom."""
import sys,os,re,json,difflib,unicodedata,shutil,subprocess as sp
from concurrent.futures import ProcessPoolExecutor
import numpy as np
T=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[T,T+'/..']
import zvuk,pitanja,govor,najave
from scipy.signal import butter,sosfiltfilt
Z=os.path.join(T,'../../data/zvuk')
CIR=dict(zip('абвгдђежзијклљмнњопрстћуфхцчџш',['a','b','v','g','d','dj','e','z','z','i','j','k','l','lj','m','n','nj','o','p','r','s','t','c','u','f','h','c','c','dz','s']))
def norm(s):
    s=''.join(CIR.get(c,c) for c in s.lower()).replace('đ','dj'); s=''.join(c for c in unicodedata.normalize('NFD',s) if not unicodedata.combining(c))
    return re.sub(r'[^a-z0-9]','',s)
def slaganje(a,b): return difflib.SequenceMatcher(None,norm(a),norm(b),autojunk=False).ratio()
def upisi(a):
    ime,f,kefalo=a; x=zvuk.ucitaj(f)
    x=sosfiltfilt(butter(2,70,'high',fs=48000,output='sos'),x)
    if kefalo: x=zvuk.vazduh(zvuk.ocisti(x),.35)
    g=np.flatnonzero(np.abs(x)>.012*max(1,np.abs(x).max()/.7)); x=x[max(0,g[0]-2400):g[-1]+4800]; k=480; x[:k]*=np.linspace(0,1,k); x[-k:]*=np.linspace(1,0,k)
    x=np.concatenate([np.zeros(4800),x,np.zeros(7200)]); x*=10**((-17-zvuk.jacina(x))/20); x=zvuk.limiter(x)
    d=np.random.default_rng(1); s=np.clip(np.round(x*32767+d.random(len(x))-d.random(len(x))),-32768,32767).astype('<i2')
    sp.run([zvuk.ALAT,'zvuk','48000',f'{Z}/{ime}.kla'],input=s.tobytes(),check=True); return ime,len(x)/48000
if __name__=='__main__':
    A=[a for a in sys.argv[1:] if a!='--upisi']; J={}; P={}; O={}
    for f in A[0].split(','): J.update({x[0]:x[1] for x in json.load(open(f))})
    for f in A[1].split(','): P.update(json.load(open(f)))
    for f in A[2].split(','): O.update({l.split()[0]:float(l.split()[1]) for l in open(f) if re.match(r'\w+[~\d]* [\d.]+$',l)})
    zeli={f'N{z[0]}_P{z[1]:02d}_{b:02d}':g for (b,z),g in zip(pitanja.sa_brojem(),govor.GOVOR)}
    zeli.update({f'N3_A{k:02d}_{b:02d}':govor.bgovor(t) for k,b,t,d in pitanja.bumbam()}); zeli.update(najave.NAJAVE); R=[]; lose=[]
    for ime,t in zeli.items():
        if t.startswith('='):
            if '--upisi' in sys.argv: shutil.copy(f'{Z}/{t[1:]}.kla',f'{Z}/{ime}.kla')
            continue
        K=[]
        for d in A[4:]:
            for f in os.listdir(d):
                n=f[:-4]
                if n.split('~')[0]==ime and n in P and norm(J.get(n,''))==norm(zeli[ime].replace('/',' ')): K.append((round(slaganje(t,P[n]),3),O.get(n,0),n,f'{d}/{f}'))
        if not K: lose.append((0,0,ime,'NEMA')); continue
        b=max(K,key=lambda k:min(k[0],.97)*1.5+k[1]); R.append((ime,b[3],False))
        if b[0]<.93 or b[1]<.84: lose.append((b[0],b[1],b[2],P[b[2]]))
    print(len(R),'izabrano; za proveru:'); [print(*l) for l in sorted(lose)]
    if '--upisi' in sys.argv:
        with ProcessPoolExecutor(4) as e: L=list(e.map(upisi,R+[(k,f'{A[3]}/{v}.wav',True) for k,v in najave.KEFALO.items()]))
        print(len(L),'snimaka upisano, najduzi %.1f s'%max(x[1] for x in L))
