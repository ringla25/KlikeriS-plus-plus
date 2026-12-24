#!/usr/bin/env python3
"""Slaze scene iz testa scene_za_pregled u listove slika. pregled.py SCENE IZLAZ_DIR [prikaz]"""
import sys,os,re,ast,functools
from PIL import Image,ImageDraw,ImageFont
D=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../data/img/'); K=1.0
slika=functools.lru_cache(60)(lambda n:Image.open(f'{D}{n}.png').convert('RGBA'))
font=functools.lru_cache(60)(lambda v:ImageFont.truetype('/usr/share/fonts/liberation/LiberationSans-Regular.ttf',max(6,v)) if os.path.exists('/usr/share/fonts/liberation/LiberationSans-Regular.ttf') else ImageFont.load_default(max(6,v)))
def crtaj(L,w,h):
    a=Image.new('RGBA',(round(w*K),round(h*K)))
    for l in L:
        v,r=l.split('(',1); r=ast.literal_eval('('+r.replace('false','False').replace('true','True').rstrip(')')+(',)' if ',' not in r else ')'))
        if v=='Slika':
            n,x,y,W,H,d=r; s=slika(n); s=s.crop((d[0]*s.width,d[1]*s.height,d[2]*s.width,d[3]*s.height))
            if W<0: W,H=s.width/3,s.height/3
            s=s.resize((max(1,round(W*K)),max(1,round(H*K)))); a.alpha_composite(s,(max(0,round(x*K)),max(0,round(y*K)))) if x>-1 and y>-1 else None
        elif v in('Boja','Snimak'):
            c,x,y,W,H=r if v=='Boja' else ((60,60,110),*r); ImageDraw.Draw(a).rectangle((x*K,y*K,(x+W)*K,(y+H)*K),fill=tuple(c)+(255,))
        elif v=='Tekst':
            t,x,y,H,c,_,W=r; f=font(round(H*K*.8)); x+=(W-f.getlength(t)/K)/2 if W>0 else 0; ImageDraw.Draw(a).text((x*K,y*K),t,fill=tuple(c),font=f)
    return a.convert('RGB')
if __name__=='__main__':
    os.makedirs(sys.argv[2],exist_ok=True); G={}
    for b in open(sys.argv[1]).read().split('# ')[1:]:
        z,*L=b.strip().split('\n'); k,p,pl=z.split(' ',2); w,h=ast.literal_eval(pl); G.setdefault(p,[]).append((k,crtaj(L,w,h)))
    for p,S in G.items():
        for n in range(0,len(S),9):
            T=S[n:n+9]; w,h=T[0][1].size; w,h=w*600//w,h*600//w; a=Image.new('RGB',(3*w,3*(h+14)),'black')
            for i,(k,s) in enumerate(T): x,y=i%3*w,i//3*(h+14); a.paste(s.resize((w,h)),(x,y+14)); ImageDraw.Draw(a).text((x+4,y+1),k,fill='white')
            a.save(f'{sys.argv[2]}/{p}-{n//9+1}.png')
    print({p:len(S) for p,S in G.items()})
