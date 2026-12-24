#!/usr/bin/env python3
"""Crta sve natpise i table za nova pitanja, istim slovima i na istim podlogama kao u originalu.
upotreba: crtaj.py SLOVA.pkl IZLAZ_DIR"""
import sys,os,pickle,glob,re
import numpy as np
from PIL import Image
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import slova as s, pitanja as p
F=pickle.load(open(sys.argv[1],'rb')); OUT=sys.argv[2]; os.makedirs(OUT,exist_ok=True)
I=lambda n:np.asarray(Image.open(s.IMG+n+'.png').convert('RGB')).astype(np.float32)
def snimi(n,a): Image.fromarray(a.clip(0,255).round().astype(np.uint8)).save(f'{OUT}/{n}.png',optimize=True)
def stavi(a,F1,t,x,b,boja,k=1.0,sredina=False):
    """tekst sa levom ivicom (ili sredinom) x i osnovnom linijom b"""
    M,g=s.napisi(F1,t,k); xs=np.where(M.max(0)>.45)[0]; x=int(round(x-(xs[0]+xs[-1])/2 if sredina else x-xs[0])); y=int(round(b-g)); h,w=M.shape
    y0,x0=max(y,0),max(x,0); y1,x1=min(y+h,a.shape[0]),min(x+w,a.shape[1]); m=M[y0-y:y1-y,x0-x:x1-x,None]; a[y0:y1,x0:x1]=a[y0:y1,x0:x1]*(1-m)+np.array(boja,np.float32)*m
    return x+xs[-1]
def sirina(F1,t,k=1.0): M,_=s.napisi(F1,t,k); xs=np.where(M.max(0)>.45)[0]; return xs[-1]-xs[0]
POD={1:(176,255,234),4:(255,174,59)}; MAST={1:(152,0,119),4:(0,0,2)}
def tabla_p(n,ime,t):
    a=np.ones((180,780,3),np.float32)*POD[n]
    for i,r in enumerate(t.split('/')):
        assert sirina(F['P'],r)<735,(ime,r,sirina(F['P'],r)); stavi(a,F['P'],r,27,73+72*i,(0,0,2))
    snimi(ime,a)
PANEL={n:I(f'OKRUZ_POSPIT{n}')[138:] [:,987:] for n in (1,4)}
def traka(n):
    """zuta traka preko tacnog odgovora: medijana odnosa resenje/ponuda iz originala"""
    R=[]; pu={}
    for f in sorted(glob.glob(s.IMG+f'N{n}_O*.png')):
        o=I(os.path.basename(f)[:-4]); r=os.path.basename(f)[:-4].replace('_O','_R')
        if o.shape[0]<400 or o.shape[0]>440: continue
        r=I(r)
        if r.shape!=o.shape: continue
        d=np.abs(r-o).max(2)>25; ys=np.where(d[:,60:380].mean(1)>.4)[0]
        if len(ys)<60: continue
        pu.setdefault(round((ys[0]-17)/84),[]).append((ys[0],r))
    return pu
TR={n:traka(n) for n in (1,4)}
def ponuda(n,ime,L,tac):
    h,w=(426,474) if n==1 else (417,477); a=PANEL[n][:h,:w].copy(); f=F['R']
    i='ABCD'.index(tac); r=a.copy(); y,_=TR[n][i][0] if i in TR[n] else (17+84*i,0)
    # preko podloge je ravna boja, preko rama linearno preslikavanje izmereno na originalima (bela/zuta providna traka)
    m=81; X0=395 if n==1 else 392; lx=11 if n==1 else 9; T=np.array((224,255,86) if n==1 else (254,225,22),np.float32)
    par=[(PANEL[n][yy+3:yy+76,X0:w],u[yy+3:yy+76,X0:w]) for z in TR[n].values() for yy,u in z if u.shape[:2]==(h,w)]
    blok=a[y:y+m]; nb=blok*(T/np.array(POD[n],np.float32))
    for c in range(3):
        A,B=np.polyfit(np.concatenate([q[0][...,c].ravel() for q in par]),np.concatenate([q[1][...,c].ravel() for q in par]),1); nb[:,X0:,c]=blok[:,X0:,c]*A+B
    r[y:y+m,lx:]=nb[:,lx:]
    maks=390-85
    k0=min(1,min(maks/sirina(f,q) for q in L))
    for z in (a,r):
        for q,t in enumerate(L):
            b=82+84*q-(3 if q==0 and 0 else 0); stavi(z,f,'abcd'[q]+')',26,b,MAST[n]); stavi(z,f,t,91 if n==1 else 103,b,MAST[n],k0)
    return a,r
def crtice(a,n,x,y,kor,sir,boja):
    m,_=s.napisi(F['O'],'_') if 0 else (None,None)
    for i in range(n):
        X=int(x+kor*i); a[y:y+7,X:X+sir]=boja; a[y,[X,X+sir-1]]=(a[y,[X,X+sir-1]]+a[y-1,[X,X+sir-1]])/2; a[y+6,[X,X+sir-1]]=(a[y+6,[X,X+sir-1]]+a[y+7,[X,X+sir-1]])/2
        a[y-1,X+2:X+sir-2]=a[y-1,X+2:X+sir-2]*.6+np.array(boja)*.4
def dopuna(n,rec,odg,napred):
    k=len(odg); kor={3:55,4:49,5:49,6:41,7:41}.get(k,37.5); sir={3:44,4:40,5:40,6:35,7:35}.get(k,31); f=F['V']; w=max(306 if n==1 else 294,int(kor*k+40)); h=201 if n==1 else 195
    w=min(w,420); a=PANEL[n][:h,:w].copy(); r=None
    yr,yo=(82,158) if not napred else (172,82); yc=166 if not napred else 91
    for z in (0,1):
        q=PANEL[n][:h,:w].copy(); stavi(q,f,rec,30,yr,MAST[n],.93); crtice(q,k,27,yc,kor,sir,MAST[n])
        if z:
            for i,c in enumerate(odg):
                sc=min(.93,(kor-2)/sirina(f,c)); stavi(q,f,c,27+kor*i+sir/2,yo,MAST[n],sc,True)
        if z: r=q
        else: a=q
    return a,r
def upis(n,t):
    f=F['V']; w=min(int(sirina(f,t)+62+12),600); w=max(w,150); a=PANEL[n][:117 if n==1 else 108,:w].copy(); stavi(a,f,t,32 if n==1 else 36,88 if n==1 else 82,MAST[n],.9 if t[0] in 'ŠŽČ' else 1); return a
PLAVO=np.median(I('N1_S03_01').reshape(-1,3),0); PRAZNA=np.median(np.stack([I(f'N1_S04_{i:02d}') for i in (1,2,3,4,5,6,7,9,10,14,15)]),0); PRAZNA[230:370]=PRAZNA[[*range(90,230)]]
def tabla(v,x):
    a=PRAZNA.copy(); B=(254,254,254)
    if v=='T':
        f=F['T']; (l1,d1),(l2,_)=[r.split(' : ') for r in x]; D=[max(sirina(f,l1),sirina(f,l2)),max(sirina(f,d1),150)]; kol=int(400+(D[0]-D[1])/2*.8); kol=int(np.clip(kol,60+D[0]+44,740-D[1]-44))
        for l,b in (l1,216),(l2,456): stavi(a,f,l,kol-40-sirina(f,l),b,B); stavi(a,f,':',kol,b,B)
        stavi(a,f,d1,kol+46,216,B); stavi(a,f,'?',kol+127,456,B); stavi(a,f,'=',kol-20,340-((s.napisi(f,'=')[1]*0)),B)
    if v in 'NU':
        f=F[v]; c=(133,253,125) if v=='N' else (118,248,2); b=333 if v=='N' else 340; k=min(1,690/sirina(f,x)); L=400-sirina(f,x,k)/2
        if x.endswith('?'): e=stavi(a,f,x[:-2],L,b,c,k); stavi(a,f,'?',L+sirina(f,x,k)-sirina(f,'?',k),b,(254,24,0),k)
        else: stavi(a,f,x,L,b,c,k)
    if v=='V':
        # zarez iz tabli sa nizovima; ostalo rukopisne cifre
        f=F['V']; X=70; k=1.12; T=x.split(' '); 
        def red(z,X):
            for t in T:
                g=t.rstrip(','); 
                if g:
                    c=(20,235,20) if g=='?' else (231,200,1); X=(stavi(z,F['T'] if g=='?' else f,g,X,335,c,k))
                if t.endswith(','): X=stavi(z,F['U'],',',X+10,335,(231,200,1))
                X+=30
            return X-30
        e=red(a.copy(),0); red(a,400-e/2)
    if v=='C':
        for i,r in enumerate(x):
            for c,X in zip(r.split(),(196,406,612)): stavi(a,F['C'],c,X,177+180*i,(47,255,254),1,True)
    if v=='O':
        for t,b in zip(x,(189,380,513)): stavi(a,F['O'],t,400,b,(252,107,1),min(1,690/sirina(F['O'],t)) if t[0]!='(' else 1,True)
    if v=='H2':
        for t,b in zip(x,(215,352,489)): stavi(a,F['O'],t,400,b,(255,102,200),1.05,True)
    if v=='H':
        for t,b in zip(x,(213,351,489)): stavi(a,F['H'],t,113,b,(255,102,200))
        stavi(a,F['H'],'__',395,351,(255,102,200))
    if v=='kocka':                                                    # originalna kocka u drugoj boji
        import colorsys; o=np.asarray(Image.open(s.IMG+'N1_S04_11.png').convert('HSV')).copy(); m=o[...,1]>70; o[...,0]=np.where(m,(o[...,0].astype(int)+85)%256,o[...,0]); a=np.asarray(Image.fromarray(o,'HSV').convert('RGB')).astype(np.float32)
    return a
def bumbam(ime,t):
    f=F['B']; a=np.ones((225,750,3),np.float32)*(67,242,158); L=t.split('/'); 
    for r,b in zip(L,(132,) if len(L)==1 else (90,162)): assert sirina(f,r)<735,(t,sirina(f,r)); stavi(a,f,r,375,b,(0,0,0),1,True)
    snimi(ime,a)
def jedno(z):
    if len(z)==4: k,b,t,d=z; return bumbam(f'N3_{k:02d}_{b:02d}_{d}',t)
    b,(n,k,t,kom,v,odg,d,sl,g)=z; q=f'{k:02d}_{b:02d}'; tabla_p(n,f'N{n}_P{q}',t); o=None
    if v=='s': o,r=ponuda(n,q,*d)
    elif v in 'rl': o,r=dopuna(n,d,odg,v=='l')
    else: r=upis(n,odg)
    if o is not None: snimi(f'N{n}_O{q}',o)
    snimi(f'N{n}_R{q}',r)
    if sl!='foto': snimi(f'N{n}_S{q}',tabla(*sl))
if __name__=='__main__':
    from multiprocessing import get_context
    with get_context('fork').Pool(5) as P: P.map(jedno,p.sa_brojem()+p.bumbam(),4)
    print(len(os.listdir(OUT)))
