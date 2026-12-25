#!/usr/bin/env python3
"""Crta sve nove delove interfejsa u duhu originala: uzad, listove papira, cetkicu ispod naslova, dugmad, cifre i table.
Nista odavde nije iseceno iz originala.   stil.py IZLAZ_IMG"""
import sys,os,subprocess as sp
import numpy as np
from PIL import Image,ImageDraw,ImageFont
from scipy.ndimage import gaussian_filter,distance_transform_edt
O=sys.argv[1]; T=os.path.dirname(os.path.abspath(__file__)); PI=T+'/../pismo/'
meko=lambda m,k:gaussian_filter(np.asarray(m,np.float32),k)
def snimi(n,a): Image.fromarray(np.asarray(a).clip(0,255).round().astype(np.uint8)).save(f'{O}/{n}.png',optimize=True)
def poligon(w,h,t,n=3):
    im=Image.new('L',(w*n,h*n)); ImageDraw.Draw(im).polygon([(x*n,y*n) for x,y in t],fill=255); return np.asarray(im.resize((w,h),Image.LANCZOS))/255.
def slozi(w,h,slojevi):
    """slojevi (maska, boja) odozdo nagore -> slika sa providnoscu"""
    C=np.zeros((h,w,3)); A=np.zeros((h,w))
    for m,b in slojevi:
        m=np.clip(m,0,1); n=m+A*(1-m); C=(np.asarray(b,np.float32)*m[...,None]+C*(A*(1-m))[...,None])/np.maximum(n,1e-6)[...,None]; A=n
    return np.dstack([C,A*255])
def reljef(m,visina,sir):
    """osvetljenost -1..1 ispupcenog oblika, svetlo gore levo"""
    d=np.minimum(distance_transform_edt(m>.5),sir)/sir; v=meko(np.sqrt(np.maximum(1-(1-d)**2,0)),1.3)*visina; gy,gx=np.gradient(v); return (gx+gy)/np.sqrt(1+gx**2+gy**2)
def senka(m,dx,dy,k,j):
    s=np.zeros_like(m); s[dy:,dx:]=m[:m.shape[0]-dy,:m.shape[1]-dx]; return meko(s,k)*j
def mrlja(w,h,rub,talas,seme,kapi=()):
    """nepravilan list: zaobljen pravougaonik cija ivica blago talasa, sa po kojom kapi na uglovima"""
    r=np.random.default_rng(seme); x0,y0,x1,y1=rub,rub,w-rub,h-rub; R=min(w,h)*.10; t=[]
    for cx,cy,a in((x1-R,y0+R,-90),(x1-R,y1-R,0),(x0+R,y1-R,90),(x0+R,y0+R,180)):
        t+=[(cx+R*np.cos(np.radians(a+u)),cy+R*np.sin(np.radians(a+u))) for u in range(0,91,6)]
    P=[]
    for (a,b),(c,d) in zip(t,t[1:]+t[:1]):
        n=max(1,int(np.hypot(c-a,d-b)/6)); P+=[(a+(c-a)*i/n,b+(d-b)*i/n) for i in range(n)]
    P=np.array(P); N=len(P); u=np.arange(N)/N*2*np.pi; f=sum(r.uniform(.4,1)*np.sin(k*u+r.uniform(0,6.28))/(k**.45) for k in (5,8,13,19,27)); f=np.clip(f,-1.6,1.1)*talas
    g=np.roll(P,-3,0)-np.roll(P,3,0); g/=np.hypot(*g.T)[:,None]; P=P+np.stack([g[:,1],-g[:,0]],1)*f[:,None]
    m=poligon(w,h,[tuple(p) for p in P])
    if kapi:
        im=Image.new('L',(w,h)); d=ImageDraw.Draw(im)
        for x,y,q in kapi: d.ellipse((x*w-q,y*h-q,x*w+q,y*h+q),fill=255)
        m=np.clip(meko(np.maximum(m,np.asarray(im)/255.),5)*6-2.5,0,1)
    return m
def list_(ime,w,h,seme):
    """beli list na narandzastoj podlozi, kao tabla petog nivoa"""
    w,h=w*3,h*3; nar=mrlja(w,h,26,6,seme); bel=mrlja(w,h,62,9,seme+1,[(.17,.5+.39*(h>600)+.32*(h<=600),30),(.85,.5+.385*(h>600)+.31*(h<=600),22),(.925,.17,20)]); bel=np.minimum(bel,1)
    l=reljef(nar,9,16); podl=np.array([255,174,64])*(1+.32*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*70
    lb=reljef(bel,5,12); beli=np.array([252,255,253])*(1+.26*np.minimum(lb,0))[...,None]
    snimi(ime,slozi(w,h,[(senka(nar,10,12,8,.5),(20,30,50)),(meko(nar>.4,1.6)*2.2,(46,18,60)),(nar,podl),(senka(bel,5,7,6,.42),(90,40,0)),(meko(bel>.4,1.3)*2.1,(72,52,40)),(bel,beli)]))
def zelena(w,h):
    """zelena tabla sa rezultatima: ram u boji televizora, polja kao u "Poslednjih 5 rezultata\""""
    w,h=w*3,h*3; ram=mrlja(w,h,14,2.5,31); un=mrlja(w,h,36,2.5,31); l=reljef(ram,10,11); z=np.array([255,240,0])*(1+.5*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*90
    y=np.linspace(0,1,h)[:,None,None]; pod=np.array([54,204,120])*(1-y)+np.array([42,186,108])*y; pod=np.broadcast_to(pod,(h,w,3))*(1-.34*meko(un*(1-np.clip(np.roll(np.roll(un,12,0),12,1),0,1)),7))[...,None]
    snimi('ST_ZELENA',slozi(w,h,[(senka(ram,9,11,8,.5),(20,30,50)),(meko(ram>.4,1.6)*2.2,(30,20,40)),(ram,z),(meko(un>.4,1.4)*2,(40,40,20)),(un,pod)]))
def polje(ime,b,w=300,h=60):
    m=np.zeros((h,w)); im=Image.new('L',(w*3,h*3)); ImageDraw.Draw(im).rounded_rectangle((8,8,w*3-9,h*3-9),42,fill=255); m=np.asarray(im.resize((w,h),Image.LANCZOS))/255.
    un=np.clip(distance_transform_edt(m>.5)-3,0,1); l=reljef(1-un,4,6); snimi(ime,slozi(w,h,[(m,(38,60,48)),(un,np.array(b)*(1-.0*l[...,None]))]))
def cetka():
    """zuti potez cetkicom ispod naslova, sa plavom senkom koja curi"""
    w,h=1200,186; r=np.random.default_rng(4); x=np.linspace(0,1,241)
    def potez(dy,st,s):
        q=np.random.default_rng(s); f=lambda a:sum(q.uniform(.4,1)*np.sin(2*np.pi*k*x+q.uniform(0,6))/k**.5 for k in(2,4,7,11,17))*a
        g=h/2-st+f(5)+dy; d=h/2+st*.92+f(6)+dy; e=np.clip(np.minimum(x,1-x)/.05,0,1)**.5; c=(g+d)/2; g=c+(g-c)*e; d=c+(d-c)*e
        X=36+(w-72)*x; return poligon(w,h,list(zip(X,g))+list(zip(X[::-1],d[::-1])))
    z=potez(-6,56,4); p=potez(16,58,9); l=reljef(z,6,14); snimi('ST_NASLOV',slozi(w,h,[(p,(176,190,255)),(meko(z>.4,1.2)*1.6,(214,190,20)),(z,np.array([255,238,30])*(1+.18*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*60)]))
def dugmad():
    """zaobljena plocica sa belom crtom iznutra, kao natpis "Bodovi x2" u petom nivou"""
    for ime,b in dict(ZEL=(138,222,190),PLA=(166,186,255),ZUT=(255,232,60),SIV=(208,208,220),CRV=(255,132,150),NAR=(255,178,76)).items():
        w,h=300,90; n=3; im=Image.new('L',(w*n,h*n)); d=ImageDraw.Draw(im); d.rounded_rectangle((6*n,5*n,(w-7)*n,(h-9)*n),38*n,fill=255); m=np.asarray(im.resize((w,h),Image.LANCZOS))/255.
        dt=distance_transform_edt(m>.5); un=np.clip(dt-3,0,1); crta=np.clip(1.9-abs(dt-9.5),0,1); l=reljef(m,8,20); b=np.array(b,float)
        snimi('MINI_D_'+ime,slozi(w,h,[(senka(m,4,5,3,.45),(20,30,40)),(m,b*.32),(un,b*(1+.42*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*55),(crta*.92,(255,255,255))]))
def uzad():
    """uze resetke: debelo, ljubicasto, sa zlatnim donjim rubom i senkom; ide preko krajeva kao na tabli prvog nivoa"""
    r=np.random.default_rng(11); W,H=1404,72
    for i in range(3):
        x=np.arange(W); f=r.uniform(0,6.28,4); y=33+sum(a*np.sin(2*np.pi*k*x/W+f[j]) for j,(k,a) in enumerate(((.8,3.2),(1.7,2.2),(3.4,1.1),(6,.6)))); de=7.6+.9*np.sin(x/47+f[0])+.5*np.sin(x/19+f[1])
        kraj=np.clip(np.minimum(x-8,W-9-x)/9.,0,1)**.5; de=de*kraj; yy=np.arange(H)[:,None]; D=(yy-y[None])/np.maximum(de,.01)[None]
        cev=lambda s,o:np.clip((1-abs((yy-y[None]-o)/np.maximum(de*s,.01)[None]))*de[None]*s,0,1)*(de[None]>.5)
        l=np.sqrt(np.clip(1-D**2,0,1)); sv=np.exp(-((D+.45)/.28)**2); b=np.array([150,0,128])*(.45+.62*l)[...,None]+np.array([120,40,110])*(sv*.75)[...,None]
        a=slozi(W,H,[(senka(cev(1.05,0),5,8,3.4,.42),(0,60,50)),(cev(1.22,2.6),(255,164,40)),(cev(1.0,-.6),b)]); snimi(f'MP_LH{i}',a)
        # uspravno uze nije obrnuto vodoravno: svetlo i dalje dolazi sleva
        snimi(f'MP_LV{i}',np.transpose(a,(1,0,2)))
def cifre():
    """debele kose cifre, ispupcene i sjajne, kao brojevi pitanja u kvizu"""
    f=ImageFont.truetype(PI+'ComicRelief-Bold.ttf',186)
    for ime,g,d in(('C',(246,60,250),(150,0,170)),('S',(255,244,90),(255,120,0))):
        for c in range(10):
            im=Image.new('L',(240,236)); ImageDraw.Draw(im).text((108,198),str(c),fill=255,font=f,anchor='ms',stroke_width=5); im=im.transform((240,236),Image.AFFINE,(1,.2,-28,0,1,0),Image.BICUBIC); m=np.asarray(im)/255.
            xs=np.where(m.max(0)>.5)[0]; s=(xs[0]+xs[-1])//2; m=np.pad(m,((0,0),(80,80)))[:,s+80-77:s+80+78]; w=155
            l=reljef(m,17,17); y=np.linspace(0,1,236)[:,None,None]; b=np.array(g)*(1-y)+np.array(d)*y; b=b*(1+.6*np.minimum(l,0))[...,None]+(np.maximum(l,0)**1.6)[...,None]*190
            snimi(f'MP_{ime}{c}',slozi(w,236,[(senka(m,8,10,6,.45),(0,50,50)),(np.clip(meko(m>.4,2.4)*3,0,1),(70,0,80) if ime=='C' else (110,40,0)),(m,b)]))
BOJE={'R':(240,30,44),'G':(40,196,66),'B':(50,120,250),'Y':(255,244,0),'M':(182,66,240)}
def ploce():
    """ram glavnog prozora u boji igraca. Oblik televizora: gore blago nagnut, desno se siri nadole pa skuplja, donja ivica izbocena"""
    # obris rama kao 120 poluprecnika oko sredine, izmeren da nova boja tacno prekrije zuti ram pozadine
    SPOLJA=[783, 782, 782, 784, 788, 793, 799, 806, 814, 823, 833, 841, 847, 836, 808, 780, 753, 729, 708, 688, 670, 656, 643, 631, 623, 615, 609, 605, 602, 600, 600, 602, 606, 610, 617, 625, 636, 648, 662, 679, 697, 718, 745, 773, 806, 844, 887, 935, 961, 936, 912, 892, 874, 859, 846, 835, 827, 820, 816, 814, 814, 815, 819, 825, 833, 843, 856, 871, 889, 911, 936, 964, 995, 953, 898, 851, 811, 777, 746, 720, 698, 679, 662, 648, 635, 625, 617, 611, 607, 604, 604, 603, 606, 610, 615, 623, 631, 642, 656, 671, 690, 710, 735, 763, 795, 831, 874, 921, 954, 922, 899, 877, 858, 842, 828, 816, 806, 797, 791, 787]
    UNUTRA=[758, 756, 756, 758, 762, 766, 772, 780, 788, 797, 806, 815, 821, 811, 783, 757, 731, 708, 686, 667, 650, 636, 623, 613, 604, 596, 590, 586, 583, 583, 583, 585, 587, 592, 598, 607, 616, 628, 641, 657, 675, 696, 721, 749, 780, 817, 859, 906, 929, 905, 883, 864, 846, 831, 819, 809, 800, 794, 789, 787, 787, 789, 793, 799, 807, 817, 830, 844, 861, 883, 906, 934, 964, 925, 871, 826, 787, 754, 724, 700, 678, 659, 643, 629, 617, 608, 599, 593, 589, 587, 585, 586, 587, 591, 597, 604, 613, 623, 636, 651, 669, 689, 713, 740, 771, 806, 847, 893, 915, 891, 868, 847, 830, 813, 799, 788, 778, 770, 764, 760]
    w,h=1644,1236; ug=np.arange(120)*2*np.pi/120; ost=lambda m:np.clip(meko(m>.5,1),0,1)
    obris=lambda R,d:poligon(w,h,[(w/2+(q+d)*np.cos(f),h/2+(q+d)*np.sin(f)) for q,f in zip(R,ug)])
    ram=ost(obris(SPOLJA,2)); un=ost(obris(UNUTRA,0)); l=reljef(np.where(un>.5,0,ram),13,13)
    uz=un*(1-np.clip(np.roll(np.roll(un,22,0),18,1),0,1)); pod=np.array([176,255,234])*(1-.5*meko(uz,11))[...,None]
    for c,b in BOJE.items():
        z=np.array(b,float)*(1+.62*np.minimum(l,0))[...,None]+(np.maximum(l,0)**1.3)[...,None]*120
        snimi('MP_PLOCA_'+c,slozi(w,h,[(np.clip(meko(ram>.4,2.2)*2.4,0,1),(26,14,30)),(ram,z),(np.clip(meko(un>.4,1.8)*2.4,0,1),(24,30,30)),(un,pod)]))
def okrugla():
    """znak na lavanda dugmetu, za mini igre i podesavanja; mirno stanje je bledo, a pod misem zuto"""
    n=6; W,H=132,138
    def znak(v):
        im=Image.new('L',(W*n,H*n)); d=ImageDraw.Draw(im); cx,cy=66,69
        if v=='mini':
            for r in range(3):
                for c in range(3):
                    if (r,c)!=(0,2): x,y=cx-29+20*c,cy-29+20*r; d.rounded_rectangle((x*n,y*n,(x+17)*n,(y+17)*n),4*n,fill=255)
        else:
            for i in range(8):
                a=i*np.pi/4; c,z=np.cos(a),np.sin(a); d.polygon([((cx+u*c-q*z)*n,(cy+u*z+q*c)*n) for u,q in((18,-9),(35,-6),(35,6),(18,9))],fill=255)
            d.ellipse(((cx-25)*n,(cy-25)*n,(cx+25)*n,(cy+25)*n),fill=255); d.ellipse(((cx-10)*n,(cy-10)*n,(cx+10)*n,(cy+10)*n),fill=0)
        return np.asarray(im.resize((W,H),Image.LANCZOS))/255.
    im=Image.new('L',(W*n,H*n)); ImageDraw.Draw(im).ellipse((6*n,8*n,(W-7)*n,(H-7)*n),fill=255); k=np.asarray(im.resize((W,H),Image.LANCZOS))/255.; l=reljef(k,10,14); lav=np.array([176,180,250])*(1+.5*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*60
    osn=[(np.clip(meko(k>.4,1.6)*2.2,0,1),(70,20,130)),(k,lav)]
    for ime,v in(('MINI','mini'),('PRIKAZ','podesi')):
        z=znak(v); lz=reljef(z,7,8); crno=np.clip(meko(z>.4,1.5)*2.4,0,1)
        snimi('UI_DUGME'+ime,slozi(W,H,osn+[(crno*.55,(60,60,120)),(z,np.array([176,166,96])*(1+.4*lz[...,None]))]))
        for i,(se,j) in enumerate(((7,.55),(2,.4))): a=slozi(W,H,osn+[(senka(z,se,se,1.6,j),(50,50,130)),(crno,(20,20,10)),(z,np.array([255,246,0])*(1+.55*np.minimum(lz,0))[...,None]+np.maximum(lz,0)[...,None]*120)]); snimi(f'UI_ICO{ime}{i+1}',a[18:120,15:117])
if __name__=='__main__':
    list_('ST_LIST_V',326,300,3); list_('ST_LIST_S',310,140,12); zelena(326,300); polje('ST_POLJE_B',(250,255,252)); polje('ST_POLJE_Z',(255,250,130)); polje('ST_POLJE_R',(255,206,60))
    cetka(); dugmad(); uzad(); cifre(); ploce(); okrugla(); print(len(os.listdir(O)))
