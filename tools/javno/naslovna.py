#!/usr/bin/env python3
"""Ikona, omoti i pozadina instalera. Ikona je ona iz 2002 (ljubicasti kliker na zelenom), precrtana u visokoj rezoluciji.
naslovna.py KLIKERI_DIR(1000 px) IZLAZ_DATA      (klikere pravi sitnice.py uz VELIKI=dir)"""
import sys,os
import numpy as np
from PIL import Image,ImageDraw,ImageFont,ImageFilter
T=os.path.dirname(os.path.abspath(__file__)); KD,D=sys.argv[1:3]; F=T+'/../pismo/Boogaloo-Regular.ttf'
K={b:Image.open(f'{KD}/KLIK_{b}.png').convert('RGBA') for b in 'RGBYMT'}
OM=D+'/nova/omoti'; os.makedirs(OM,exist_ok=True)
def ikona(n):
    N=1024; a=Image.new('RGBA',(N,N)); d=ImageDraw.Draw(a); r=round(N*(.10 if n<=32 else .17)); d.rounded_rectangle((8,8,N-9,N-9),r,fill=(38,20,44,255)); m=Image.new('L',(N,N)); b=26 if n>32 else 34
    ImageDraw.Draw(m).rounded_rectangle((8+b,8+b,N-9-b,N-9-b),max(r-b,8),fill=255); y,x=np.mgrid[0:N,0:N]/N; t=np.clip(1.06-.30*(x*.45+y*.75)**1.3,0,1.06)[...,None]
    p=Image.fromarray(np.dstack([np.clip(np.array([112,244,166])*t,0,255),np.full((N,N),255)]).astype('uint8')); a.paste(p,(0,0),m); k=K['M'].resize((990,990),Image.LANCZOS); a.alpha_composite(k,(42,40))
    a=a.resize((n,n),Image.LANCZOS); return a.filter(ImageFilter.UnsharpMask(.6,60,0)) if n<=48 else a
def podloga(w,h,desno=True):
    y,x=np.mgrid[0:h,0:w]; u=x/w; v=y/h; t=np.clip((u*.75+v*.65)/1.4,0,1)[...,None]; a=np.array([108,255,184])*(1-t)**1.3+np.array([4,84,48])*(1-(1-t)**1.3)
    q=min(w,h); r=np.hypot(x,y)/q; def_=lambda z,c:None
    k=np.clip((.62-r+.04*np.sin(np.arctan2(y,x+1)*5))*q/1.5,0,1)[...,None]; s=np.clip((.66-r)*8,0,1)[...,None]*.3; a=a*(1-s)+np.array([0,60,40])*s; a=a*(1-k)+np.array([255,240,120])*k
    f=np.zeros((h,w))                                                      # ljubicasta mrlja u donjem desnom uglu
    for cx,cy,cr in ((1.0,1.0,.42),(.86,1.03,.2),(1.02,.72,.2),(.74,1.06,.13),(.98,.56,.1)): f=np.maximum(f,np.clip((cr*q-np.hypot(x-cx*w,y-cy*h))/1.5,0,1))
    if desno: g=np.asarray(Image.fromarray((f*255).astype('uint8')).filter(ImageFilter.GaussianBlur(q*.012)),float)/255; sj=np.clip(np.roll(np.roll(g,-int(q*.012),0),-int(q*.012),1)-g,-1,1); a=a*(1-np.roll(np.roll(g,-int(q*.014),0),-int(q*.014),1)[...,None]*.35); a=a*(1-f[...,None])+(np.array([163,57,244])+0*a)*f[...,None]; a+=((g-np.roll(np.roll(g,int(q*.01),0),int(q*.01),1))*f)[...,None]*110
    return Image.fromarray(a.clip(0,255).astype('uint8')).convert('RGBA')
BOJE=dict(zip('Klikeri',[(70,120,255),(240,60,60),(40,205,80),(190,80,250),(255,150,30),(70,120,255),(240,60,60)]))
def natpis(w,t='KlikeriS++',gore=None,nagib=6):
    """siroka saljiva slova u raznim bojama, belo oivicena, sa senkom"""
    R=[(74,120,255),(240,56,60),(38,200,84),(178,74,250),(255,146,24),(74,120,255),(240,56,60),(250,214,20),(38,200,84),(178,74,250)]; v=300; f=ImageFont.truetype(F,v); W=int(f.getlength(t))+260; a=Image.new('RGBA',(W,560)); x=110
    maska=Image.new('L',a.size); lica=Image.new('RGBA',a.size)
    for i,c in enumerate(t):
        L=Image.new('RGBA',(520,560)); q=ImageDraw.Draw(L); q.text((150,390),c,font=f,fill=R[i%len(R)]+(255,),anchor='ls'); g=Image.new('L',L.size); ImageDraw.Draw(g).text((150,390),c,font=f,fill=255,anchor='ls',stroke_width=20,stroke_fill=255)
        y=np.mgrid[0:560,0:520][0]; z=np.asarray(L).astype(float); z[...,:3]*=np.clip(1.18-.42*(y-170)/240,.7,1.2)[...,None]; L=Image.fromarray(z.clip(0,255).astype('uint8')); u=[-7,5,-4,6,-5,4,-6,8,-5,7][i%10]; dy=[0,14,-8,10,-6,8,-4,0,-14,6][i%10]
        L=L.rotate(u,Image.BICUBIC,center=(220,290)); g=g.rotate(u,Image.BICUBIC,center=(220,290)); p=(int(x)-150,dy); lm=Image.new('L',a.size); lm.paste(g,p); maska=Image.fromarray(np.maximum(np.asarray(maska),np.asarray(lm))); lica.paste(L,p,L); x+=f.getlength(c)+3
    s=maska.filter(ImageFilter.GaussianBlur(7)); sen=Image.new('RGBA',a.size,(20,20,60,0)); sen.putalpha(Image.fromarray((np.roll(np.roll(np.asarray(s),20,0),16,1)*.6).astype('uint8'))); a.alpha_composite(sen); ru=maska.filter(ImageFilter.MaxFilter(9)); a.paste((30,20,70,255),(0,0),ru); a.paste((255,255,255,255),(0,0),maska); a.alpha_composite(lica); a=a.rotate(nagib,Image.BICUBIC,expand=True); a=a.crop(a.getbbox())
    return a.resize((w,round(a.height*w/a.width)),Image.LANCZOS)
def kl(a,b,x,y,d): a.alpha_composite(K[b].resize((d,d),Image.LANCZOS),(int(x),int(y)))
def pod(a,t,x,y,v,boja=(70,16,130)):
    f=ImageFont.truetype(F,v); d=ImageDraw.Draw(a); d.text((x,y),t,font=f,fill=boja,anchor='mm',stroke_width=max(2,v//11),stroke_fill=(255,255,255))
if __name__=='__main__':
    for n in (16,24,32,48,64,128,256,512): ikona(n).save(f'{OM}/ikona_{n}.png',optimize=True)
    ikona(64).save(D+'/nova/ikona.png')
    a=podloga(600,900); n=natpis(560); a.alpha_composite(n,(20,60)); pod(a,'upotrebi klikere!',300,330,50); kl(a,'R',60,400,280); kl(a,'G',310,470,220); kl(a,'B',130,650,210); kl(a,'Y',330,680,170); kl(a,'M',30,660,120); a.convert('RGB').save(OM+'/omot.png',optimize=True)
    for ime,w,h in ('zaglavlje',920,430),('baner',1920,620): a=podloga(w,h); n=natpis(int(h*1.2)); a.alpha_composite(n,(int(w*.04),int(h*.14))); pod(a,'upotrebi klikere!',int(w*.04+h*.6),int(h*.84),h//9); s=h/430; X=w-int(400*s); [kl(a,b,X+x*s,y*s,int(d*s)) for b,x,y,d in (('R',0,70,190),('G',170,30,150),('Y',290,130,110),('B',140,190,190),('M',20,250,130))]; a.convert('RGB').save(f'{OM}/{ime}.png',optimize=True)
