#!/usr/bin/env python3
"""Slike instalera, crtane od nule po ugledu na instalaciju iz 2002: crna podloga, zuti listovi, zelena strelica i krug.
instaler_slike.py KLIKERI_DIR IZLAZ_IMG"""
import sys,os
import numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image,ImageDraw,ImageFont
from scipy.ndimage import gaussian_filter as G
T=os.path.dirname(os.path.abspath(__file__)); KD,O=sys.argv[1:3]; P=T+'/../pismo/'; K=3
SLAB,SIR,MARK,RUKA=P+'Bevan-Regular.ttf',P+'KronaOne-Regular.ttf',P+'PermanentMarker-Regular.ttf',P+'Boogaloo-Regular.ttf'
DV,DB='/usr/share/fonts/TTF/DejaVuSans.ttf','/usr/share/fonts/TTF/DejaVuSans-Bold.ttf'
F=lambda f,v:ImageFont.truetype(f,round(v*K))
ZUTA,ZEL,LJ=(255,248,72),(92,255,142),(124,0,150)
class Slika:
    def __init__(s,w,h): s.w,s.h=w*K,h*K; s.a=np.zeros((s.h,s.w,3))
    def maska(s,crtaj):
        m=Image.new('L',(s.w*2,s.h*2)); crtaj(ImageDraw.Draw(m)); return np.asarray(m.resize((s.w,s.h),Image.LANCZOS),float)/255
    def spoj(s,*obl):
        """unija: ('r',x0,y0,x1,y1,rad) ('o',x,y,r) ('p',[tacke]); uglovi se zaoble zamucenjem"""
        def c(d):
            k=2*K
            for o in obl:
                if o[0]=='r': d.rounded_rectangle([v*k for v in o[1:5]],o[5]*k,fill=255)
                if o[0]=='o': x,y,r=[v*k for v in o[1:]]; d.ellipse((x-r,y-r,x+r,y+r),fill=255)
                if o[0]=='p': d.polygon([(x*k,y*k) for x,y in o[1]],fill=255)
        return s.maska(c)
    def oblik(s,m,boja,deb=4.5,jac=1.0,omeksaj=0):
        """ispupcena ploca: svetla gore levo, tamna dole desno"""
        if omeksaj: m=np.clip((G(m,omeksaj*K)-.5)*4*K+.5,0,1)
        d=deb*K; g=G(m,d*.42,mode='nearest'); n=round(d*.5); q=np.pad(g,n,'edge'); l=(q[2*n:,2*n:]-q[:-2*n,:-2*n])*jac
        b=np.asarray(boja,float); b=b if b.ndim==3 else np.ones_like(s.a)*b
        z=b*(1+.95*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*150; s.a=s.a*(1-m[...,None])+z.clip(0,255)*m[...,None]; return m
    def boji(s,m,boja): s.a=s.a*(1-m[...,None])+np.array(boja,float)*m[...,None]
    def tekst(s,x,y,t,f,boja,sidro='ls',iv=0,ibo=(0,0,0),razmak=0,sen=None):
        im=Image.fromarray(s.a.clip(0,255).astype('uint8')); d=ImageDraw.Draw(im)
        def red(dx,dy,b,i,ib):
            X=x*K+dx
            if razmak:
                w=sum(d.textlength(c,font=f)+razmak*K for c in t)-razmak*K; X-={'l':0,'m':w/2,'r':w}[sidro[0]]
                for c in t: d.text((X,y*K+dy),c,font=f,fill=b,anchor='ls',stroke_width=i,stroke_fill=ib); X+=d.textlength(c,font=f)+razmak*K
            else: d.text((X,y*K+dy),t,font=f,fill=b,anchor=sidro,stroke_width=i,stroke_fill=ib)
        if sen: red(sen*K,sen*K,ibo,round(iv*K),ibo)
        red(0,0,boja,round(iv*K),ibo); s.a=np.asarray(im,float)
    def pasus(s,x,y,L,v,boja=(0,0,0),raz=1.25,sidro='ls',f=DV):
        """**podebljano** unutar reda"""
        im=Image.fromarray(s.a.clip(0,255).astype('uint8')); d=ImageDraw.Draw(im)
        for i,r in enumerate(L):
            q=[(t,F(DB if k%2 else f,v)) for k,t in enumerate(r.split('**'))]; w=sum(d.textlength(t,font=g) for t,g in q); X=x*K-{'l':0,'m':w/2,'r':w}[sidro[0]]
            for t,g in q: d.text((X,(y+i*v*raz)*K),t,font=g,fill=boja,anchor='ls'); X+=d.textlength(t,font=g)
        s.a=np.asarray(im,float)
    def dugme(s,x,y,znak,pritisnuto=False,boja=(0,0,0)):
        """metalna kugla u sivom prelivu, x i y su sredina"""
        yy,xx=np.mgrid[0:s.h,0:s.w]/K; r=np.hypot(xx-x,yy-y); m=np.clip((16.4-r)*K,0,1); s.boji(m,(40,38,20)); m=np.clip((15.7-r)*K,0,1); t=np.clip(.5+((xx-x)*.8+(yy-y)*.6)/34,0,1); t=1-t if pritisnuto else t; g=(252-150*t**1.4)[...,None]*np.ones(3); s.a=s.a*(1-m[...,None])+g*m[...,None]
        k=1.0 if pritisnuto else 0
        if znak=='>': s.boji(s.spoj(('p',[(x-5.5+k,y-7.5+k),(x+7.5+k,y+k),(x-5.5+k,y+7.5+k)])),boja)
        if znak=='x':
            for u in (1,-1): s.boji(s.spoj(('p',[(x+a*.707-b*.707*u+k,y+a*.707*u+b*.707+k) for a,b in((-8,-2),(8,-2),(8,2),(-8,2))])),boja)
        if znak=='f':
            s.boji(s.spoj(('r',x-8+k,y-5+k,x+7+k,y+6+k,1.5),('r',x-7+k,y-7+k,x-1+k,y-2+k,1.5)),(50,40,10)); s.boji(s.spoj(('p',[(x-6.6+k,y+4.6+k),(x-3.4+k,y-1.4+k),(x+6+k,y-1.4+k),(x+4+k,y+4.6+k)]),('p',[(x-6.6+k,y+3+k),(x-6.6+k,y-5.4+k),(x-2+k,y-5.4+k),(x-1+k,y-3.6+k),(x+5+k,y-3.6+k),(x+5+k,y-2.6+k),(x-4+k,y-2.6+k)])),(255,232,110))
        if znak=='t': s.boji(s.spoj(('r',x-5.6+k,y-9.4+k,x+5.6+k,y+9.4+k,2.2)),(20,20,20)); s.boji(s.spoj(('r',x-4+k,y-7+k,x+4+k,y+5.4+k,.6)),ZEL); s.boji(s.spoj(('o',x+k,y+7.4+k,1.1)),(230,230,230))
    def kliker(s,b,x,y,d): 
        k=Image.open(f'{KD}/KLIK_{b}.png').convert('RGBA').resize((round(d*K),)*2,Image.LANCZOS); im=Image.fromarray(s.a.clip(0,255).astype('uint8')); im.paste(k,(round((x-d/2)*K),round((y-d/2)*K)),k); s.a=np.asarray(im,float)
    def snimi(s,ime): Image.fromarray(s.a.clip(0,255).round().astype('uint8')).save(f'{O}/INST_{ime}.png',optimize=True)
def logo(s,x,y,k=1.0):
    """ljubicasti oblak: UPOTREBI, pa KLIKERI, plocica S i ++"""
    q=lambda *o:[(a[0],*[(v*k+(x if i%2==0 else y)) if i<4 else v*k for i,v in enumerate(a[1:])]) for a in o]
    c=lambda a,b,r:('o',x+a*k,y+b*k,r*k)
    s.oblik(s.spoj(*q(('r',35,0,262,50,13),('r',0,29,318,69,20)),c(46,14,13),c(20,50,20),c(300,49,20)),LJ,4*k,1.1,1.2*k)
    s.tekst(x+52*k,y+24*k,'UPOTREBI',F(MARK,19*k),(255,255,255),iv=.7*k,ibo=(50,0,70),razmak=1.6*k,sen=1*k)
    t,f='KLIKERI',F(SIR,34*k); s.tekst(x+15*k,y+61*k,t,f,(255,236,60),iv=2.0*k,ibo=(20,10,30),razmak=.6*k,sen=1.3*k); s.tekst(x+15*k,y+61*k,t,f,(255,240,80),razmak=.6*k,iv=.0)
    s.tekst(x+261*k,y+61*k,'++',F(SIR,34*k),(255,236,60),iv=2.0*k,ibo=(20,10,30),razmak=.2*k,sen=1.3*k)
    X,Y=x+233*k,y+27*k; r=np.radians(12); R=lambda a,b:(X+(a*np.cos(r)-b*np.sin(r))*k,Y+(a*np.sin(r)+b*np.cos(r))*k)
    for d,b,j in ((0,(28,24,70),1),(1.5,(84,96,250),1),(5,(20,20,60),.2),(6,(250,232,70),.3),(7.4,(84,96,250),.6)): s.oblik(s.spoj(('p',[R(-27+d,-24+d),R(27-d,-24+d),R(27-d,24-d),R(-27+d,24-d)])),b,3*k,j,max(3.2-d*.25,1.2)*k)
    im=Image.new('RGBA',(120*K,120*K)); ImageDraw.Draw(im).text((60*K,60*K),'S',font=F(SLAB,37*k),fill=(255,240,80),anchor='mm',stroke_width=round(1.8*k*K),stroke_fill=(20,16,50)); im=im.rotate(-12,Image.BICUBIC); p=Image.fromarray(s.a.clip(0,255).astype('uint8')); p.paste(im,(round((X-60)*K),round((Y-60)*K)),im); s.a=np.asarray(p,float)
def natpis(s,x,y,t): s.tekst(x,y,t,F(MARK,13.6),(0,0,0),razmak=.9,sidro='ms')
def pocetak():
    s=Slika(800,600)
    s.oblik(s.spoj(('r',397,37,742,255,32),('o',510,257,25),('o',637,257,25)),ZUTA,4.5,1,2.2)
    tip=[(302,17),(424,86),(310,134),(306,122),(60,122),(60,41),(296,41)]; s.boji(s.spoj(('p',[(300,6),(433,86),(306,144),(392,86)])),(0,0,0))
    s.oblik(s.spoj(('p',tip),('o',68,48,18),('o',66,110,17.5),('o',303,27,10),('o',312,125,10)),ZEL,5,1,2.4)
    x=72
    for i,c in enumerate('INSTALACIJA'): f=F(SLAB,33.5); s.tekst(x,(88 if i in(5,6) else 101),c,f,(255,255,255),iv=1.1,ibo=(30,10,30),sen=1.1); x+=f.getlength(c)/K+1.6
    logo(s,53,141)
    yy,xx=np.mgrid[0:s.h,0:s.w]/K; t=np.clip(((xx-60)*.8+(yy-240)*.62)/360,0,1)[...,None]; gr=np.array([56,190,130])*(1-t)+np.array([255,250,150])*t
    krug=np.clip((168-np.hypot(xx-212.5,yy-404))*K,0,1); rez=1-s.spoj(('r',30,270,400,280,0),('r',208,270,216,452,0),('r',30,362,400,370,0),('r',30,452,400,461,0),('o',210.5,365.5,14.5),('r',94,475,326,600,30)); s.oblik(krug*rez,gr,3,.8)
    t2=np.clip(((xx-102)*.9+(yy-483)*.3)/190,0,1)[...,None]; s.oblik(s.spoj(('r',102,483,318,568,28)),np.array([255,250,150])*(1-t2)+np.array([56,190,130])*t2,3,.8)
    s.tekst(210,261,'MOŽE DA RADI',F(DB,11.6),(255,255,255),'ms',iv=.35,ibo=(20,90,60))
    s.pasus(200,309,['na PC računarima:','64-bitnim, sa bar','2 GB RAM-a'],11.3,raz=1.46,sidro='rs'); s.pasus(223,306,['na Windowsu 10 i 11','i na svakom novijem','Linuxu, 64-bitnom'],11.3,raz=1.33)
    s.pasus(199,391,['sa rezolucijom','800x600 i višom,','najlepše na širokom','ekranu'],11.3,raz=1.42,sidro='rs'); s.pasus(223,391,['kada pri ruci imaš','originalni CD ili','.iso sliku igre','KlikeriS'],11.3,raz=1.42)
    s.pasus(210,515,['OVA VERZIJA JE SAMO','ZA ONE KOJI VEĆ IMAJU','ORIGINALNE KLIKERE!'],11.3,(20,10,70),1.46,'ms')
    s.pasus(433,76,['Procedura instalacije programa traje manje','od minuta. Ona prepisuje originalnu igru sa','tvog diska na odabranu lokaciju (oko **360 MB**)','i postavlja prečice u meni i na desktop.','Zato je potreban **originalni CD** igre KlikeriS','ili njegova **.iso** slika. Korišćenje programa','posle ne zahteva prisustvo CD-a.'],11.3,raz=1.46)
    natpis(s,511,236,'NASTAVAK'); natpis(s,637,236,'PREKID'); s.dugme(510,257,'>'); s.dugme(637,257,'x'); s.snimi('POCETAK')
def list_(h,dug):
    s=Slika(363,h); s.oblik(s.spoj(('r',8,-60,353,40,28)),ZUTA,4.5,1); s.boji(s.spoj(('r',5,13,356,h,32)),(0,0,0))
    s.oblik(s.spoj(('r',8,16,353,dug-1,32),*[('o',x,dug,25) for x in ((121,248) if dug<h-40 or h<310 or dug else ())]),ZUTA,4.5,1,2.0); return s
def polje(s,x,y,w,h): s.boji(s.spoj(('r',x-1.4,y-2.2,x+w,y+h,0)),(20,18,6)); s.boji(s.spoj(('r',x,y,x+w+1,y+h+1,0)),(255,255,255))
def folder():
    s=list_(297,257); s.tekst(50,45,'Gde instaliraš program?',F(DV,15),(235,0,0)); s.pasus(32,71,['Povedi računa o tome da je za instalaciju','neophodno **360 MB** slobodnog prostora','na hard disku!'],12.2,raz=1.36); polje(s,42,122,281,25); natpis(s,187,168,'PUTANJA'); natpis(s,122,236,'NASTAVAK'); natpis(s,248,236,'PREKID')
    s.dugme(186,188,'f'); s.dugme(121,257,'>'); s.dugme(248,257,'x'); s.snimi('FOLDER')
def disk(moze):
    s=list_(363,327); s.tekst(56,43,'Tvoj originalni CD ili .iso',F(RUKA,18),(235,0,0)); polje(s,57,53,190,24); natpis(s,292,41,'PUTANJA'); f=F(RUKA,16.5)
    for i,t in enumerate(['Klikere mogu da dobiju samo oni koji ih već imaju!','Ubaci originalni CD igre KlikeriS u računar i sačekaj','da ga pronađem, ili izaberi njegovu .iso sliku. Može','i folder u koji je CD iskopiran.']): s.tekst(38,128+16.6*i,t,f,(0,0,0))
    for i,t in enumerate(['Nemoj da ubacuješ: CD sa muzikom, sestrine crtaće,','disk iz druge igre, ni onaj što si kupio na buvljaku za','150 dinara !!! Tako znamo da nisi pirat, nego moder.']): s.tekst(38,200+16.6*i,t,f,(0,120,20))
    natpis(s,122,306,'NASTAVAK'); natpis(s,248,306,'PREKID'); s.dugme(292,62,'f'); s.dugme(121,327,'>',boja=(0,0,0) if moze else (200,190,190)); s.dugme(248,327,'x'); s.snimi('DISK_MOZE' if moze else 'DISK')
def izdanje(r):
    s=list_(363,327); s.tekst(50,45,'Kakve klikere hoćeš?',F(DV,15),(235,0,0))
    for i,(n,L) in enumerate((('Puna verzija',['Sve iz originala i još: nova pitanja,','slagalice i zadaci, igra u društvu,','mini igre, liste najboljih i muzika.']),('Originalni remake',['Samo pitanja i igre iz 2002. Ostaju','široki ekran, oštrija slika, podešavanja','i ostale sitnice koje olakšavaju igru.']))):
        y=60+114*i; da=i==r; m=s.spoj(('r',28,y,333,y+104,20)); s.oblik(m,(120,235,150) if da else (255,252,170),3,.9); s.kliker('R' if da else 'T',55,y+24,33); s.tekst(80,y+31,n,F(RUKA,23),(200,0,30) if da else (60,40,60)); s.pasus(44,y+55,L,11.4,raz=1.42)
    natpis(s,122,306,'INSTALACIJA'); natpis(s,248,306,'PREKID'); s.dugme(121,327,'>',boja=(235,0,0)); s.dugme(248,327,'x'); s.snimi('IZDANJE'+('_ORIG' if r else ''))
def radi():
    s=Slika(363,363); s.oblik(s.spoj(('r',8,-60,353,40,28)),ZUTA,4.5,1); s.boji(s.spoj(('r',5,13,356,363,32)),(0,0,0)); s.oblik(s.spoj(('r',8,16,353,334,32)),ZUTA,4.5,1); s.oblik(1-s.spoj(('r',60,59,300,257,36)),s.a.copy(),3,.7); s.boji(s.spoj(('r',60,59,300,257,36)),(0,0,0))
    s.tekst(181,43,'Instalacija programa je u toku ...',F(DV,12.4),(0,0,0),'ms'); s.tekst(181,299,'Biće gotova brzo - malo strpljenja!',F(DV,12.4),(0,0,0),'ms'); s.snimi('RADI')
def kraj():
    s=list_(363,337); [s.kliker(b,181+(i-2)*50,51,40) for i,b in enumerate('RGBYM')]; s.tekst(181,102,'Program je uspešno instaliran !',F(DV,15.4),(235,0,0),'ms'); s.pasus(60,124,['Klikeri su spremni. Možeš odmah','da kreneš, ili da izađeš iz programa.'],12.4,raz=1.36); s.tekst(62,170,'Pokretanje programa:',F(DV,12.4),(0,0,0))
    s.boji(s.spoj(('r',50,179,312,210,15)),(40,70,40)); s.boji(s.spoj(('r',50,179,311,209,15)),(134,228,140)); s.tekst(38,240,'Igra i za tvoj Android telefon:',F(DV,12.4),(0,0,0)); polje(s,38,249,200,24); natpis(s,292,238,'TELEFON'); s.dugme(292,259,'t')
    natpis(s,122,316,'KRENI'); natpis(s,248,316,'IZLAZAK'); s.dugme(121,337,'>'); s.dugme(248,337,'x'); s.snimi('KRAJ')
def poruka(ime,L,dole):
    s=Slika(451,135); s.boji(s.spoj(('r',0,0,451,135,0)),(255,250,60)); s.boji(s.spoj(('r',1.4,1.4,449.6,133.6,0)),(0,0,0))
    s.oblik(s.spoj(('r',14,8,436,125,10),('o',17,15,12),('o',428,20,16),('o',18,112,14),('o',430,112,16),('o',90,122,10),('o',300,124,9)),(14,220,112),5,1,2.2); logo(s,10,38,.66)
    for i,(t,v) in enumerate(L): s.tekst(335,42+i*(v*1.12),t,F(RUKA,v),(255,255,255),'ms',iv=1.2,ibo=(20,60,40),sen=1.4)
    if dole: s.tekst(225,118,dole,F(RUKA,14.5),(0,0,0),'ms')
    s.snimi(ime)
def pritisnuta():
    for n,z,b in ('NAST','>',(0,0,0)),('PREK','x',(0,0,0)),('PUT','f',(0,0,0)),('TEL','t',(0,0,0)): s=Slika(33,33); s.a[:]=ZUTA; s.dugme(16.5,16.5,z,True,b); s.snimi('D_'+n)
def radi_posao(p): p[0](*p[1:])
if __name__=='__main__':
    L=[(pocetak,),(folder,),(disk,0),(disk,1),(izdanje,0),(izdanje,1),(radi,),(kraj,),(poruka,'CD',[('A GDE TI JE',31),('CD ?!',40)],'CD je potreban samo za instalaciju !'),(poruka,'NIJE',[('OVO NIJE',28),('ORIGINALNI',28),('CD ?!',28)],'Možeš koristiti samo originalno izdanje!'),(poruka,'GRESKA',[],None),(pritisnuta,)]
    with ProcessPoolExecutor(5) as p: list(p.map(radi_posao,L))
