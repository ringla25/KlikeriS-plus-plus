#!/usr/bin/env python3
"""Crta novu siroku pozadinu, dugmad, table mini igara i savete od delova originala. ekran.py SLOVA.pkl MI_DIR IZLAZ"""
import sys,os,pickle,glob
import numpy as np
from PIL import Image,ImageDraw
from scipy.ndimage import gaussian_filter,label,binary_dilation,binary_erosion,binary_fill_holes,distance_transform_edt,map_coordinates
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import slova as s
from slova_k import pismo
F=pickle.load(open(sys.argv[1],'rb')); MI,OUT=sys.argv[2:4]; D=s.IMG; os.makedirs(OUT,exist_ok=True)
I=lambda p:np.asarray(Image.open(p).convert('RGB')).astype(np.float32)
def snimi(n,a): Image.fromarray(a.clip(0,255).round().astype(np.uint8)).save(f'{OUT}/{n}.png',optimize=True)
def meko(m,k): return gaussian_filter(m.astype(np.float32),k)
def popuni(a,fali,ks=(4,12,40,120),poz=None):
    """nedostajuce tacke se popunjavaju od najblizih poznatih suseda"""
    m=((~fali) if poz is None else poz).astype(np.float32); b=a.copy(); f=fali.copy()
    for k in ks:
        d=gaussian_filter(m,k); v=np.stack([gaussian_filter(a[...,c]*m,k) for c in range(3)],-1)/np.maximum(d,1e-6)[...,None]; u=f&(d>.02); b[u]=v[u]; f&=~u
    return b
def tekst(a,f,t,x,b,boja,k,sred=False):
    M,g=s.napisi(f,t,k); h,w=M.shape; x=int(x-w/2 if sred else x); y=int(b-g); m=M[...,None]
    y0,x0=max(y,0),max(x,0); m=m[y0-y:,x0-x:][:a.shape[0]-y0,:a.shape[1]-x0]; z=a[y0:y0+m.shape[0],x0:x0+m.shape[1]]; z[:]=z*(1-m)+np.array(boja,np.float32)*m; return w
sir=lambda f,t,k:s.napisi(f,t,k)[0].shape[1]

# ------------------------------------------------------------------ dugmad
P=I(D+'UI_IMGPOZADINA.png'); H,W=P.shape[:2]
def ljub(a): return (a[...,2]-a[...,1]>120)&(a[...,0]-a[...,1]>55)       # ljubicasta podloga dugmadi
def mrlja(x0,y0,x1,y1):
    """isece dugme iz pozadine: sve sto nije ljubicasto a povezano je sa sredinom"""
    a=P[y0:y1,x0:x1]; l,_=label(binary_erosion(~ljub(a),iterations=5)); m=binary_fill_holes(binary_dilation(l==l[(y1-y0)//2,(x1-x0)//2],iterations=5)&~ljub(a)); return a.copy(),meko(m,1.0)
def ikonica(vrsta,n=8):
    """znak dugmeta kao maska 102x102 (crtano uvecano pa smanjeno)"""
    im=Image.new('L',(102*n,102*n)); d=ImageDraw.Draw(im); q=lambda *v:[x*n for x in v]
    if vrsta=='mini':                                               # klizaljka 3x3 sa praznim poljem
        for r in range(3):
            for c in range(3):
                if (r,c)!=(0,2): d.rounded_rectangle(q(23+20*c,23+20*r,39+20*c,39+20*r),3*n,fill=255)
    else:                                                          # sirok ekran i strelice
        d.rounded_rectangle(q(16,28,86,74),7*n,fill=255); d.rounded_rectangle(q(23,35,79,67),4*n,fill=0)
        d.polygon(q(27,51,40,41,40,61),fill=255); d.polygon(q(75,51,62,41,62,61),fill=255); d.rectangle(q(38,48,64,54),fill=255)
    return np.asarray(im.resize((102,102),Image.LANCZOS)).astype(np.float32)/255
def reljef(a,m,x,y,boja,senka,jak=1.0,rub=2.2):
    """znak sa crnim rubom, sjajem i senkom, kao na originalnoj dugmadi"""
    h,w=m.shape; z=a[y:y+h,x:x+w]
    if senka: 
        sh=np.zeros_like(m); sh[senka:,senka:]=m[:-senka,:-senka]; z[:]=z*(1-.32*meko(sh,1.6)[...,None])
    r=np.clip(meko(m>.4,rub/1.4)*3.2,0,1); g=meko(m,2.2); gy,gx=np.gradient(g); sj=np.clip(-(gx+gy)*9,-1,1)[...,None]
    z[:]=z*(1-.95*jak*r[...,None]); c=np.array(boja,np.float32)*(1+.33*np.minimum(sj,0))+np.maximum(sj,0)*70
    t=m[...,None]; z[:]=z*(1-t*jak)+c.clip(0,255)*t*jak
# prazna mrlja: Ponovo bez strelica
A0,MA=mrlja(2246,412,2382,552); _u=MA>.98; cx=np.hypot(*(np.mgrid[0:140,0:136]-np.argwhere(_u).mean(0)[:,None,None]))
_znak=binary_dilation((A0[...,2]-A0[...,0]<70)|(A0.min(2)<95),iterations=5)&(cx<57)
PRAZNA=popuni(A0,_u&((cx<46)|_znak),(8,18,45),_u&(cx>=46)&~_znak); PRAZNA=np.where((_u&(cx<56))[...,None],np.stack([meko(PRAZNA[...,c],3) for c in range(3)],-1),PRAZNA)
def dugme(ime,vrsta,bx,by):
    """idle slika 132x138 za originalni raspored i dve ikone 102x102"""
    x,y=(bx-5)*3,(by-6)*3; z=P[y:y+138,x:x+132].copy(); m=MA[1:139,2:134,None]; o=z*(1-m)+PRAZNA[1:139,2:134]*m; cist=o.copy()
    reljef(o,ikonica(vrsta),15,18,(196,186,60),0,.62); snimi('UI_DUGME'+ime,o)
    for j,(se,dx) in enumerate([(6,0),(2,2)]):
        q=cist.copy(); reljef(q,ikonica(vrsta),15+dx,18+dx,(255,246,0),se); snimi(f'UI_ICO{ime}{j+1}',q[18:120,15:117])
    return o,MA[1:139,2:134]
DM=dugme('MINI','mini',755,224); DP=dugme('PRIKAZ','prikaz',755,397)

# ------------------------------------------------------------------ siroka pozadina
# raspored sirokog prikaza; isti brojevi su u src/igra.rs, fn deo i SIROKE_IKONE
KG,XG,YG=1.1,1066.667-880,-60
KI,DI=1.02,-21; CX=[469,592,715,838,961]
def siroka():
    yy,xx=np.mgrid[0:H,0:W].astype(np.float32); X=lambda x,y:np.stack([x**i*y**j for i in range(4) for j in range(4-i)],-1)
    zel=(P[...,1]>P[...,0]+45)&(P[...,1]>P[...,2]+18)&(P[...,2]>P[...,0]+5); zel=binary_erosion(zel,iterations=24); zel[:,640:2250][330:1650]=False
    ys,xs=np.where(zel); r=np.random.default_rng(2); q=r.choice(len(ys),60000); ys,xs=ys[q],xs[q]; A=X(xs/W,ys/H); C=P[ys,xs]; w=np.ones(len(ys))
    for _ in range(8):                                             # senke i natpisi su odstupanja, pa im se tezina smanjuje
        k=np.linalg.lstsq(A*w[:,None],C*w[:,None],rcond=None)[0]; e=np.abs(A@k-C).max(1); w=1/(1+(e/4)**2)
    fon=lambda x,y:(X(x,y)@k).astype(np.float32).clip(0,255)
    G=np.concatenate([fon(xx[i:i+300]/W,yy[i:i+300]/H) for i in range(0,H,300)])
    SW,SH=3200,1800; yy,xx=np.mgrid[0:SH,0:SW].astype(np.float32); O=np.concatenate([fon(xx[i:i+300]/SW,yy[i:i+300]/SH) for i in range(0,SH,300)])
    N=np.random.default_rng(3).normal(0,.8,O.shape[:2])[...,None]; O=O+N
    def prenesi(izv,box,k,dx,dy,nacin='senka',bez=()):
        """deo originala u nove koordinate; zelena i zasencena podloga prenosi se kao odnos prema prelivu"""
        x0,y0,x1,y1=[v*3 for v in box]; a=izv[y0:y1,x0:x1]; g=G[y0:y1,x0:x1]; r=a/np.maximum(g,1)
        if nacin=='zbir': d=a-g; m=np.zeros(a.shape[:2],np.float32)
        else:
            sen=(np.abs(r-r.mean(2,keepdims=True)).max(2)<.085)&(r.mean(2)<1.06)&(r.mean(2)>.3); m=(~sen); m=binary_dilation(binary_erosion(m,iterations=1),iterations=2); m=binary_fill_holes(m); l,n=label(m); c=np.bincount(l.ravel()); c[0]=0; m=meko(c[l]>900,.8); d=np.clip(meko3(r,1.2),0,1.02)
        # ivica isecka se stapa
        h_,w_=m.shape; e=np.minimum(np.minimum(np.arange(w_),np.arange(w_)[::-1])[None]+(1e3 if x0==0 or x1==W else 0),1e3); e=np.minimum(e,np.minimum(np.arange(h_)+(1e3 if y0==0 else 0),np.arange(h_)[::-1]+(1e3 if y1==H else 0))[:,None]); e=np.clip(e/18,0,1)*np.ones(m.shape)
        if bez:
            q=np.ones(m.shape,np.float32)
            for u in bez: q[max(u[1]*3-y0,0):max(u[3]*3-y0,0),max(u[0]*3-x0,0):max(u[2]*3-x0,0)]=0
            m=m*q; e=e*np.clip(distance_transform_edt(q)/14,0,1)
        X0,Y0,X1,Y1=[int(round(v*3)) for v in (box[0]*k+dx,box[1]*k+dy,box[2]*k+dx,box[3]*k+dy)]
        R=lambda u:np.asarray(Image.fromarray(u.astype(np.float32)).resize((X1-X0,Y1-Y0),Image.LANCZOS))
        cx0,cy0,cx1,cy1=max(X0,0),max(Y0,0),min(X1,SW),min(Y1,SH); sl=(slice(cy0-Y0,cy1-Y0),slice(cx0-X0,cx1-X0)); z=O[cy0:cy1,cx0:cx1]
        M=np.clip(R(m),0,1)[sl][...,None]; E=np.clip(R(e),0,1)[sl][...,None]; a_=np.stack([R(a[...,c]) for c in range(3)],-1)[sl]; d_=np.stack([R(d[...,c]) for c in range(3)],-1)[sl]
        pod=z+d_*E if nacin=='zbir' else z*(1-E+E*d_); z[:]=pod*(1-M)+a_*M
    meko3=lambda a,k:np.stack([gaussian_filter(a[...,c],k) for c in range(3)],-1)
    B=P.copy(); iz=[]
    for ime,bx,sl in [('Kraj',(2248,0,2400,156),(755,128)),('Ponovo',(2246,408,2382,556),(755,202)),('Nagrada',(2250,892,2388,1052),(755,350)),('Abaut',(2170,1492,2364,1648),(755,498))]:
        if ime=='Abaut': a=I(D+'UI_IMGABDUGME.png'); u=np.zeros((H,W),bool); q=P[1500:1641,2178:2349]; l,_=label(~ljub(a)); m=binary_fill_holes(l==l[70,85]); mm=meko(m,1.); u[1500:1641,2178:2349]=m
        else:
            a,mm=mrlja(*bx); 
            u=np.zeros((H,W),bool); u[bx[1]:bx[3],bx[0]:bx[2]]=mm>.02
        c=np.argwhere(mm>.5); iz.append((a,mm,sl)); 
        if ime!='Kraj':
            y0,x0=np.argwhere(u).min(0)-60; y1,x1=np.argwhere(u).max(0)+60; x1=min(x1,W); kr=B[y0:y1,x0:x1]; uu=binary_dilation(u[y0:y1,x0:x1],iterations=4); poz=ljub(kr)&~uu; B[y0:y1,x0:x1]=np.where(uu[...,None],popuni(kr,~poz,(5,15,45,120)),kr)
    prenesi(P,(0,0,240,192),.68,0,0,bez=[(22,147,74,192),(38,142,80,192),(74,136,240,192),(150,128,240,192),(205,110,240,192)])
    for i,x in enumerate([260,351,440,530,620]): prenesi(P,(x,12,x+90,108),KI,CX[i]-(x+45)*KI,DI,'zbir')     # nivoi, ravnomerno duz celog glavnog prozora
    prenesi(P,(14,408,199,590),1.02,102.5,-8.5); 
    dole=np.ones((H,W),np.float32); 
    prenesi(P,(16,136,200,238),1.55,48.1,-203.5,bez=[(0,0,72,145)]); prenesi(P,(8,240,203,414),1.6,45.5,-234.4)
    prenesi(B,(196,108,800,600),KG,XG,YG,bez=[(190,100,206,470),(190,588,226,600)])
    for a,mm,(x,y) in iz+[(DM[0],DM[1],(755,276)),(DP[0],DP[1],(755,424))]:
        ys,xs=np.where(mm>.5); cx,cy=(xs[0:].min()+xs.max())/2,(ys.min()+ys.max())/2; k=KG
        w_,h_=round(a.shape[1]*k),round(a.shape[0]*k); R=lambda u:np.asarray(Image.fromarray(u.astype(np.float32)).resize((w_,h_),Image.LANCZOS)); M=np.clip(R(mm),0,1)[...,None]
        # sredina znaka mora da padne tacno na sredinu ikone 34x34
        X0=round(((x+17)*k+XG)*3-cx*k); Y0=round(((y+17)*k+YG)*3-cy*k); z=O[Y0:Y0+h_,X0:X0+w_]; M=M[:z.shape[0],:z.shape[1]]; z[:]=z*(1-M)+np.stack([R(a[...,c]) for c in range(3)],-1)[:z.shape[0],:z.shape[1]]*M
    snimi('UI_SIROKO',O)

# ------------------------------------------------------------------ table mini igara
def karton():
    """zuti okvir i narandzasta podloga petog nivoa sa praznim belim papirom"""
    a=I(D+'OKRUZ_POCSTA5.png'); nar=np.array([255,174,64],np.float32); h,w=a.shape[:2]
    ne=np.abs(a-a[330:420,60:80].mean((0,1))).max(2)>26; l,_=label(ne); m=l==l[600,800]; m[:80]=0
    im=Image.new('L',(w,h)); ImageDraw.Draw(im).rounded_rectangle((78,84,1476,1058),70,fill=255); m=binary_fill_holes(m)|(np.asarray(im)>0); im=Image.new('L',(w,h)); ImageDraw.Draw(im).ellipse((105,860,515,1030),fill=255); m|=np.asarray(im)>0
    m=meko(m,7)>.5; d=distance_transform_edt(m); un=np.clip(d-1,0,1)[...,None]; dn=np.roll(np.roll(m,-9,0),-9,1)&m; sj=meko(~dn&m,7)[...,None]
    van=distance_transform_edt(~m); crt=np.clip(3.2-van,0,1)[...,None]*(~m)[...,None]; a=a*(1-crt)+np.array([60,30,0],np.float32)*crt; bel=255-sj*62
    return a*(1-un)+bel*un
IGRE={1:('Hanojska kula 5','Prenesi sve koturove na desni stub, jedan po jedan. Veći kotur ne sme na manji.'),2:('Hanojska kula 6','Prenesi sve koturove na desni stub, jedan po jedan. Veći kotur ne sme na manji.'),3:('Hanojska kula 7','Prenesi sve koturove na desni stub, jedan po jedan. Veći kotur ne sme na manji.'),
5:('Osmica','Složi brojeve po redu, tako da prazno polje bude poslednje.'),6:('Petnaestica','Složi brojeve po redu, tako da prazno polje bude poslednje.'),7:('Dvadesetčetvorka','Složi brojeve po redu, tako da prazno polje bude poslednje.'),
11:('Rov 7','Dovedi broj 1 na početak rova. Udubljenja služe za mimoilaženje.'),12:('Rov 9','Dovedi broj 1 na početak rova. Udubljenja služe za mimoilaženje.'),
13:('Dual','Zameni mesta žutim i crvenim kuglicama. Kuglica ide na susedno polje ili preskače jednu.'),14:('Dual 1-4','Zameni mesta kuglicama tako da brojevi rastu ka krajevima. Sme se preskočiti jedna.'),
15:('Viktorija','Zameni mesta kuglicama. Kuglica ide ukoso na susedno polje ili preskače jednu.'),20:('KM-niz','Klikni na kuglicu u otvoru i ona odlazi na vrh. Složi ih po redu od 0 do 9.')}
def table():
    K=karton(); f=dict(F['R'],S=dict(F['P']['S'],**F['R']['S']))
    z=F['P']['S'].get('-') or F['P']['S'].get('–'); k_=F['R']['mala']/F['P']['mala']
    if '-' not in F['R']['S']:
        m=np.zeros((10,26),np.float32); m[1:9,2:24]=1; b=F['R']['S']['a']; f['S']['-']=dict(b,m=meko(m,1.),y=b['y']+b['m'].shape[0]//2-5,w=26,h=10)
    for c in ',': z=F['P']['S'][c]; f['S'][c]=dict(z,m=np.asarray(Image.fromarray(z['m'].astype(np.float32)).resize((max(1,round(z['m'].shape[1]*k_)),max(1,round(z['m'].shape[0]*k_))),Image.LANCZOS)).clip(0,1),**{q:z[q]*k_ for q in('y','w','h','d','l','dx')})
    def dugme(a,x,y,w,h,t,boja):
        im=Image.new('L',(a.shape[1]*2,a.shape[0]*2)); ImageDraw.Draw(im).rounded_rectangle((x*6,y*6,(x+w)*6,(y+h)*6),66,fill=255); m=np.asarray(im.resize((a.shape[1],a.shape[0]),Image.LANCZOS)).astype(np.float32)/255
        c=meko(np.roll(np.roll(m,7,0),7,1),6)[...,None]; a[:]=a*(1-.35*c*(1-m[...,None])); r=np.clip(meko(m,2)*2.2,0,1)[...,None]; a[:]=a*(1-r)+np.array([20,20,60],np.float32)*r; q=meko(m,5); gy,gx=np.gradient(q); j=np.clip(-(gx+gy)*9,-1,1)[...,None]
        a[:]=a*(1-m[...,None])+(np.array(boja,np.float32)*(1+.25*np.minimum(j,0))+60*np.maximum(j,0)).clip(0,255)*m[...,None]; tekst(a,f,t,(x+w/2)*3,(y+h*.68)*3,(60,0,110),.62,True)
    for i,(n,p) in IGRE.items():
        a=K.copy(); tekst(a,f,n,100,154,(206,16,60),.92); e=np.asarray(Image.open(f'{MI}/MI{i:02d}_EKRAN.png').convert('RGB').resize((1323,756),Image.LANCZOS)).astype(np.float32); a[174:930,96:1419]=e
        k=.62
        while 1:
            L=[];r=''
            for q in p.split(' '):
                if r and sir(f,r+' '+q,k)>900: L.append(r); r=q
                else: r=(r+' '+q).strip()
            L.append(r)
            if len(L)<=2: break
            k*=.97
        for j,r in enumerate(L): tekst(a,f,r,100,982+j*52,(80,16,130),k)
        dugme(a,349,317,62,30,'Ispočetka',(130,235,190)); dugme(a,416,317,56,30,'Nazad',(150,155,250)); snimi(f'MINI_{i:02d}',a)
    a=K.copy(); tekst(a,f,'Izaberi mini igru',777,150,(206,16,60),.95,True)
    for j,(i,(n,_)) in enumerate(IGRE.items()): k=min(.62,300/sir(f,n,1)); tekst(a,f,n,(43+113*(j%4)+45)*3,(56+97*(j//4)+91)*3,(80,16,130),k,True)
    snimi('MINI_IZBOR',a)
    b=np.zeros((240,750,3),np.float32)+255; im=Image.new('L',(1500,480)); ImageDraw.Draw(im).rounded_rectangle((16,16,1484,464),120,fill=255); m=np.asarray(im.resize((750,240),Image.LANCZOS)).astype(np.float32)/255; r=np.clip(meko(m,3)*2.4,0,1)
    c=np.zeros((240,750,3),np.float32); c[:]=(30,60,40); c=c*(1-m[...,None])+np.array([128,255,196],np.float32)*m[...,None]; tekst(c,f,'Rešeno. Bravo',375,152,(214,10,60),1.7,True)
    Image.fromarray(np.dstack([c,r*255]).clip(0,255).astype(np.uint8)).save(f'{OUT}/MINI_BRAVO.png')
def saveti():
    Kf=pismo(); L=[I(p) for p in sorted(glob.glob(D+'KOMENT_K*.png')) if Image.open(p).size==(600,120)]; pod=np.stack([meko(np.median(np.stack(L),0)[...,c],6) for c in range(3)],-1)
    x=I(D+'KOMENT_K10.png'); d=np.abs(x-pod).max(2); boja=np.median(x[d>.8*d.max()],0); print('savet',boja,pod.mean((0,1)))
    for i,t in {23:'Dodatne igre !',24:'Prikaz originala/(klikni za drugi)',25:'Prikaz razvučen/(klikni za drugi)',26:'Novi široki prikaz/(klikni za drugi)',27:'Izaberi igru',28:'Pomeraj klikom miša',29:'Zadatak je rešen !'}.items():
        a=pod.copy(); R=t.split('/')
        for j,r in enumerate(R): tekst(a,Kf,r,300,(72 if len(R)==1 else 52+47*j),boja,1.0,True)
        snimi(f'KOMENT_K{i}',a)
def ikone():
    """slicice nivoa bez zelenog pravougaonika, za siroki prikaz"""
    for i in range(1,6):
        a=I(D+f'UI_ICONIVO{i}.png'); h,w=a.shape[:2]; r=np.concatenate([a[:6].reshape(-1,3),a[-6:].reshape(-1,3),a[:,:6].reshape(-1,3),a[:,-6:].reshape(-1,3)]); q=np.abs(a-np.median(r,0)).max(2)>38
        l,_=label(q); c=np.bincount(l.ravel()); c[0]=0; m=meko(binary_dilation(c[l]>60,iterations=2),1.2)
        Image.fromarray(np.dstack([a,m.clip(0,1)*255]).clip(0,255).astype(np.uint8)).save(f'{OUT}/UI_SIRINIVO{i}.png',optimize=True)
if __name__=='__main__':
    from multiprocessing import get_context
    c=get_context('fork'); L=[c.Process(target=x) for x in (siroka,table,saveti,ikone) if len(sys.argv)<5 or x.__name__ in sys.argv[4:]]; [x.start() for x in L]; [x.join() for x in L]; print([x.exitcode for x in L])
