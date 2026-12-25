#!/usr/bin/env python3
"""Recepti za ekrane sastavljene od delova originala. U data/nova/recepti.txt idu samo koordinate isecaka, a u IZLAZ_IMG moj sloj:
zeleni preliv, ravne ljubicaste i bele povrsine i senke, sa rupama kroz koje se vidi original sa korisnikovog diska.
recepti.py DISK_SLIKE_1X UZOR_IMG IZLAZ_IMG RECEPTI.txt"""
import sys,os
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter,label,binary_dilation,binary_erosion,binary_fill_holes,binary_opening,binary_closing
ORG,UZ,O,R=sys.argv[1:5]; rec=[]
I=lambda d,n,m='RGB':np.asarray(Image.open(f'{d}/{n}.png').convert(m)).astype(np.float32)
meko=lambda m,k:gaussian_filter(np.asarray(m,np.float32),k)
def snimi(n,a): Image.fromarray(np.asarray(a).clip(0,255).round().astype(np.uint8)).save(f'{O}/{n}.png',optimize=True)
def recept(ime,w,h,delovi,maska=False):
    rec.append(f'{ime} {w} {h}'+(' maska' if maska else '')); rec.extend(' '+' '.join(str(round(v,1)) if not isinstance(v,str) else v for v in d) for d in delovi)
def slozi(w,h,delovi):
    C=np.zeros((h,w,3),np.float32)
    for n,x,y,a,b,X,Y,A,B in delovi:
        s=Image.open(f'{ORG}/{n}.png').convert('RGB').crop((x,y,x+a,y+b)).resize((round(A),round(B)),Image.BICUBIC); s=np.asarray(s); X,Y=round(X),round(Y); y0,x0,y1,x1=max(Y,0),max(X,0),min(Y+s.shape[0],h),min(X+s.shape[1],w); C[y0:y1,x0:x1]=s[y0-Y:y1-Y,x0-X:x1-X]
    return C
def preliv(P,maska):
    """gladak zeleni preliv: polinom treceg stepena"""
    h,w=P.shape[:2]; X=lambda x,y:np.stack([x**i*y**j for i in range(4) for j in range(4-i)],-1); ys,xs=np.where(maska); q=np.random.default_rng(2).choice(len(ys),60000); ys,xs=ys[q],xs[q]; A=X(xs/w,ys/h); C=P[ys,xs]; t=np.ones(len(ys))
    for _ in range(10): c=np.linalg.lstsq(A*t[:,None],C*t[:,None],rcond=None)[0]; e=abs(A@c-C).max(1); t=1/(1+(e/4)**2)
    yy,xx=np.mgrid[0:h,0:w].astype(np.float32); return np.concatenate([(X(xx[i:i+300]/w,yy[i:i+300]/h)@c).astype(np.float32) for i in range(0,h,300)]).clip(0,255)
LJ=np.array([152,52,240],np.float32); LAV=np.array([180,182,255],np.float32)
def sloj(ime,delovi,cist=(),puni=()):
    """gde je uzor zelen ide preliv, gde je ravno ljubicast ili lavanda ide ravna boja, a sve ostalo je rupa"""
    T=I(UZ,ime); h,w=T.shape[:2]; C=slozi(w,h,delovi); r,g,b=T[...,0],T[...,1],T[...,2]
    zel=(g>r+28)&(g>b+10)&(b>r-6)&~((abs(r-b)<14)&(g<95)); zel=binary_opening(zel,iterations=3)
    # zelena u studiju i u senci ostaje original: moj preliv ide samo tamo gde uzor prati gladak preliv ili njegovu senku
    G=preliv(T,binary_erosion(zel&(g>90),iterations=16)); preliv_cache[ime]=G; q=T/np.maximum(G,1); sen=(np.abs(q-q.mean(2,keepdims=True)).max(2)<.10)&(q.mean(2)<1.09)&(q.mean(2)>.28)
    l,n=label(sen&zel|sen&binary_dilation(zel,iterations=4)); v=np.bincount(l.ravel()); v[0]=0; zel=v[l]>9000; zel=binary_dilation(binary_erosion(~binary_opening(~zel,iterations=2),iterations=1),iterations=1)
    if 'SIROKO' in ime or 'DUGO' in ime:                          # levo od ekrana: rub originalne zelene oko predmeta je moj preliv, inace ostaje svetao prsten
        xl=1255 if w==3200 else 1905; ze=lambda q:(q[...,1]>q[...,0]+18)&(q[...,1]>q[...,2]+6); pr=binary_fill_holes(binary_opening(~ze(C[:,:xl])&(C[:,:xl].max(2)>0),iterations=2))
        l,_=label(pr); v=np.bincount(l.ravel()); v[0]=0; pr=binary_dilation(v[l]>1500,iterations=1); pr[:300,:345]=True; zel[:,:xl]|=~pr
    LJ=np.median(C[(C[...,2]-C[...,1]>120)&(C[...,0]-C[...,1]>55)],0); print(ime,'ljubicasta',LJ)
    lj=(np.abs(T-LJ).max(2)<34); lj=binary_opening(lj,iterations=5); lav=(np.abs(T-LAV).max(2)<20); lav=binary_opening(lav,iterations=5)
    razl=meko(np.abs(T-C).max(2),3)>26; siri=lambda m:binary_dilation(m,iterations=7)
    lj&=siri(razl); lav&=siri(razl)
    # mesta gde je na originalu staro dugme ili polje: cela povrsina dobija ravnu boju
    yy,xx=np.mgrid[0:h,0:w]; siroko=(b-g>95)&(r-g>40)
    for cx,cy,pr in puni:
        k=np.hypot(xx-cx,yy-cy)<abs(pr); lj|=k&(siroko|(pr>0)); lav&=~k|(pr==-200)
    if ime[:3]=='MP_':                                             # ostatak ivice starog polja za unos
        lav|=binary_closing(lj|lav,iterations=12)&~(lj|lav)&(yy>.9*h)
    lj&=~binary_dilation((C[...,0]>190)&(C[...,1]>190)&(C[...,2]<130),iterations=5)
    A=np.zeros((h,w),np.float32); B=np.zeros_like(T); j=np.clip(q.mean(2),.25,1.0); j=meko(np.where(zel,j,1),2.5)/np.maximum(meko(zel.astype(np.float32)*0+1,2.5),1e-3)
    zz=meko(zel,.9); B=G*np.where(zel,j,meko(np.where(zel,j,0),6)/np.maximum(meko(zel,6),1e-3))[...,None]; A=zz
    for m,c in((lj,LJ),(lav,LAV)): m=meko(m,.9); n=m+A*(1-m); B=(c*m[...,None]+B*(A*(1-m))[...,None])/np.maximum(n,1e-6)[...,None]; A=n
    for x0,y0,x1,y1 in cist: A[y0:y1,x0:x1]=0
    B[A<.004]=0; return T,C,B,A
def traka(ime,C,B,A,mesta):
    """Ljubicasta traka sa dugmadima desno od ekrana, nacrtana po pravilima originala: ravna boja, svetla ivica gore i levo, tamna linija i senka dole i desno.
    Kroz nju se vide samo dugmad sa originala. Obris je izvucen iz uzora za siroki ekran, a telefon koristi isti, pomeren."""
    T=I(UZ,'UI_SIROKO'); h,w0=T.shape[:2]; w=C.shape[1]; x0=w0-400; X=x0+650*(w>w0); W=w-X; t=T[:,x0:]; r,g,b=t[...,0],t[...,1],t[...,2]
    yy,xx=np.mgrid[0:h,0:W]; m=np.zeros((h,W),bool); m[:,:400]=(b-g>95)&(r-g>40)&(b>150)
    for cx,cy,R in mesta: m|=np.hypot(xx+x0-cx,yy-cy)<(68 if cy<350 or abs(cy-787)<9 else 60)
    m=binary_closing(np.pad(m,40),iterations=14)[40:-40,40:-40]; m=binary_opening(m,iterations=8); l,_=label(m); m=binary_fill_holes(l==np.bincount(l[l>0]).argmax()); m=meko(m,7)>.5; tv=m
    m=meko(m,1.1); P=lambda q,dx,dy:np.roll(np.roll(q,dy,0),dx,1)
    lj=np.median(C[(C[...,2]-C[...,1]>120)&(C[...,0]-C[...,1]>55)],0)
    sv=np.clip(1-meko(P(tv,5,5),2),0,1); ta=np.clip(1.15-1.15*meko(P(tv,-4,-4),1.6),0,1)
    boja=lj+(np.array([235,215,255])-lj)*(sv*.8)[...,None]; boja=boja*(1-ta*.88)[...,None]
    # zelena oko trake je moj preliv sa njenom senkom
    se=np.clip(meko(P(tv,13,13),8)*.62,0,1); osn=preliv_cache[ime][:,X:]*(1-se)[...,None]
    kraj=np.where(tv.any(1),W-np.argmax(tv[:,::-1],1),0); de=(kraj[:,None]>0)&(xx>=kraj[:,None]-1); de|=binary_dilation(tv,iterations=8)&(yy<258); de|=(yy>165)&(yy<260)&(xx>370); de|=(W>400)&(xx>380); de=meko(de,.8)
    dno=np.where(tv.any(1))[0].max(); de=np.maximum(de,np.clip((yy-dno+20)/20,0,1)*np.clip((xx-250)/45,0,1))
    rupa=np.zeros((h,W),bool); c=C[:,X:]
    for cx,cy,R in mesta:
        if R<=60: continue
        k=(np.hypot(xx+x0-cx,yy-cy)<R)&(np.abs(c-lj).max(2)>30)&~((c[...,1]>c[...,0]+15)&(c[...,1]>c[...,2]-5)); k=binary_fill_holes(binary_closing(k,iterations=3)); k=binary_opening(k,iterations=10); l,n=label(k)
        if n: rupa|=l==1+np.argmin([np.hypot(np.where(l==i)[1].mean()+x0-cx,np.where(l==i)[0].mean()-cy) for i in range(1,n+1)])
    ru=meko(binary_dilation(rupa,iterations=1),.9); u=np.maximum(m,de)
    n=u*(1-ru); f=(boja*m[...,None]+osn*(u-m)[...,None])/np.maximum(u,1e-6)[...,None]
    b0,a0=B[:,X:],A[:,X:]; o=a0*(1-n)*(1-ru); na=n+o; nb=(f*n[...,None]+b0*o[...,None])/np.maximum(na,1e-6)[...,None]; nb[na<.004]=0; B[:,X:]=nb; A[:,X:]=na
def jedan(z):
    ime,del_,puni,mesta=z; T,C,B,A=sloj(ime,del_,puni=puni)
    if mesta: traka(ime,C,B,A,mesta)
    rec.clear(); zavrsi(ime,T.shape[1],T.shape[0],del_,B,A); return list(rec)
preliv_cache={}
def zavrsi(ime,w,h,delovi,B,A): recept(ime,w,h,delovi); snimi(ime,np.dstack([B,A*255]))
if __name__=='__main__':
    P='UI_IMGPOZADINA'; d=lambda x,y,x1,y1,k,dx,dy:(P,x,y,x1-x,y1-y,(x*k+dx)*3,(y*k+dy)*3,(x1-x)*k*3,(y1-y)*k*3)
    KG,XG,YG=1.1,1066.667-880,-60; KI,DI=1.02,-21; CX=[469,592,715,838,961]
    glavni=d(196,108,800,600,KG,XG,YG)
    # dugmad presele uz desnu ivicu: krug oko sredine starog dugmeta ide oko sredine novog
    def dug(cx,cy,x,y,r=21,v=22): X,Y=(x+17)*KG+XG,(y+17)*KG+YG; return (P,cx-r,cy-v,2*r,2*v,(X-r*KG)*3,(Y-v*KG)*3,2*r*KG*3,2*v*KG*3)
    siroko=[glavni,d(0,0,240,192,.68,0,0)]+[d(x,12,x+90,98,KI,CX[i]-(x+45)*KI,DI) for i,x in enumerate([260,351,440,530,620])]+[d(14,408,199,590,1.02,102.5,-8.5),d(42,136,200,150,1.55,48.1,-203.5),d(24,150,200,238,1.55,48.1,-203.5),d(8,240,203,414,1.6,45.5,-234.4)]
    dugm=[(P,750,3,50,48,(753*KG+XG-2)*3,(127*KG+YG-2)*3,50*KG*3,48*KG*3),dug(771,160,755,202),dug(772,324,755,350,21,25),dug(755,523,755,498,29,26)]
    # isti ekrani za telefon 20:9 (uzori: dugo.py)
    X0=XG; XG+=650/3; gd=d(196,108,800,600,KG,XG,YG); dugmd=[(P,750,3,50,48,(753*KG+XG-2)*3,(127*KG+YG-2)*3,50*KG*3,48*KG*3),dug(771,160,755,202),dug(772,324,755,350,21,25),dug(755,523,755,498,29,26)]; XG=X0
    dugo=[gd,d(0,0,240,192,.68,0,0)]+[d(x,12,x+90,98,KI,CX[i]+650/3-(x+45)*KI,DI) for i,x in enumerate([260,351,440,530,620])]+[d(14,408,199,590,1.0,429,-412),d(16,136,200,238,1.55,140,-203.5),d(8,240,203,414,2.25,77.6,-368)]
    m=lambda x,y:(((x+17)*KG+XG)*3,((y+17)*KG+YG)*3)
    PUNI=dict(UI_SIROKO=[(*m(755,276),60),(*m(755,424),60),(*m(755,202),-130),(*m(755,350),-130),(*m(755,498),-140)],MP_SIROKO=[(*m(755,y),-150) for y in(202,276,350,424,498)]+[(*m(755,276),60),(*m(755,424),60),(1500,1730,-200)],MP_POZADINA=[(2316,y,-150) for y in(700,960,1100,1250,1500,1640)]+[(800,1720,-200)])
    dm=lambda y,r:(*m(755,y),r); SV=dict(UI=[dm(128,92),dm(202,74),dm(276,58),dm(350,74),dm(424,58),dm(498,96)],MP=[dm(128,92),dm(202,74),dm(276,58),dm(350,58),dm(424,58),dm(498,58)]); TR=dict(SIROKO=SV,DUGO=SV)
    for a,b in(('UI_SIROKO','UI_DUGO'),('MP_SIROKO','MP_DUGO')): PUNI[b]=[(x+650,y,r) for x,y,r in PUNI[a]]
    L=(('UI_DUGO',dugo+dugmd),('MP_DUGO',[gd,dugo[1]]+dugmd[:2]),('UI_SIROKO',siroko+dugm),('MP_SIROKO',[siroko[0],siroko[1]]+dugm[:2]),('MP_POZADINA',[(P,0,0,800,600,0,0,2400,1800)]))
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(3) as e:
        for v in e.map(jedan,[(i,d_,PUNI[i],TR.get(i.split('_')[1],{}).get(i[:2])) for i,d_ in L]): rec.extend(v)
    a=I(UZ,'MP_SAT','RGBA')[...,3]; h,w=a.shape; x,y=136,420; k=1.02; dd=[(P,round((x-102.5)/k),round((y+8.5)/k),151,155,0,0,151*k*3,155*k*3)]; recept('MP_SAT',w,h,dd,True); snimi('MP_SAT~M',np.dstack([a]*3))
    # prazna tabla mini igara: tabla petog nivoa bez natpisa
    T=I(UZ,'MINI_PRAZNA'); dd=[('OKRUZ_POCSTA5',0,0,518,390,0,0,1554,1170)]; C=slozi(1554,1170,dd); bel=T.min(2)>150; bel&=(T.max(2)-T.min(2))<26; l,_=label(bel); v=np.bincount(l.ravel()); v[0]=0; bel=binary_fill_holes(l==v.argmax()); m=meko(bel,1.2); od=np.clip(T.mean(2)/254,.6,1); od=np.where(bel,meko(od,3),1)
    nar=np.array([255,174,64],np.float32); tr=binary_dilation(meko(np.abs(T-C).max(2),4)>22,iterations=8)&(np.abs(T-nar).max(2)<30)&~bel; mn=meko(tr,1.5)
    A=m+mn*(1-m); B=(np.array([252,255,253])*od[...,None]*m[...,None]+nar*(mn*(1-m))[...,None])/np.maximum(A,1e-6)[...,None]; B[A<.004]=0; zavrsi('MINI_PRAZNA',1554,1170,dd,B,A)
    for i in range(1,6): a=I(UZ,f'UI_SIRINIVO{i}','RGBA')[...,3]; recept(f'UI_SIRINIVO{i}',a.shape[1],a.shape[0],[(f'UI_ICONIVO{i}',0,0,90,80,0,0,a.shape[1],a.shape[0])],True); snimi(f'UI_SIRINIVO{i}~M',np.dstack([a]*3))
    open(R,'w').write('# Ekrani od delova originala: IME SIRINA VISINA [maska], pa redovi  SLIKA x y w h  ->  x y w h\n'+'\n'.join(rec)+'\n')
