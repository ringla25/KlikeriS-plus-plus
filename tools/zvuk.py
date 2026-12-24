#!/usr/bin/env python3
"""Remaster zvuka: 48 kHz, ciscenje suma, blagi 'vazduh', ujednacena jacina, limiter -> KLA (bez gubitaka).
upotreba: zvuk.py IGRA_DIR IZLAZ_DIR [regex]"""
import sys,os,glob,re,subprocess as sp
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from scipy.ndimage import minimum_filter1d,uniform_filter1d,gaussian_filter
from scipy.signal import butter,sosfiltfilt
ALAT=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../target/release/kltool')
SR=48000
def ucitaj(p,af=''):
    r=sp.run(['ffmpeg','-v','error','-i',p,'-vn','-af',af+'aresample=48000:resampler=soxr:precision=28','-ac','1','-f','f32le','-'],stdout=sp.PIPE,check=True)
    return np.frombuffer(r.stdout,np.float32).astype(np.float64)
def ocisti(x,maks_db=16):
    """spektralni Wiener filter; sum = tihi delovi istog snimka, po frekvenciji"""
    N,H=2048,512; w=np.sqrt(np.hanning(N+1)[:N]); n=len(x)
    y=np.pad(x,(N,2*N)); I=np.arange(0,len(y)-N,H); F=np.fft.rfft(y[I[:,None]+np.arange(N)]*w,axis=1)
    P=np.abs(F)**2; e=10*np.log10(P[:,8:400].mean(1)+1e-12); zive=e>-85
    if zive.sum()<12: return x
    prag=np.percentile(e[zive],12); glas=np.percentile(e[zive],85)
    if glas-prag<12: return x                       # nema tihih delova (muzika): ne diraj
    S=np.median(P[zive&(e<=prag+2)],0)*1.45; S=np.maximum(S,uniform_filter1d(S,9)*.7)
    G=np.ones_like(P); pre=np.ones(P.shape[1]); gmin=10**(-maks_db/20)
    for t in range(len(P)):                         # decision-directed: bez "muzickog" suma
        g=P[t]/(S+1e-15); xi=.96*pre+.04*np.maximum(g-1,0); G[t]=xi/(1+xi); pre=G[t]**2*g
    G=np.maximum(gaussian_filter(G,(.8,1.2)),gmin)
    o=np.zeros(len(y)); np.add.at(o,I[:,None]+np.arange(N),np.fft.irfft(F*G,axis=1)*w)
    return (o/(N/H/2))[N:N+n]
def vazduh(x,k):
    s=butter(4,[4500,10500],'band',fs=SR,output='sos'); v=butter(4,[9800,17000],'band',fs=SR,output='sos')
    b=sosfiltfilt(s,x); return x+k*sosfiltfilt(v,np.abs(b)*3)
def jacina(x):
    b=x[:len(x)//2400*2400].reshape(-1,2400); r=(b**2).mean(1) if len(b) else np.array([(x**2).mean()])
    r=r[r>1e-5]; r=r[r>r.mean()*.1] if len(r) else r
    return 10*np.log10(r.mean()) if len(r) else -99
def limiter(x,vrh=.89):
    g=np.minimum(1,vrh/np.maximum(np.abs(x),1e-9)); g=minimum_filter1d(g,481); return x*uniform_filter1d(g,481)
def obradi(a):
    p,izl,vrsta=a
    x=ucitaj(p,'adeclip,' if vrsta in('anim','intro') else '')
    if len(x)==0: return os.path.basename(p)+' PRAZAN'
    n=len(x)
    if vrsta=='sfx':
        x=x-x.mean(); f=min(96,n//4); x[-f:]*=np.linspace(1,0,f); x=limiter(x*.8)
    else:
        x=sosfiltfilt(butter(2,70 if vrsta!='intro' else 30,'high',fs=SR,output='sos'),x) if n>200 else x
        if vrsta!='intro': x=ocisti(x)
        x=vazduh(x,.35)
        x*=10**(np.clip((-17 if vrsta!='intro' else -19)-jacina(x),-12,12)/20); x=limiter(x)
    assert len(x)==n and np.isfinite(x).all()
    rng=np.random.default_rng(1); d=(rng.random(n)-rng.random(n))                    # TPDF dither
    s=np.clip(np.round(x*32767+(d if vrsta!='sfx' else 0)),-32768,32767).astype('<i2')
    sp.run([ALAT,'zvuk',str(SR),izl],input=s.tobytes(),check=True)
if __name__=='__main__':
    igra,out=sys.argv[1:3]; rx=re.compile(sys.argv[3] if len(sys.argv)>3 else '.'); os.makedirs(out,exist_ok=True); J=[]
    for p in glob.glob(igra+'/Zvuk/**/*.[wW][aA][vV]',recursive=True):
        d=os.path.basename(os.path.dirname(p)).upper(); f=os.path.basename(p)[:-4].upper()
        if d=='N3' and f=='06_04': f='A06_04'                                         # pogresno ime u originalu
        J.append((p,f'{out}/'+(f if d=='OKRUZ' else f'{d}_{f}')+'.kla','sfx' if d=='OKRUZ' else 'govor'))
    for p in glob.glob(igra+'/Anima/*.avi'):
        f=os.path.basename(p)[:-4].upper(); J.append((p,f'{out}/{f}.kla','intro' if 'INTRO' in f else 'anim'))
    J=[j for j in J if rx.search(os.path.basename(j[1]))]
    with ProcessPoolExecutor(6) as ex: G=[g for g in ex.map(obradi,J,chunksize=4) if g]
    print(len(J),'zvukova',G)
