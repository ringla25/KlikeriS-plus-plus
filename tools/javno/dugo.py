#!/usr/bin/env python3
"""Uzor rasporeda za telefon (20:9, 4000x1800) od uzora za 16:9: tabla ide udesno, bodovi i sat u red, televizor je veci.
Od ovih uzora recepti.py posle pravi koordinate isecaka i moj sloj, isto kao za ostale ekrane.   dugo.py UZOR_IMG"""
import sys
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter,binary_fill_holes,binary_opening,binary_erosion,binary_dilation,label
U=sys.argv[1]; I=lambda n:np.asarray(Image.open(f'{U}/{n}.png').convert('RGB')).astype(np.float32)
S,M=I('UI_SIROKO'),I('MP_SIROKO'); W,H,D=4000,1800,650; w0=3200
meko=lambda m,k:gaussian_filter(np.asarray(m,np.float32),k)
def zeleno(T):
    r,g,b=T[...,0],T[...,1],T[...,2]; return binary_opening((g>r+28)&(g>b+10)&(b>r-6)&~((abs(r-b)<14)&(g<95)),iterations=3)
def preliv(P,m):
    X=lambda x,y:np.stack([x**i*y**j for i in range(4) for j in range(4-i)],-1); ys,xs=np.where(m); q=np.random.default_rng(2).choice(len(ys),60000); ys,xs=ys[q],xs[q]; A=X(xs/w0,ys/H); C=P[ys,xs]; t=np.ones(len(ys))
    for _ in range(10): c=np.linalg.lstsq(A*t[:,None],C*t[:,None],rcond=None)[0]; e=abs(A@c-C).max(1); t=1/(1+(e/4)**2)
    yy,xx=np.mgrid[0:H,0:w0].astype(np.float32); return np.concatenate([(X(xx[i:i+300]/w0,yy[i:i+300]/H)@c).astype(np.float32) for i in range(0,H,300)]).clip(20,255)
z=zeleno(M); G=preliv(M,binary_erosion(z&(M[...,1]>90),iterations=16))
GW=np.asarray(Image.fromarray(G.astype(np.uint8)).resize((W,H),Image.BICUBIC)).astype(np.float32); GW=meko(GW,(6,6,0))
def boji(T,x0,x1,dx):
    """isecak uzora presvucen na novi preliv: menja se samo zelena podloga, sa sve senkama"""
    P=T[:,x0:x1]; m=meko(binary_dilation(zeleno(T),iterations=2),2)[:,x0:x1,None]; return P*(1-m)+P*GW[:,x0+dx:x1+dx]/G[:,x0:x1]*m
def sastavi(T):
    O=GW.copy(); O[:,1160+D:w0+D]=boji(T,1160,w0,D)
    L=boji(M,0,620,0); k=np.clip((np.arange(620)-540)/80,0,1)[None,:,None]; ky=np.clip((np.arange(H)-560)/80,0,1)[:,None,None]; a=(1-k)*(1-ky); O[:,:620]=L*a+O[:,:620]*(1-a)
    # ljubicasta mrlja je dodirivala ivicu ekrana, ovde se blago zaobli
    r=T[:,w0-3]; lj=(r[:,2]-r[:,1]>90)&(r[:,0]-r[:,1]>40); l,n=label(lj); sl=np.zeros((H,150),np.float32); boja=np.median(T[(T[...,2]-T[...,1]>120)&(T[...,0]-T[...,1]>70)],0)
    for i in range(1,n+1):
        y=np.where(l==i)[0]
        if len(y)<60: O[max(y[0]-14,0):y[-1]+15,w0+D-26:w0+D]=GW[max(y[0]-14,0):y[-1]+15,w0+D-26:w0+D]; continue
        s,d=(y[0]+y[-1])/2,max((y[-1]-y[0]+1)/2,1)
        for q in y: sl[q,:int(min(34,d*.6)*np.sqrt(max(0,1-((q-s)/d)**2)))+2]=1
    sen=meko(np.roll(sl,(9,9),(0,1)),7)[...,None]*.45
    # senka koja je bila odsecena ivicom ekrana polako nestaje u novom pojasu
    q=np.where(zeleno(T)[:,w0-8],(T[:,w0-8]/G[:,w0-8]).mean(1),np.nan); ok=~np.isnan(q); q=meko(np.interp(np.arange(H),np.where(ok)[0],q[ok]),4); O[:,w0+D:]*=1+(q-1)[:,None,None]*np.exp(-np.arange(150)/28)[None,:,None]
    sl=meko(sl,1)[...,None]; E=O[:,w0+D:]; O[:,w0+D:]=E*(1-sen)*(1-sl)+boja*sl
    return O
O=sastavi(S); P=sastavi(M); R=S-M
for (x0,y0,x1,y1),(k0,a0,b0),(k1,a1,b1) in [((200,8,1090,474),(1.55,48.1,-203.5),(1.55,140,-203.5)),((150,474,1125,1264),(1.6,45.5,-234.4),(2.25,77.6,-368)),((330,1264,930,1795),(1.02,102.5,-8.5),(1.0,429,-412))]:
    d=R[y0:y1,x0:x1]; s=S[y0:y1,x0:x1]; k=k1/k0; pre=lambda v,a,b:round((((v/3)-a)/k0*k1+b)*3)
    if y0<20: d=d.copy(); d[:,:150][np.abs(d[:,:150]).max(2)<60]=0; d[:75,:260]=0
    X,Y=pre(x0,a0,a1),pre(y0,b0,b1); w,h=round((x1-x0)*k),round((y1-y0)*k)
    puna=binary_fill_holes(binary_opening(np.abs(d).max(2)>60,iterations=2)); l,_=label(puna); v=np.bincount(l.ravel()); v[0]=0; puna=(v[l]>4000)&~(zeleno(S)[y0:y1,x0:x1]&(np.abs(d).max(2)<90))
    a=meko(puna,1.2); f=lambda q:np.asarray(Image.fromarray(q).resize((w,h),Image.LANCZOS))
    a=f(a).clip(0,1)[...,None]; dd=np.stack([f(d[...,c]) for c in range(3)],-1); ss=np.stack([f(s[...,c]) for c in range(3)],-1)
    ku=np.minimum.outer(np.minimum(np.arange(h),np.arange(h)[::-1]),np.full(w,1e9)); kx=np.minimum(np.arange(w),np.arange(w)[::-1])[None]; ru=np.clip(np.minimum(ku,kx)/14,0,1)[...,None]
    q0,q1=max(Y,0),min(Y+h,H); B=O[q0:q1,X:X+w]; i=slice(q0-Y,q1-Y); O[q0:q1,X:X+w]=(B+dd[i]*ru[i])*(1-a[i])+ss[i]*a[i]
for n,T in(('UI_DUGO',O),('MP_DUGO',P)): Image.fromarray(T.clip(0,255).round().astype(np.uint8)).save(f'{U}/{n}.png',optimize=False)
