#!/usr/bin/env python3
"""Slaze zadatke petog nivoa: originalna podloga, originalna slova i ociscen crtez. peti_crtaj.py SLOVA.pkl Q_DIR IZLAZ"""
import sys,os,pickle,glob
import numpy as np
from PIL import Image
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import slova as s
from scipy.ndimage import gaussian_filter
from peti import ZADACI,BRISI,POPUNI,MEKO,IZVOR,FOTO
F=pickle.load(open(sys.argv[1],'rb')); Q,OUT=sys.argv[2:4]; f=dict(F['R'],S=dict(F['P']['S'],**F['R']['S']))
k=F['R']['mala']/F['P']['mala']
for c in ',?"–:+=%':                                                  # znaci kojih nema u rukopisnom pismu
    if c in F['P']['S'] and c not in F['R']['S']:
        z=F['P']['S'][c]; m=np.asarray(Image.fromarray(z['m'].astype(np.float32)).resize((max(1,round(z['m'].shape[1]*k)),max(1,round(z['m'].shape[0]*k))),Image.LANCZOS)).clip(0,1); f['S'][c]=dict(z,m=m,**{q:z[q]*k for q in('y','w','h','d','l','dx')})
I=lambda p:np.asarray(Image.open(p).convert('RGB')).astype(np.float32)
z=f['S']['.']; h=int(F['R']['mala']*.62); m=np.zeros((z['m'].shape[0]+h,z['m'].shape[1]),np.float32); m[:z['m'].shape[0]]=z['m']; m[h:]=np.maximum(m[h:],z['m']); f['S'][':']=dict(z,m=m,y=z['y']-h)
O={i:I(f'{s.IMG}N5_P{i:02d}.png') for i in range(1,7)}; PRAZNO=np.max(np.stack(list(O.values())),0)
from scipy.ndimage import label
_b=PRAZNO.min(2)<246; _l,_n=label(_b); _k=np.bincount(_l.ravel()); _k[0]=10**9; PRAZNO[gaussian_filter((_k[_l]<2500).astype(np.float32),1.5)>.02]=255   # trunke od slova
ZN={5:1,8:2,6:3,2:4}; ZB=(slice(560,745),slice(20,432))
yy,xx=np.mgrid[0:807,0:1374]; EL=((xx-222)/218)**2+((yy-655)/88)**2<1
P0=gaussian_filter(np.percentile(np.stack([np.asarray(Image.open(p).convert('RGB')) for p in sorted(glob.glob(Q+'/Q*.png'))[::2]]),78,axis=0).astype(np.float32),(3,3,0))
def crtez(o,r):
    q=IZVOR.get(o,o); a=I(f'{Q}/Q{q}.png')
    for z in POPUNI.get(q,[]):
        x0,y0,x1,y1=[v*3 for v in z]; m=np.ones(a.shape[:2],np.float32); v_=a[y0:y1,x0:x1]; m[y0:y1,x0:x1]=0 if q!='A09_1_02' else 1-(gaussian_filter(((v_[...,0]-v_[...,1]>18)&(v_[...,2]-v_[...,1]>8)).astype(np.float32),2)>.05); b=a.copy(); fali=m==0; r0=np.random.default_rng(1)
        for s_ in(4,12,40,80):                                            # od blizih ka daljim susedima
            d=gaussian_filter(m,s_); f_=np.stack([gaussian_filter(a[...,c]*m,s_) for c in range(3)],-1)/np.maximum(d,1e-6)[...,None]; u=fali&(d>.02); b[u]=f_[u]; fali&=~u
        g=gaussian_filter(r0.normal(0,1,m.shape),1.2)*9; a=np.where(m[...,None]>0,a,b+g[...,None])
    if o not in FOTO: a=np.clip(a/np.maximum(P0,1)*255,0,255)
    d=a.min(2); w=np.clip((250-d)/10,0,1)[...,None]; a=255-(255-a)*w
    for z in BRISI.get(o,[]): x0,y0,x1,y1=[v*3 for v in z]; a[y0:y1,x0:x1]=255
    x0,y0,x1,y1=[v*3 for v in r]; a=a[y0:y1,x0:x1]
    if o in MEKO:
        h,w=a.shape[:2]; e=lambda n:np.clip(np.minimum(np.arange(n),np.arange(n)[::-1])/36,0,1); m=e(h)[:,None]*e(w)[None]; m=(m*m*(3-2*m))[...,None]; a=255-(255-a)*m
    m=gaussian_filter((a.min(2)<232).astype(np.float32),2)>.5; ys=np.where(m.any(1))[0]; xs=np.where(m.any(0))[0]
    return a[max(ys[0]-6,0):ys[-1]+7,max(xs[0]-6,0):xs[-1]+7]
SIR={}
def sirina(t):
    if t not in SIR: SIR[t]=s.napisi(f,t)[0].shape[1]
    return SIR[t]
def prelomi(t,w,k):
    L=[];r=''
    for q in t.split(' '):
        if r and (sirina(r+' '+q))*k>w: L.append(r); r=q
        else: r=(r+' '+q).strip()
    return L+[r]
def pisi(a,t,x0,y0,x1,y1,boja,maks=1.0,sred=True):
    k=maks
    while 1:
        L=prelomi(t,x1-x0,k); v=88*k
        if len(L)*v<=y1-y0 and max(map(sirina,L))*k<=x1-x0: break
        k*=.97
    y=y0+((y1-y0)-len(L)*v)/2*.6+62*k
    for r in L:
        M,g=s.napisi(f,r,k); X=int((x0+x1-M.shape[1])/2 if sred else x0); Y=int(y-g); m=M[...,None]; h,w=M.shape
        b=a[Y:Y+h,X:X+w]; b[:]=b*(1-m[:b.shape[0],:b.shape[1]])+np.array(boja)*m[:b.shape[0],:b.shape[1]]; y+=v
    return k
def stavi(a,c,x0,y0,x1,y1,maks=1.25):
    q=min((x1-x0)/c.shape[1],(y1-y0)/c.shape[0],maks); w,h=int(c.shape[1]*q),int(c.shape[0]*q); c=np.asarray(Image.fromarray(c.astype(np.uint8)).resize((w,h),Image.LANCZOS)).astype(np.float32)
    X,Y=int((x0+x1-w)/2),int((y0+y1-h)/2); a[Y:Y+h,X:X+w]*=c/255
MIN={2:2,3:2,4:5,5:5,6:6,8:8}
def jedan(z):
    i,(o,mi,odg,t,r,v)=z
    a=PRAZNO.copy(); mi=MIN[mi]; a[EL]=O[ZN[mi]][EL]; boja=[(214,20,62),(92,22,146),(150,0,120)][i%3]
    c=crtez(o,r) if r else None
    if v=='t': k=pisi(a,t,190,90,1250,600,boja)
    elif v=='putokaz': stavi(a,c,640,70,1290,745); k=pisi(a,t,130,90,640,520,boja,1.25)
    elif v in 'd': stavi(a,c,800,75,1270,740); k=pisi(a,t,135,75,790,565,boja,.95)
    elif v=='f': stavi(a,c,640,75,1290,740); k=pisi(a,t,135,75,640,565,boja,.95)
    elif v=='g': k=pisi(a,t,150,62,1240,345,boja,.85); stavi(a,c,450,350,1270,750)
    elif v=='v': k=pisi(a,t,150,60,1240,170,boja,1); stavi(a,c,450,180,1270,750)
    Image.fromarray(a.clip(0,255).astype(np.uint8)).save(f'{OUT}/N5_P{i:02d}.png',optimize=True); return f'5|{i}|{mi}|0|0|{odg}|',(i,o,round(k,2))
if __name__=='__main__':
    os.makedirs(OUT,exist_ok=True)
    from multiprocessing import get_context
    with get_context('fork').Pool(5) as P: R=P.map(jedan,list(enumerate(ZADACI,7)),2)
    red=[r[0] for r in R]; print(*[r[1] for r in R])
    open(OUT+'/peti.txt','w').write('\n'.join(red)+'\n')
