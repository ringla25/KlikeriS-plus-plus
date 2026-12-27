#!/usr/bin/env python3
"""Slaze scene iz testa scene_za_pregled u listove slika. pregled.py SCENE IZLAZ_DIR [prikaz]"""
import sys,os,re,ast,functools
from PIL import Image,ImageDraw,ImageFont
K=1.0; T=os.path.dirname(os.path.abspath(__file__)); D=os.environ.get('KLIKERI_PODACI') or T+'/../data'
def recepti():
    R={}; sad=None
    for l in open(D+'/nova/recepti.txt'):
        p=l.split()
        if l[0]==' ': R[sad][3].append((p[0],[float(x) for x in p[1:]]))
        elif l[0]!='#' and p: sad=p[0]; R[sad]=(int(p[1]),int(p[2]),'maska' in p,[])
    return R
def original(n):
    f,i=n.split('_',1) if '_' in n else ('',n); p=f'{D}/disk/SLIKE/{f}/{i}.BMP'
    # slike iz samog programa cita samo igra; za pregled sluzi licna kopija
    if os.path.exists(p): return Image.open(p).convert('RGBA')
    f=next(f for f in (f'{T}/../data/img_org/{n}.png',f'{T}/../data/img_ai/{n}.png',f'{T}/../data/img/{n}.png') if os.path.exists(f)); a=Image.open(f).convert('RGBA')
    # recepti racunaju u velicini iz 2002, a AI slike su trostruko vece
    return a if 'img_org' in f else a.resize((round(a.width/3),round(a.height/3)),Image.LANCZOS)
def par(n):
    # isto sto i disk::par: crtez bez podloge iz dve slike sa razlicitom podlogom
    import numpy as np
    v,_,s=n.partition('_')
    if n=='MREZA': a,b='OKRUZ_SLAKLI1','OKRUZ_SLAKLI4'
    elif v=='KLIK' and len(s)==1: a,b=f'OKRUZ_A{s}',f'OKRUZ_B{s}'
    elif v=='KRST': a,b=f'OKRUZ_KRSTA_{s}',f'OKRUZ_KRSTB_{s}'
    elif v=='CIF' and s[1:]!='0': a,b=f'OKRUZ_A{s[0]}PIT{s[1:]}',f'OKRUZ_B{s[0]}PIT{s[1:]}'
    else: return None
    def u(i):
        f=f'{D}/img_ai/{i}.png'; return np.array((Image.open(f) if os.path.exists(f) else original(i)).convert('RGB')).astype(float)
    a,b=u(a),u(b); h,w=a.shape[:2]; y,x=(int(h*85/390),int(w*115/518)) if n=='MREZA' else (0,0); P=a[y,x]; d=P-b[y,x]
    al=(1-((a-b)*d).sum(2)/(d*d).sum()).clip(0,1); al[al<.04]=0
    c=((a-(1-al)[...,None]*P)/np.maximum(al,1e-3)[...,None]).clip(0,255); return Image.fromarray(np.dstack([c,al*255]).astype('uint8'),'RGBA')
@functools.lru_cache(120)
def slika(n):
    n=n.split('@')[0]; R=recepti()
    if (p:=par(n)): return p
    if os.path.exists(f'{D}/img_ai/{n}.png'): return Image.open(f'{D}/img_ai/{n}.png').convert('RGBA')
    if os.path.exists(f'{D}/img/{n}.png'): return Image.open(f'{D}/img/{n}.png').convert('RGBA')
    if n in R:
        w,h,m,L=R[n]; a=Image.new('RGBA',(w,h))
        for i,(x,y,b,c,X,Y,B,C) in L: s=original(i).crop((int(x),int(y),int(x+b),int(y+c))).resize((round(B),round(C)),Image.BICUBIC); a.paste(s,(round(X),round(Y)))
        f=f'{D}/nova/img/{n}.png'
        if os.path.exists(f): a.alpha_composite(Image.open(f).convert('RGBA').resize((w,h)))
        if m: a.putalpha(Image.open(f'{D}/nova/img/{n}~M.png').convert('L').resize((w,h)))
        return a
    f=f'{D}/nova/img/{n}.png'; f=f if os.path.exists(f) else f[:-3]+'jpg'; return Image.open(f).convert('RGBA') if os.path.exists(f) else original(n)
PIS={'Ruka':(T+'/pismo/Boogaloo-Regular.ttf',1),'Strip':(T+'/pismo/ComicRelief-Bold.ttf',68/84),'Opt':(T+'/pismo/Belleza-Regular.ttf',80/84)}
font=functools.lru_cache(60)(lambda v:ImageFont.truetype('/usr/share/fonts/liberation/LiberationSans-Regular.ttf',max(6,v)) if os.path.exists('/usr/share/fonts/liberation/LiberationSans-Regular.ttf') else ImageFont.load_default(max(6,v)))
ruka=functools.lru_cache(90)(lambda p,v:ImageFont.truetype(PIS[p][0],max(4,round(v*PIS[p][1]))))
def crtaj(L,w,h):
    a=Image.new('RGBA',(round(w*K),round(h*K)))
    for l in L:
        v,r=l.split('(',1); r=ast.literal_eval('('+r.replace('false','False').replace('true','True').replace(', Ruka,',", 'Ruka',").replace(', Strip,',", 'Strip',").replace(', Opt,',", 'Opt',").replace(', Cifre,',", 'Cifre',").replace(', Obicno,',", 'Obicno',").rstrip(')')+(',)' if ',' not in r else ')'))
        if v=='Slika':
            n,x,y,W,H,d=r; s=slika(n); s=s.crop((d[0]*s.width,d[1]*s.height,d[2]*s.width,d[3]*s.height))
            if W<0: W,H=s.width/3,s.height/3
            s=s.resize((max(1,round(W*K)),max(1,round(H*K)))); X,Y=round(x*K),round(y*K); s=s.crop((max(0,-X),max(0,-Y),s.width,s.height)) if s.width>-X and s.height>-Y else None; a.alpha_composite(s,(max(0,X),max(0,Y))) if s and X<a.width and Y<a.height else None
        elif v in('Veo','Duh'): continue
        elif v in('Boja','Snimak'):
            c,x,y,W,H=r if v=='Boja' else ((60,60,110),*r); ImageDraw.Draw(a).rectangle((x*K,y*K,(x+W)*K,(y+H)*K),fill=tuple(c)+(255,))
        elif v=='Tekst':
            t,x,y,H,c,pi,W=r; f=font(round(H*K*.8)) if pi not in PIS else ruka(pi,round(H*K)); x+=(W-f.getlength(t)/K)/2 if W>0 else 0; D_=ImageDraw.Draw(a); [D_.line(((x+f.getlength(t[:i])/K-H*.03)*K,(y+H*.63)*K,(x+f.getlength(t[:i])/K+H*.17)*K,(y+H*.63)*K),fill=tuple(c),width=max(1,round(H*K*.07))) for i,q in enumerate(t) if q=='Đ' and pi=='Ruka']; D_.text((x*K,(y+(H if pi in PIS else 0))*K),t.replace('Đ','D') if pi=='Ruka' else t,fill=tuple(c),font=f,anchor='ls' if pi in PIS else 'la')
    return a.convert('RGB')
if __name__=='__main__':
    os.makedirs(sys.argv[2],exist_ok=True); G={}
    for b in open(sys.argv[1]).read().split('# ')[1:]:
        z,*L=b.strip().split('\n'); k,p,pl=z.split(' ',2); w,h=ast.literal_eval(pl); G.setdefault(p,[]).append((k,crtaj(L,w,h)))
    for p,S in G.items():
        for n in range(0,len(S),9):
            T=S[n:n+9]; w,h=T[0][1].size; z=int(os.environ.get("SIR","600")); w,h=z,h*z//w; a=Image.new('RGB',(3*w,3*(h+14)),'black')
            for i,(k,s) in enumerate(T): x,y=i%3*w,i//3*(h+14); a.paste(s.resize((w,h)),(x,y+14)); ImageDraw.Draw(a).text((x+4,y+1),k,fill='white')
            a.save(f'{sys.argv[2]}/{p}-{n//9+1}.png')
    print({p:len(S) for p,S in G.items()})
