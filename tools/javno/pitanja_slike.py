#!/usr/bin/env python3
"""Nova pitanja za javno izdanje: samo slova slobodnim pismima, providna, da stanu preko tabli sa originalnog diska.
upotreba: pitanja_slike.py STARE_SLIKE IZLAZ_DIR   (STARE_SLIKE = slike sa Vikimedije vec isecene na meru table)"""
import sys,os,io,shutil,subprocess
from PIL import Image,ImageDraw,ImageFont
T=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,T+'/../nova')
import pitanja as p
ULAZ,DIR=sys.argv[1:3]; OUT=DIR+'/img'; os.makedirs(OUT,exist_ok=True); PI=T+'/../pismo/'
RUKA,TEKST,USKO,OBLO=PI+'Boogaloo-Regular.ttf',PI+'Belleza-Regular.ttf',PI+'Antonio.ttf',PI+'ComicRelief-Bold.ttf'
_f={}
def pismo(f,v): return _f.setdefault((f,v),ImageFont.truetype(f,v))
def prazna(w,h,b=(0,0,0,0)): return Image.new('RGBA',(w,h),b)
def sir(f,v,t): return pismo(f,v).getlength(t)
def pisi(a,f,v,t,x,b,boja,maks=None,sidro='ls'):
    """tekst na osnovnoj liniji b; smanjuje se dok ne stane u maks"""
    
    for c in t:
        if c!=' ' and bytes(pismo(f,40).getmask(c))==bytes(pismo(f,40).getmask('\uffff')): raise SystemExit(f'nema slova {c!r} u {f}')
    while maks and sir(f,v,t)>maks: v-=1
    ImageDraw.Draw(a).text((x,b),t,font=pismo(f,v),fill=boja,anchor=sidro)
def snimi(n,a): a.save(f'{OUT}/{n}.png',optimize=True)
MAST={1:(152,0,119,255),4:(20,8,2,255)}; ZUTA={1:(255,255,60,150),4:(255,255,20,150)}
def ponuda(n,q,L,tac):
    w,h=(474,426) if n==1 else (477,417)
    for ime,re in ('O',0),('R',1):
        a=prazna(w,h); i='ABCD'.index(tac)
        if re: ImageDraw.Draw(a).rectangle((10,17+84*i,w,98+84*i),fill=ZUTA[n])
        v=70
        while max(sir(RUKA,v,t) for t in L)>300: v-=1
        for k,t in enumerate(L): pisi(a,RUKA,70,'abcd'[k]+')',26,82+84*k,MAST[n]); pisi(a,RUKA,v,t,95,82+84*k,MAST[n])
        snimi(f'N{n}_{ime}{q}',a)
def dopuna(n,q,rec,odg,napred):
    k=len(odg); kor=max(34,min(56,340//k)); w=int(max(sir(RUKA,78,rec)+60,kor*k+50,300)); w=min(w,470); h=201
    yr,yo=(172,80) if napred else (80,168)
    for ime in 'OR':
        a=prazna(w,h); pisi(a,RUKA,78,rec,30,yr,MAST[n],w-40); d=ImageDraw.Draw(a)
        for i in range(k): d.rounded_rectangle((28+kor*i,yo+8,28+kor*i+kor-9,yo+14),3,fill=MAST[n])
        if ime=='R':
            for i,c in enumerate(odg): pisi(a,RUKA,74,c,28+kor*i+(kor-9)/2,yo,MAST[n],kor+6,'ms')
        snimi(f'N{n}_{ime}{q}',a)
def upis(n,q,t):
    w=int(min(max(sir(RUKA,84,t)+74,150),600)); a=prazna(w,117); pisi(a,RUKA,84,t,34,88,MAST[n],w-50); snimi(f'N{n}_R{q}',a)
def tabla(v,x):
    a=prazna(801,639,(12,28,84,255)); B=(255,255,255,255); C=(255,60,40,255)
    if v=='T':
        (l1,d1),(l2,_)=[[z.strip() for z in r.split(' : ')] for r in x]
        for l,d,b in (l1,d1,230),(l2,'?',460): pisi(a,OBLO,74,l,370,b,B,330,'rs'); pisi(a,OBLO,74,':',400,b,B,None,'ms'); pisi(a,OBLO,74 if d!='?' else 100,d,430,b,B if d!='?' else C,340)
        pisi(a,OBLO,74,'=',400,345,B,None,'ms')
    if v in 'NUV':
        f=OBLO; k=70
        while sir(f,k,x)>710: k-=1
        X=400-sir(f,k,x)/2
        for z in x.replace('?','\n?\n').split('\n'): pisi(a,f,k,z,X,345,C if z=='?' else {'N':(133,253,125,255),'U':(150,248,40,255),'V':(255,214,30,255)}[v]); X+=sir(f,k,z)
    if v=='C':
        for i,r in enumerate(x):
            for c,X in zip(r.split(),(196,406,612)): pisi(a,OBLO,100,c,X,185+180*i,C if c=='?' else (90,250,250,255),None,'ms')
    if v in('O','H','H2'):
        c=(255,150,40,255) if v=='O' else (255,120,205,255)
        if v=='H':
            for t,b in zip(x,(213,351,489)): pisi(a,OBLO,92,t,400,b,c,None,'rs')
            for X in (420,500): ImageDraw.Draw(a).rounded_rectangle((X,352,X+62,360),4,fill=C)
        else:
            for t,b in zip(x,(215,352,489)): pisi(a,OBLO,92,t,400,b,c,690,'ms')
    if v=='fig': return figura(a,x)
    if v=='kocka':
        d=ImageDraw.Draw(a); d.polygon([(400,120),(600,215),(400,320),(200,215)],fill=(120,240,190)); d.polygon([(200,215),(400,320),(400,545),(200,430)],fill=(40,190,130)); d.polygon([(600,215),(400,320),(400,545),(600,430)],fill=(20,130,95))
    return a
def figura(a,v):
    """prostorni zadaci: nacrtani dvostruko veci pa umanjeni, da ivice budu glatke"""
    from math import sin,cos,radians as r
    b=Image.new('RGBA',(1602,1278),(0,0,0,0)); d=ImageDraw.Draw(b); BELA,ZUT,CRV=(255,255,255,255),(255,214,30,255),(255,60,40,255)
    crta=lambda *t,c=ZUT,w=13: (d.line(t,fill=c,width=w,joint='curve'),[d.ellipse((x-w/2,y-w/2,x+w/2,y+w/2),fill=c) for x,y in t])
    def kocke(H,k):
        X=801; n=len(H); Y=640+(max(map(max,H))*k-n*k)*.5
        for i in range(n):
            for j in range(n):
                for h in range(H[i][j]):
                    x=X+(j-i)*k*.87; y=Y+(i+j)*k*.5-h*k; P=lambda dx,dy:(x+dx*k*.87,y+dy*k)
                    for t,c in ([P(0,-1),P(1,-.5),P(0,0),P(-1,-.5)],(120,240,190)),([P(-1,-.5),P(0,0),P(0,1),P(-1,.5)],(40,190,130)),([P(1,-.5),P(0,0),P(0,1),P(1,.5)],(20,130,95)): d.polygon(t,fill=c); d.line(t+t[:1],fill=(8,40,50,255),width=6,joint='curve')
    def sat(m,ogl=False):
        d.ellipse((371,209,1231,1069),fill=(245,245,235,255),outline=ZUT,width=26); s=-1 if ogl else 1
        for i in range(60):
            u=r(i*6); q=330 if i%5==0 else 372; d.line([(801+q*sin(u),639-q*cos(u)),(801+392*sin(u),639-392*cos(u))],fill=(30,30,60,255),width=18 if i%5==0 else 6)
        for u,l,w in (r(m/2)*s,220,34),(r(m*6)*s,320,20): d.line([(801,639),(801+l*sin(u),639-l*cos(u))],fill=(30,30,60,255),width=w)
        d.ellipse((771,609,831,669),fill=CRV)
    if v=='trouglovi': A,L,D=(801,180),(330,1080),(1272,1080); m=lambda p,q,t:(p[0]+(q[0]-p[0])*t,p[1]+(q[1]-p[1])*t); crta(A,L,D,A); crta(A,(801,1080)); crta(m(A,L,.55),m(A,D,.55))
    if v=='zvezda': t=[(801+480*sin(r(144*i)),690-480*cos(r(144*i))) for i in range(6)]; crta(*t)
    if v=='kvadrati':
        for i in range(4): crta((396+270*i,234),(396+270*i,1044)); crta((396,234+270*i),(1206,234+270*i))
    if v=='gomila1': kocke([[3,2,1],[2,1,1],[1,1,0]],170)
    if v=='gomila2': kocke([[4,3,2],[3,2,1],[2,1,1]],150)
    if v=='ogledalo': sat(4*60,True)
    if v=='kazaljke': sat(3*60+30)
    if v=='kockica':
        k=430; x,y=801,640; P=lambda dx,dy:(x+dx*k*.87,y+dy*k)
        for t,c in ([P(0,-1),P(1,-.5),P(0,0),P(-1,-.5)],(255,255,255)),([P(-1,-.5),P(0,0),P(0,1),P(-1,.5)],(222,222,232)),([P(1,-.5),P(0,0),P(0,1),P(1,.5)],(186,186,204)): d.polygon(t,fill=c); d.line(t+t[:1],fill=(30,30,60,255),width=8,joint='curve')
        def tacka(o,e,f,u,w):
            c=(o[0]+e[0]*u+f[0]*w,o[1]+e[1]*u+f[1]*w); R=.09
            d.polygon([(c[0]+R*(e[0]*cos(r(g))+f[0]*sin(r(g))),c[1]+R*(e[1]*cos(r(g))+f[1]*sin(r(g)))) for g in range(0,360,6)],fill=CRV)
        q=k*.87; h=k*.5; gore=(P(-1,-.5),(q,-h),(q,h)); levo=(P(-1,-.5),(q,h),(0,k)); desno=(P(0,0),(q,-h),(0,k)); I=(.25,.75)
        for u in I:
            for w in I: tacka(*gore,u,w)
        tacka(*gore,.5,.5); tacka(*levo,.5,.5)
        for u in (.25,.5,.75): tacka(*desno,u,u)
    a.alpha_composite(b.resize((801,639),Image.LANCZOS)); return a
p.PITANJA=p.PITANJA+[(n,4,t,21,'u',o,None,('fig',f),None) for n,t,o,f in (
 (1,'Koliko trouglova/ima na slici ?','6','trouglovi'),(1,'Koliko kockica/ima u gomili ?','12','gomila1'),(1,'Sat u ogledalu.../Koliko je sati ?','4','ogledalo'),(1,'Koliko tačaka je/na donjoj strani ?','2','kockica'),
 (4,'Koliko kvadrata/ima na slici ?','14','kvadrati'),(4,'Koliko kockica/ima u gomili ?','19','gomila2'),(4,'Koliko stepeni je/ugao kazaljki ?','75','kazaljke'),(4,'Koliko trouglova/ima u zvezdi ?','10','zvezda'))]
# osecanja, narodna mudrost, snalazenje u nevolji, muzika i vreme: oblasti kojih u originalu gotovo da nema
p.PITANJA=p.PITANJA+[
 (1,3,'Kako se odnose ... ?',15,'s','SMEH',p.S('smeh','san','bes','strah','A'),('T',['tuga : suze','radost :    ?']),None),
 (1,3,'Kako se odnose ... ?',15,'s','ZVUK',p.S('miris','boja','zvuk','ukus','C'),('T',['oko : slika','uvo :    ?']),None),
 (1,8,'Dopuni poslovicu ... ?',17,'u','nauke',None,('H2',['BEZ MUKE','NEMA','_ _ _ _ _']),None),
 (1,8,'Dopuni poslovicu ... ?',15,'s','UPADA',p.S('gleda','upada','pljuje','peva','B'),('H2',['KO DRUGOM','JAMU KOPA','SAM U NJU ...']),None),
 (1,8,'Umeš da osetiš šta/drugi oseća ... ?',15,'s','EMPATIJA',p.S('simetrija','apatija','alergija','empatija','D'),('H2',['TVOJA TUGA','JE I','MOJA TUGA']),None),
 (4,3,'Koja nota je sledeća ... ?',17,'u','si',None,('H2',['DO RE MI','FA SOL LA','?']),None),
 (4,3,'Koliko žica/ima violina ?',21,'u','4',None,('H2',['GITARA 6','KONTRABAS 4','VIOLINA ?']),None),
 (4,4,'Koji dan je prekosutra ... ?',17,'u','ponedeljak',None,('H2',['JUČE JE BIO','PETAK. SUTRA JE','NEDELJA']),None),
 (4,8,'Prijatelj se/poznaje u ... ?',17,'u','nevolji',None,('H2',['PRIJATELJ SE','POZNAJE U','_ _ _ _ _ _ _']),None),
 (4,8,'Šta ćeš/prvo uraditi ... ?',15,'s','POKLOPIM TIGANJ',p.S('sipam vodu','duvam','poklopim tiganj','mašem krpom','C'),('H2',['ULJE','U TIGANJU','GORI !']),None),
 (4,8,'Koji broj zoveš/kad je nekome zlo ... ?',21,'u','194',None,('H2',['POLICIJA 192','VATROGASCI 193','HITNA ?']),None)]
def bumbam(ime,t):
    a=prazna(750,225); L=t.split('/')
    for r,b in zip(L,(135,) if len(L)==1 else (92,172)): pisi(a,USKO,62,r,375,b,(0,0,0,255),710,'ms')
    snimi(ime,a)
def traka(n,t):
    """natpis u donjoj traci, razmaknutim slovima kao u originalu"""
    f=PI+'SortsMillGoudy-Regular.ttf'; a=prazna(600,120); k=2.2; x=300-(sir(f,58,t)+k*(len(t)-1))/2; d=ImageDraw.Draw(a)
    for i,c in enumerate(t): d.text((x+sir(f,58,t[:i+1])-sir(f,58,c)+k*i,78),c,font=pismo(f,58),fill=(12,8,40,255),anchor='ls',stroke_width=1,stroke_fill=(12,8,40,255))
    snimi(f'KOMENT_K{n}',a)
# (minuta, odgovor, tekst) - zadaci petog nivoa, racunski i logicki, svi za upis broja
PETI=[(5,3,'Tri mačke za tri minuta uhvate tri miša.|Koliko je mačaka potrebno da za trideset minuta uhvate trideset miševa?'),
(5,5,'Puž se penje uz stub od 12 metara. Danju pređe 4 metra, a noću sklizne 2 metra.|Kog dana stiže na vrh?'),
(4,5,'Sveska i olovka zajedno koštaju 110 dinara. Sveska je 100 dinara skuplja od olovke.|Koliko dinara košta olovka?'),
(5,6,'Cigla je teška kilogram i još pola cigle.|Koliko kilograma su teške tri takve cigle?'),
(5,28,'Na proslavi je osmoro ljudi i svako se rukuje sa svakim po jednom.|Koliko je bilo rukovanja?'),
(8,20,'Otac ima 40 godina, a sin 10.|Za koliko godina će otac biti tačno dva puta stariji od sina?'),
(5,11,'Zidni sat otkuca 6 sati za 5 sekundi.|Za koliko sekundi otkuca 12 sati?'),
(5,28,'Lokvanj svakog dana postane dva puta veći. Trideseti dan prekrio je celo jezero.|Kog dana je bila prekrivena četvrtina jezera?'),
(6,8,'U dvorištu su kokoške i zečevi. Imaju ukupno 20 glava i 56 nogu.|Koliko ima zečeva?'),
(5,21,'Stolar seče dugu dasku na 8 delova. Za svako sečenje treba mu 3 minuta.|Koliko minuta traje ceo posao?'),
(5,4,'U fioci su crne, bele i plave čarape, a u sobi je mrak.|Koliko najmanje čarapa treba uzeti da sigurno imaš dve iste boje?'),
(6,20,'Ispisani su svi brojevi od 1 do 100.|Koliko puta je napisana cifra 9?'),
(8,12,'Velika kocka je obojena spolja, pa isečena na 27 jednakih kockica.|Koliko kockica ima tačno dve obojene strane?'),
(8,40,'Voz dug 200 metara prelazi 20 metara u sekundi.|Za koliko sekundi ceo prođe kroz tunel dug 600 metara?')]
def prelomi(t,v,w):
    L=['']
    for r in t.split(): 
        if sir(OBLO,v,(L[-1]+' '+r).strip())>w: L.append(r)
        else: L[-1]=(L[-1]+' '+r).strip()
    return L
def peti(n,z):
    m,_,t=z; a=prazna(1374,807); A,B=t.split('|'); v=62; W=1060
    while (len(prelomi(A,v,W))+len(prelomi(B,v,W)))*v*1.25+30>430: v-=1
    y=110+v
    for s,c in (A,(74,16,140,255)),(B,(210,16,60,255)):
        for r in prelomi(s,v,W): pisi(a,OBLO,v,r,150,y,c); y+=v*1.25
        y+=26
    e=prazna(436*2,176*2); d=ImageDraw.Draw(e); d.ellipse((4,4,867,347),fill=(20,24,40)); d.ellipse((10,10,861,341),fill=(94,180,250)); e=e.resize((436,176),Image.LANCZOS); a.alpha_composite(e,(6,568))
    pisi(a,OBLO,92,f'{m} min',227,694,(16,70,120,255),None,'ms'); pisi(a,OBLO,92,f'{m} min',223,690,(255,240,60,255),None,'ms'); snimi(f'N5_P{n}',a)
if __name__=='__main__':
    R=['# nivo|kategorija|broj|komentar|vrsta(0 upis,1 ponudjeno,2 slovo)|odgovor|slovo']; stari={tuple(r.split('|')[:3]):r.strip() for r in open(ULAZ+'/../pitanja.txt') if r[0].isdigit()}
    for b,(n,k,t,kom,v,odg,d,sl,g) in p.sa_brojem(p.PITANJA):
        if odg=='Mini': continue                                       # lik u vlasnistvu studija: ostaje samo van javnog izdanja
        q=f'{k:02d}_{b:02d}'; a=prazna(780,180)
        for i,r in enumerate(t.split('/')): pisi(a,TEKST,64,r,27,73+72*i,(0,0,2,255),738)
        snimi(f'N{n}_P{q}',a)
        if v=='s': ponuda(n,q,*d)
        elif v in 'rl': dopuna(n,q,d,odg,v=='l')
        else: upis(n,q,odg)
        if sl=='foto': Image.open(f'{ULAZ}/N{n}_S{q}.png').convert('RGB').save(f'{OUT}/N{n}_S{q}.jpg',quality=88,optimize=True)
        else: snimi(f'N{n}_S{q}',tabla(*sl))
        R.append(stari.get((str(n),str(k),str(b)),f'{n}|{k}|{b}|{kom}|'+(f'2|{odg}|{d[1]}' if v=='s' else f'0|{p.cist(odg)}|')))
    for k,b,t,d in p.bumbam(): bumbam(f'N3_{k:02d}_{b:02d}_{d}',t)
    for n,t in {23:'Dodatne igre !',24:'Podešavanja',25:'Podesi po svojoj meri',27:'Izaberi igru',28:'Pomeraj klikom miša',29:'Zadatak je rešen !'}.items(): traka(n,t)
    for i,z in enumerate(PETI): peti(60+i,z); R.append(f'5|{60+i}|{z[0]}|0|0|{z[1]}|')
    for f in os.listdir(ULAZ):
        if f.startswith(('N2_P','N2_POK')) and any(f.startswith((f'N2_P{i}_',f'N2_POK{i}.')) for i in range(6,11)): shutil.copy(f'{ULAZ}/{f}',OUT)
    open(DIR+'/pitanja.txt','w').write('\n'.join(R)+'\n'); print(len(R)-1)
