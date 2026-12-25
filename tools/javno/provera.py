#!/usr/bin/env python3
"""Pre objave: da li je u data/nova zalutao isecak originala. Poredi blokove 8x8 (u meri 1x i 3x) sa slikama sa diska i trazi boje skrivene ispod providnih piksela.
Bez nalaza ispisuje samo prvi red.   provera.py   (iz korena projekta)"""
import glob,os,multiprocessing as mp,numpy as np
from PIL import Image
B=8; r=np.random.default_rng(1); TB=r.integers(1,2**63,32768,dtype=np.uint64); A=r.integers(1,2**63,B,dtype=np.uint64)|1; C=r.integers(1,2**63,B,dtype=np.uint64)|1
def hes(a):
    q=(a>>3).astype(np.int32); t=TB[q[...,0]<<10|q[...,1]<<5|q[...,2]]; h=sum(t[:,i:t.shape[1]-B+1+i]*A[i] for i in range(B)); return sum(h[i:h.shape[0]-B+1+i]*C[i] for i in range(B))
def boja(a,y,x):
    q=(a[y:y+B,x:x+B]>>3).astype(int); return len(np.unique(q[...,0]<<10|q[...,1]<<5|q[...,2]))
def org(p):
    try:a=np.asarray(Image.open(p).convert('RGB'))
    except Exception:return []
    if min(a.shape[:2])<B:return []
    h=hes(a)[::B,::B]; return [int(h[i,j]) for i in range(h.shape[0]) for j in range(h.shape[1]) if boja(a,i*B,j*B)>=14]
def nov(p):
    im=Image.open(p).convert('RGBA'); o=[]
    for k in(1,3):
        a=np.asarray(im if k==1 else im.resize((max(1,im.width//3),max(1,im.height//3)),Image.NEAREST))
        if min(a.shape[:2])<B: o+=[0,0]; continue
        h=hes(a[...,:3]); i=np.minimum(np.searchsorted(O,h),len(O)-1); ys,xs=np.where(O[i]==h); v=[bool(a[y:y+B,x:x+B,3].max()) for y,x in zip(ys,xs)]; o+=[sum(v),len(v)-sum(v)]
    z=np.asarray(im); skr=0
    if (z[...,3]==0).any(): u=z[z[...,3]==0][:,:3]; skr=len(np.unique((u>>3).astype(int)@[1024,32,1]))
    return p,o,skr
if __name__=='__main__':
    mp.set_start_method('fork'); d=[p for p in glob.glob('data/disk/SLIKE/**/*',recursive=True) if os.path.isfile(p)]; n=sorted(glob.glob('data/nova/**/*.png',recursive=True))
    with mp.Pool(6) as P: O=np.unique(np.array([x for l in P.map(org,d) for x in l],dtype=np.uint64))
    print(len(d),'slika',len(O),'blokova;',len(n),'novih')
    with mp.Pool(4) as P:
        for p,o,s in P.imap(nov,n):
            if sum(o) or s>40: print(os.path.basename(p),'vid1 prov1 vid3 prov3',o,'boja ispod providnog',s)
