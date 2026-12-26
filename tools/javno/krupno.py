#!/usr/bin/env python3
"""Delovi originalne pozadine kao zasebne slicice (moja maska, tudj crtez), za krupan i uspravan raspored na telefonu i TV-u.
Pravi nova/img/KR_*~M.png, senke KR_*S.png i podlogu KR_POZ.png, i dopisuje recepte.   krupno.py DATA"""
import sys,re
import numpy as np
from PIL import Image
from scipy import ndimage as nd
D=sys.argv[1]; T=np.asarray(Image.open(f'{D}/img_ai/UI_IMGPOZADINA.png').convert('RGB')).astype(np.float32); K=3
r,g,b=T[...,0],T[...,1],T[...,2]
zeleno=(g>r+28)&(g>b+10)&(b>r-6)&~((abs(r-b)<14)&(g<95))
zuto=(r>185)&(g>185)&(b<120)
def najveca(m,puna=True):
    if puna: m=nd.binary_fill_holes(m)
    l,n=nd.label(m); v=np.bincount(l.ravel()); v[0]=0; return l==v.argmax()
def meko(m,k=1.1): return nd.gaussian_filter(m.astype(np.float32),k)
def snimi(ime,x,y,w,h,m,jos=''):
    M=meko(m)*255; M=M.clip(0,255).astype(np.uint8)
    Image.fromarray(M).convert('RGB').save(f'{D}/nova/img/{ime}~M.png')
    return f'{ime} {w*K} {h*K} maska\n UI_IMGPOZADINA {x} {y} {w} {h} 0 0 {w*K} {h*K}\n{jos}'
def senka(ime,m,r=26,j=.5):
    P=np.pad(m.astype(np.float32),r*2); s=nd.shift(nd.gaussian_filter(P,r*.5),(r*.5,r*.4),order=1)*j
    a=np.zeros((*P.shape,4),np.uint8); a[...,3]=(s*255).clip(0,255); im=Image.fromarray(a,'RGBA'); im.resize((im.width//3,im.height//3),Image.BICUBIC).save(f'{D}/nova/img/{ime}S.png')
R=''
kr=lambda x,y,w,h:(slice(y*K,(y+h)*K),slice(x*K,(x+w)*K))
# glavni ram: sve unutar zutog obruca
q=(206,122,548,418); z=zuto[kr(*q)]; m=najveca(nd.binary_closing(z,iterations=4)); m=nd.binary_opening(m,iterations=6); m=nd.binary_dilation(najveca(m),iterations=3); R+=snimi('KR_OKVIR',*q,m); senka('KR_OKVIR',m)
# bodovi i televizor voditelja: sve sto nije zelena podloga ni senka
for ime,q,o in (('KR_BODOVI',(16,122,184,116),9),('KR_VOD',(8,242,195,172),5),('KR_SAT',(33,418,151,160),5)):
    c=T[kr(*q)]; ne=~zeleno[kr(*q)]&(c.max(2)>120)&(c.max(2)-c.min(2)>40); m=najveca(nd.binary_closing(np.pad(ne,20),iterations=o)[20:-20,20:-20]); m=nd.binary_dilation(nd.binary_opening(m,iterations=3),iterations=3)
    if ime=='KR_BODOVI': # natpis iznad okvira igra ispisuje sama, pa se ovde uklanja sve iznad narandzaste ivice
        nar=(c[...,0]>190)&(c[...,1]<130)&(c[...,2]<70); prvi=np.where(nar.any(0),nar.argmax(0),0); X=np.arange(m.shape[1]); ok=(X<78)|(X>330); vrh=np.interp(X,X[ok&nar.any(0)],prvi[ok&nar.any(0)]); m[:,78:330]&=(np.arange(m.shape[0])[:,None]>=vrh[None]-5)[:,78:330]
    R+=snimi(ime,*q,m); senka(ime,m)
q=(0,0,250,196); c=T[kr(*q)]; ne=~zeleno[kr(*q)]&((c.max(2)>110)); ne[375:,42:]=False; m=nd.binary_opening(nd.binary_closing(ne,iterations=2),iterations=1); l,n=nd.label(m); v=np.bincount(l.ravel()); v[0]=0; m=v[l]>1500; m=nd.binary_dilation(m,iterations=1); R+=snimi('KR_LOGO',*q,m)
# podloga: isti zeleni preliv, svetlo gore levo
y,x=np.mgrid[0:600,0:960]/np.array([599,959])[:,None,None]; t=(x*.62+y*.38)
A=np.array([[0,108,255,184],[.3,84,222,152],[.62,44,146,96],[1,14,82,48]],float)
P=np.stack([np.interp(t,A[:,0],A[:,i]) for i in(1,2,3)],-1); P+=np.random.default_rng(1).normal(0,.7,P.shape)
Image.fromarray(P.clip(0,255).astype(np.uint8)).save(f'{D}/nova/img/KR_POZ.png')
s=open(f'{D}/nova/recepti.txt').read(); s=re.sub(r'(?m)^KR_\w+ .*\n(?: .*\n)*','',s); open(f'{D}/nova/recepti.txt','w').write(s.rstrip('\n')+'\n'+R)
# svetli crtez dugmeta (34x34) stoji na ovom mestu u isecku
SV={'KR_D_KRAJ':(6,7),'KR_D_PONOVO':(5,7),'KR_D_NAGRADA':(7,9),'KR_D_ABAUT':(10,10),'KR_D_POTVRDI':(10,7)}
# okrugla dugmad: svetloljubicasta mrlja sa crtezom, bez tamnoljubicaste podloge
R=''
for ime,q,klica in (('KR_D_KRAJ',(752,3,48,48),(24,24)),('KR_D_PONOVO',(748,136,50,50),(22,24)),('KR_D_NAGRADA',(748,298,50,54),(22,24)),('KR_D_ABAUT',(728,496,60,56),(30,30)),('KR_D_POTVRDI',(228,536,56,52),(28,26))):
    c=T[kr(*q)]; lj=(c[...,2]>120)&(c[...,1]<95)&(c[...,0]>95)&(c[...,0]<215); lj=nd.binary_opening(lj,iterations=2); ne=nd.binary_opening(~lj,iterations=4); l,n=nd.label(ne); k=l[klica[1]*K,klica[0]*K]
    m=nd.binary_fill_holes(l==k) if k else ne; m=najveca(nd.binary_opening(np.pad(m,20),iterations=14)[20:-20,20:-20]); m=nd.binary_erosion(m,iterations=1); R+=snimi(ime,*q,m,f' UI_ICO{ime[5:]}1 0 0 34 34 {SV[ime][0]*K} {SV[ime][1]*K} 102 102\n')
s=open(f'{D}/nova/recepti.txt').read(); open(f'{D}/nova/recepti.txt','w').write(s+R)
from PIL import ImageDraw,ImageFilter
W,H=1644,126; S=3; im=Image.new('RGBA',(W*S,H*S)); d=ImageDraw.Draw(im)
d.rounded_rectangle((2*S,2*S,W*S-3*S,H*S-3*S),H*S//2-3*S,fill=(76,22,150,255)); d.rounded_rectangle((9*S,9*S,W*S-10*S,H*S-10*S),H*S//2-10*S,fill=(178,178,255,255))
im=im.resize((W,H),Image.LANCZOS); im.save(f'{D}/nova/img/KR_TRAKA.png')
# ugao iza table: slike tabli imaju ljubicast desni donji ugao, pa ispod njega ide ista takva mrlja
im=Image.new('RGBA',(480*S,440*S)); d=ImageDraw.Draw(im); d.rounded_rectangle((2*S,2*S,477*S,437*S),70*S,fill=(40,8,84,255)); d.rounded_rectangle((6*S,6*S,473*S,433*S),66*S,fill=(163,54,247,255)); im.resize((480,440),Image.LANCZOS).save(f'{D}/nova/img/KR_UGAO.png')
