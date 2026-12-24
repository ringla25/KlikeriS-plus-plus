#!/usr/bin/env python3
"""Vadi slova iz originalnih natpisa (tekst svake slike je poznat) i njima ispisuje nove natpise.
Pisma: P = pitanja (Optima), R = odgovori (rukopisna), B = BumBam (uska Futura)."""
import os,re,sys,pickle
import numpy as np
from PIL import Image
from scipy.ndimage import label,find_objects,binary_dilation
IMG=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../data/img/')
P={ # ime: redovi teksta
'N1_P01':['Slonče ... ?','"Ako kaniš pobjediti,/ne smiješ izgubiti ... "','Licence to kill ... ?','Ogledalce, ogledalce ... ?','Mazin dečko ?','Popajev neprijatelj ?','Staklena cipelica ... ?','Ko je to ?','Poljubi žabu, brrrrr ... ?','','Mršavi i debeli ... ?'],
'N1_P02':['Sofra za gude ... ?','Svečano odelo ?','Jelek je ... ?','Proizvod mleka, za/uz burek ?','Stranac ili ... ?','Žurnalista ili ... ?','Za dobro jutro ... ?','Odeća za bebe ... ?','Kad otopim salo ... ?','','','Ciklon, uragan, tajfun,/lahor, maestral ... ?',''],
'N1_P03':['Kako se odnose ... ?'],'N1_P04':['Nastavi niz ... ?','','','','Izbaci uljeza ... ?','','','','','','Koliko ivica ima kocka ?','Koliko temena/ima kocka ?'],
'N1_P05':['','Od čega se pravi guma ?','Indijanski šator ... ?','Ihtiolog proučava ... ?','Plima i oseka su/posledica ... ?','Zvec, zvec, ... ?','"Citius, altius,/fortius" ili ... ?','Mađioničar sa loptom ?','Ličim, ne ličim ?','Dragačevski sabor u ... ?','Prsten zlatan ... ?','Crtana umetnost ?','Za opuštanje i/kondiciju ... ?','Naduvaj, pa zasviraj ... ?','','','Zlatonosna reka ... ?',''],
'N1_P06':['Apotekar ili ... ?','Poslednji poraz ... ?','Daltonista ne/razaznaje ... ?','Pronalazač pencilina ?','Najveće Mađarsko/jezero ?','Izumeo parnu mašinu ?','Glavni grad Holandije ?','Zemlja 1000 jezera ?','Slika nagog tela ?','Nauka o zvezdama ?','Afrička planina ?','Pančićevo drvo ?','Glavni grad Švajcarske ?','Beringov moreuz ... ?','','','Slepi guslar ?'],
'N1_P07':['Cu + Zn = ... ?','Zid plača u ... ?','Pustinjska planina ... ?','Užareno vlakno ?','Prve žrtve atomske/bombe ?','Suecki kanal pripada ... ?','Na zidovima crkvi ... ?','Teslini vodopadi ... ?','Gordi Albion ... ?','Stecište Bogova ?','"Galski petlovi" ?','Sad je vidiš, pa za/75 godina ... ?','','Az, buki, vjedi ... ?'],
'N1_P08':['Utočište u drugoj državi ?','Gazda pokreta ... ?','Švajcarski Robin Hud ... ?','Prekid pamćenja ... ?','','Lutka na koncu ?','Viljem Kodi ili ... ?','Dvodelni kupaći ili ... ?','Da se vidi, da se zna ... ?','Jednogodišnje ždrebe ?','Lekarski nalaz ?','Sazvučje tonova ?','Kada noge krenu/u "X" ili u "O" ?','Zavodnica i špijun ?','Sok od sira je ... ?'],
'N4_P03':['','','','','','','Flamengo je vrsta ... ?'],'N1_P09':['Prvi moreplovac oko/zemljine kugle ... ?','Uski morski zaliv ili ... ?','Krilati konj ... ?','Pola čovek – pola konj ?','Boginja pravde ?','Nauka o macama ?','Indijanski Bog ?','Prvi letač ... ?','Boginja pobede ... ?','Izgubljeno kopno ... ?','','Balsamovano telo ?','Uf, uf ... ?','Mudri car ... ?'],
'N4_P08':['','','','','','Olimpijada 2008 ... ?'],'N4_P01':['','','','','','','Žabac ... ?','Štap za bilijar ... ?','Dečko ili ... ?'],
'N4_P05':['"Djija, zmaju ..."','Pec, pec ... ?','','Svetica koja hoda ... ?','Šta je izumeo Gutenberg ?','Pisar, ćata ili ... ?','Režirao "Munje" ... ?','Navod ili ... ?','Samog sebe u stomak ... ?','Glavna avenija u Parizu ?','Muti, muti, pa u/zlato pretvori ... ?','Priplodni konj ?'],
}
RL={ # spisak ponuda, istim redom
'N1_O01_04':'a) Crvenkapa/b) Snežana/c) Pepeljuga/d) Hajdi','N1_O02_01':'a) Ždralov/b) Alov/c) Šarov/d) Pomijar','N1_O02_02':'a) grao/b) teget/c) drak/d) frak','N1_O02_03':'a) stara igra/b) mali jelen/c) prsluk/d) velika buba',
'N1_O02_05':'a) Amigo/b) Gringo/c) Fratelo/d) Maćedo','N1_O02_09':'a) švargla/b) šunka/c) čvarci/d) kulen','N1_O05_02':'a) šalitra/b) gumisan/c) kaučuk/d) baobab','N1_O05_04':'a) ribe/b) kornjače/c) zmije/d) gliste','N1_O05_05':'a) Sunca/b) Meseca/c) Marsa/d) Jupitera',
'N1_O05_10':'a) Guči/b) Lučanima/c) Požarevcu/d) Negotinu','N1_O06_05':'a) Blatno/b) Balaton/c) Blaton/d) Bajkalsko','N1_O06_06':'a) Nikola Tesla/b) Luj Paster/c) Džems Vat/d) Alfred Nobel','N1_O06_08':'a) Finska/b) Danska/c) Norveška/d) Švedska','N1_O07_02':'a) Jerihon/b) Jerusalim/c) Islamabad/d) Aleksandrija','N1_O07_04':'a) Molibden/b) Živa/c) Volfram/d) Cezijum',
'N1_O06_11':'a) Kilimandžaro/b) Zambezi/c) Ankonagva/d) Kinšansa','N1_O05_09':'a) prilagodljivost/b) mimikrija/c) multistalnost/d) bilaktilnost'}
RV=dict(zip('N1_R01_01 N1_R01_05 N1_R01_09 N1_R02_04 N1_R02_07 N1_R02_08 N1_R03_01 N1_R03_02 N1_R03_03 N1_R03_04 N1_R03_05 N1_R03_06 N1_R03_07 N1_R03_08 N1_R03_09 N1_R03_10 N1_R03_13 N1_R03_14 N1_R03_15 N1_R05_01 N1_R05_03 N1_R05_06 N1_R05_11 N1_R05_12 N1_R05_13 N1_R05_14 N1_R06_07 N1_R06_09 N1_R06_13 N1_R07_01 N1_R07_03 N1_R07_06 N1_R07_07 N1_R08_01 N1_R08_08 N1_R08_09 N1_R08_10 N1_R08_12 N1_R08_13 N1_R09_02 N1_R09_03 N1_R09_07 N1_R09_08 N1_R09_13 N4_R02_01 N4_R03_08 N4_R05_04 N4_R05_08 N4_R05_12 N4_R06_11 N4_R07_01 N4_R07_03 N4_R07_04 N4_R07_05 N4_R07_06 N4_R07_08 N4_R07_10 N4_R02_07 N4_R02_08 N4_R02_09 N4_R02_11 N4_R02_12 N4_R02_13 N4_R02_14'.split(),
 'Dambo Lunja princa jogurt kafa pelena London kopija rad sultan anoda pritisak Skoplje kapak zamka Ruma kvadrat trut lek Narcis vigvam daire burma strip joga gajde Hag akt Bern mesing dine Egiptu freske azil bikini radar ome akord rahitis Fjord Pegaz Manitu Ikar Sizif Kosa svinja Indija citat pastuv Etna Atila Luvr Kelti Nais Iran Irak opereta KRAJ KURS RANA VRELO DUG DAR PUT'.split()))
RV.update({'N1_R04_01':'63','N1_R04_02':'65','N1_R04_03':'15','N1_R04_04':'52','N1_R04_05':'8.5','N1_R04_06':'27','N1_R04_09':'50','N4_R04_02':'75','N1_R04_10':'30'})
B={'N3_01_02_1':'Svedok na venčanju/zove se kum ?','N3_01_05_0':'Salutirati je isto/što i praviti salatu ?','N3_01_06_0':'Senilan je onaj koji se/valjao po senu ?','N3_01_07_0':'Veresija je prodavanje vere ?','N3_01_08_0':'Trivijalan je član grupe/koja ima tri člana ?','N3_01_09_0':'Balalajka je vrsta bajki ?','N3_01_10_0':'Skaut je čovek koji skakuće ?',
'N3_01_11_0':'Iznebuha znači isto/što i iz trbuha ?','N3_01_13_1':'Ima ljudi teških/preko 200 kilograma ?','N3_01_14_0':'Ratko Varda je guverner/Narodne banke Jugoslavije ?','N3_01_15_0':'Inspektor Blaža je/Republički ministar policije ?','N3_01_18_0':'Vezara je žena/koja se bavi vezom ?','N3_01_19_0':'Abažur je vrsta žurke ?','N3_02_01_0':'Oslo je glavni grad Finske ?','N3_02_03_1':'Glavni grad Islanda/zove se Rejkjavik ?','N3_02_04_1':'Golfska struja nastaje/u Meksičkom zalivu ?','N3_02_05_0':'Oranje je reka koja/prolazi kroz oranicu ?',
'N3_02_07_0':'Španija se nalazi na/Apeninskom poluostrvu ?','N3_02_08_0':'San Francisko je/velika reka u USA ?','N3_02_10_1':'Lacio je pokrajna u Italiji ?','N3_02_11_0':'Etna je vulkan na Sardiniji ?','N3_02_12_1':'Cirus je vrsta oblaka ?','N3_02_13_1':'Glavni grad Slovenije/je Ljubljana ?','N3_02_15_1':'Tisa teče kroz Bečej ?','N3_02_16_0':'Korzika pripada Italiji ?','N3_02_18_1':'Osmanlija je Turčin ?','N3_02_17_0':'Reka Uvac je pritoka/Zapadne Morave ?',
'N3_03_05_0':'Pevač Bitlsa zvao/se Mik Džeger ?','N3_03_06_1':'Milorad Pavić je/naš poznati pisac ?','N3_03_07_0':'Miloš Crnjanski je dobio/Nobelovu nagradu ?','N3_03_08_1':'Štucna je čarapa/za fudbalere ?','N3_03_14_0':'Hokejaška utakmica traje/dve trećine po 20 minuta ?','N3_04_03_0':'Šerif kao značku nosi/petokraku zvezdu ?','N3_04_05_1':'Nećak je sestrin sin ?','N3_04_06_1':'Memla je isto što i vlaga ?','N3_04_08_0':'Čembalo je/gudački instrument ?','N3_04_11_0':'Dever je kum na venčanju ?','N3_04_13_1':'Sajdžija popravlja satove ?','N3_05_03_1':'Dermatolog je kožni lekar ?','N3_05_05_1':'Ris živi i u Evropi ?','N3_05_06_0':'Čovek ima preko/1000 kostiju ?','N3_05_07_1':'Penicilin se dobija iz buđi ?','N3_05_12_1':'Amur je vrsta ribe ?','N3_06_01_0':'U jednom danu/ima 14.400 minuta ?','N3_06_12_1':'Jard je kraći od metra ?','N3_07_05_0':'Glavni grad/Filipina je Manila ?','N3_07_10_1':'Moskva je istočnije/od Istambula ?','N3_08_09_0':'Pantelijin unuk je Laki ?','N3_08_10_1':'Hronometar je instrument/koji meri vreme ?','N3_09_04_0':'Alt je vrsta muškog/pevačkog glasa ?','N3_09_05_0':'Čirlidersice su/prodavačice sira ?','N3_09_08_1':'Eskimi žive na Grenlandu ?','N3_09_07_0':'Eskimi žive na Islandu ?','N3_10_07_1':'Zemlja ima oblik geoida ?','N3_01_12_1':'EUREKA – rekao je Arhimed ?','N3_10_05_0':'Zemljino kretanje oko/Sunca naziva se evolucija ?'}
RL['N4_O04_08']='a) 340000 km/s/b) 340 km/s'.replace('m/s','m|s')
T={'N1_S03_01':'Real : Madrid/=/Arsenal : ?','N1_S03_02':'lik : slika/=/original : ?','N1_S03_03':'oružje : oruđe/=/rat : ?','N1_S03_04':'Egipat : faraon/=/Turska : ?','N1_S03_06':'termometar : temperatura/=/barometar : ?','N1_S03_07':'Bosna : Sarajevo/=/Makedonija : ?','N1_S03_08':'prozor : roletna/=/oko : ?','N1_S03_09':'pauk : mreža/=/lovac : ?','N1_S03_10':'Mića : Amur/=/Aćim : ?','N1_S03_11':'Petar Pan : Štrumf/=/Kapetan Kuka : ?','N1_S03_12':'riba : akvarijum/=/zmija : ?','N1_S03_13':'elipsa : pravougaonik/=/krug : ?','N1_S03_14':'kokoška : petao/=/pčela : ?','N1_S03_15':'pekar : hleb/=/farmaceut : ?'}
N={'N1_S04_01':'3, 7, 15, 31, ?','N1_S04_02':'5, 9, 17, 33, ?','N1_S04_03':'64, 32, 36, 18, 22, 11, ?','N1_S04_04':'21, 22, 24, 28, 36, ?','N1_S04_10':'4, 12, 6, 24, 12, 60, ?','N1_S04_14':'8, 4, 12, 6, 18, 9, ?','N1_S04_15':'15, 2, 30, 3, 90, 4, ?'}
U={'N1_S04_06':'37, 33, 29, 27, 25, 21','N1_S04_07':'48, 24, 12, 8, 6, 3','N1_S04_09':'50, 30, 15, 7.5, 3.75','N1_S04_05':'0.5, 1.5, 4.5, 8.5, 13.5, 40.5'}
C={'N4_S04_05':'1 3 8/2 3 7/3 3 ?','N4_S04_06':'2 14 8/5 28 6/7 12 ?','N4_S04_07':'6 3 9/5 3 4/4 3 ?'}
O={'N4_S02_01':'NAGNUTA/(____)/FRIZURA','N4_S02_07':'SVRŠETAK/(____)/ZAVIČAJ','N4_S02_08':'TEČAJ/(____)/PRAVAC','N4_S02_09':'PREVREMENA/(____)/OZLEDA','N4_S02_10':'GLADAK/(_____)/JEDNAK','N4_S02_11':'VRUĆE/(_____)/IZVOR','N4_S02_12':'OTEGNUT/(___)/ZAJAM','N4_S02_13':'POKLON/(___)/TALENAT','N4_S02_14':'DRUM/(___)/KOŽA'}
H={'N4_S02_02':'FO/GO __/ZO','N4_S02_03':'BU/VU __/SR','N4_S02_04':'KVO/SVO __/FLO','N4_S02_05':'GRU/TRU __/STO','N4_S02_06':'PRA/GLA __/SLO'}
TABLE=dict(T=T,N=N,U=U,C=C,O=O,H=H)
def izvori(p):
    if p=='P':
        for k,v in P.items():
            for i,t in enumerate(v):
                if t: yield f'{k}_{i+1:02d}',t
    elif p=='R': yield from RL.items()
    elif p=='V': yield from RV.items()
    elif p in TABLE: yield from TABLE[p].items()
    else: yield from B.items()
def prozirnost(im,senka=False,tabla=False):
    """udaljenost od podloge prema mastilu, 0..1"""
    a=np.asarray(im.convert('RGB')).astype(np.float32)
    if tabla:                                                         # svetla slova (vise boja) na tamnoplavoj tabli
        pod=np.median(a.reshape(-1,3),0); d=np.abs(a-pod).max(2); return np.clip((d-14)/(np.percentile(d,99.7)*.93-14),0,1),pod,None
    if senka:                                                         # senka uz levu ivicu: svaka kolona se svede na boju podloge
        pod=np.median(a.reshape(-1,3),0); kol=np.percentile(a,78,axis=0); a=np.clip(a*(pod/np.maximum(kol,30)),0,255)
    u=a[:,:int(a.shape[1]*.8)].reshape(-1,3); s=u.sum(1)
    pod=np.median(u[s>np.percentile(s,40)],0); ink=np.median(u[s<=np.percentile(s,.6)],0); d=ink-pod
    return np.clip(((a-pod)*d).sum(2)/(d@d),0,1),pod,ink
def komponente(al,prag=.45,najm=18):
    L,n=label(al>prag,np.ones((3,3))); r=[]
    for i,s in enumerate(find_objects(L)):
        m=(L[s]==i+1).sum()
        if m>=najm: r.append([s[1].start,s[0].start,s[1].stop,s[0].stop,[i+1]])
    return r,L
def redovi(K,n):
    """komponente -> n redova po visini (najveci razmaci izmedju sredina krupnih komponenti)"""
    if n==1: return [K]
    c=sorted((k[1]+k[3])/2 for k in K if k[3]-k[1]>14); g=sorted(range(len(c)-1),key=lambda i:c[i]-c[i+1])[:n-1]
    p=sorted((c[i]+c[i+1])/2 for i in g); R=[[] for _ in range(n)]
    for k in K: R[sum((k[1]+k[3])/2>x for x in p)].append(k)
    return R
def spoji(R):
    """tacke, kvacice i navodnici se vezuju za slovo iznad koga stoje"""
    R=sorted(R); o=[]
    for k in R:
        if o:
            z=o[-1]; pre=min(z[2],k[2])-max(z[0],k[0]); 
            if pre>.45*min(z[2]-z[0],k[2]-k[0]): z[:]=[min(z[0],k[0]),min(z[1],k[1]),max(z[2],k[2]),max(z[3],k[3]),z[4]+k[4]]; continue
        o.append(list(k))
    return o
def znaci(t): return [c for c in t.replace('"','""') if c!=' ']      # navodnik su dve crtice
def izvadi(p):
    G={}; parovi=[]; ok=lose=0
    for ime,t in izvori(p):
        im=Image.open(IMG+ime+'.png'); al,_,_=prozirnost(im,p in 'RV',p in TABLE)
        T=[x.replace('|','/') for x in t.split('/')] if p=='R' else t.split('/')
        if p=='R': al[:,int(al.shape[1]*.84):]=0                      # ram table
        K,L=komponente(al)
        if p=='R' and len(T)==2: K=[k for k in K if k[1]<al.shape[0]*.42]
        if p=='T': H3=al.shape[0]; RR=[[k for k in K if a*H3<(k[1]+k[3])/2<=b*H3] for a,b in((0,.41),(.41,.57),(.57,1))]
        else: RR=redovi(K,len(T))
        for red,tt in zip(RR,T):
            o=spoji(red); z=znaci(tt)
            if len(o)!=len(z): lose+=1; os.environ.get('GLASNO') and print(ime,repr(tt),len(o),len(z)); continue
            ok+=1; dno=[k[3] for k,c in zip(o,z) if c in 'abcdehiklmnorstuvzABCDEFGHIKLMNOPRSTUVZčćšžČĆŠŽ0123456789']
            if not dno: dno=[k[3] for k in o]
            b=float(np.median(dno)); rec=tt.replace('"','""').split(' '); i=0
            for w,r in enumerate(rec):
                for j,c in enumerate(r):
                    k=o[i]; x0,y0,x1,y1=max(k[0]-3,0),max(k[1]-3,0),min(k[2]+3,al.shape[1]),min(k[3]+3,al.shape[0])
                    m=al[y0:y1,x0:x1]*binary_dilation(np.isin(L[y0:y1,x0:x1],k[4]),iterations=3)*~binary_dilation((L[y0:y1,x0:x1]>0)&~np.isin(L[y0:y1,x0:x1],k[4]),iterations=2)
                    G.setdefault(c,[]).append((m,y0-b,k[2]-k[0],k[3]-k[1],x0-k[0]))
                    if i+1<len(o): parovi.append((c,o[i+1:][0] and (z[i+1]),o[i+1][0]-k[2],j==len(r)-1))
                    i+=1
    # za svako slovo uzmi primerak najblizi medijani (najcistiji)
    S={}
    for c,l in G.items():
        w=np.median([g[2] for g in l]); h=np.median([g[3] for g in l]); y=np.median([g[1] for g in l])
        l=sorted(l,key=lambda g:abs(g[2]-w)+abs(g[3]-h)+abs(g[1]-y)); g=l[0]; S[c]=dict(m=g[0],y=float(y),w=float(g[2]),h=float(g[3]),n=len(l),dx=g[4])
    # razmaci: gap = desno[a] + levo[b] (+ razmak izmedju reci)
    Z=sorted(S); ix={c:i for i,c in enumerate(Z)}; n=len(Z); A=[];Y=[]
    for a,b,g,kraj in parovi:
        if a==b=='"': continue
        r=np.zeros(2*n+1); r[ix[a]]=1; r[n+ix[b]]=1; r[2*n]=kraj; A.append(r); Y.append(g)
    A+=list(np.eye(2*n+1)*.7); m=np.median([y for y,q in zip(Y,parovi) if not q[3]]); Y+=[m/2]*(2*n)+[m*4]
    x=np.linalg.lstsq(np.array(A),np.array(Y),rcond=None)[0]
    for c in Z: S[c]['d']=float(x[ix[c]]); S[c]['l']=float(x[n+ix[c]])
    visina=[S[c]['h'] for c in 'aeosu' if c in S]
    return dict(S=S,razmak=float(x[2*n]),mala=float(np.median(visina)) if visina else 0,ok=ok,lose=lose)
def dopuni(F):
    """slova kojih nema ni u jednom natpisu slazu se od delova istog pisma"""
    for p,f in F.items():
        S=f['S']
        def kvaka(novo,osn,sa,dole):                                  # kvacica sa jednog slova na drugo
            if novo in S or osn not in S or sa not in S: return
            o,z=S[osn],S[sa]; h=int(round(-dole-z['y'])); q=z['m'][:h]; y=z['y']; m=o['m']; d=int(round(o['y']-y)); xs=np.where(q.max(0)>.4)[0]; cx=(xs[0]+xs[-1])/2 if len(xs) else 0
            M=np.zeros((d+m.shape[0],max(m.shape[1],int(q.shape[1])+4)),np.float32); M[d:,:m.shape[1]]=m; X=int(np.clip(round(m.shape[1]/2-cx),0,M.shape[1]-q.shape[1]))
            M[:q.shape[0],X:X+q.shape[1]]=np.maximum(M[:q.shape[0],X:X+q.shape[1]],q); S[novo]=dict(o,m=M,y=float(y))
        V=S['H']['h'] if 'H' in S else S['E']['h'] if 'E' in S else 0
        for n,o in ('Č','C'),('Ž','Z'),('Š','S'):
            for sa in 'ŠŽČ': kvaka(n,o,sa,V+2)
        for n,o in ('č','c'),('ž','z'),('š','s'):
            for sa in 'šžč': kvaka(n,o,sa,f['mala']+3)
        kvaka('Ć','C','Ć',V); 
        if 'đ' not in S and 'd' in S:
            o=S['d']; m=o['m'].copy(); h=int(-o['y']-f['mala']); r=np.where(m[max(h//2,4)]>.5)[0]; c=(r[0]+r[-1])/2 if len(r) else m.shape[1]-8; t=max(4,int(f['mala']*.13)); y=max(h-t-int(f['mala']*.12),3); a,b=int(c-f['mala']*.33),int(c+f['mala']*.3)
            m=np.pad(m,((0,0),(0,max(0,b+2-m.shape[1])))); m[y:y+t,max(a,0):b]=1; S['đ']=dict(o,m=m)
        if '9' not in S and '6' in S: S['9']=dict(S['6'],m=S['6']['m'][::-1,::-1].copy())
        if p=='P' and 'E' not in S and 'F' in S:                      # E = F + donja precka preslikana iz gornje
            o=S['F']; m=o['m'].copy(); h=m.shape[0]; r=(m>.5).sum(1); g=np.where(r>.75*r[:h//3].max())[0]; n=1
            while n<len(g) and g[n]==g[n-1]+1: n+=1
            t=g[n-1]+3; d=np.where((m>.5).any(1))[0][-1]+4; d=min(d,h); m[d-t:d]=np.maximum(m[d-t:d],m[:t][::-1]); S['E']=dict(o,m=m)
    # V i R su isto pismo: sto nema jedno, uzima iz drugog
    for a,b in ('V','R'),('R','V'),('T','B'),('C','N'):
        k=F[a]['mala']/F[b]['mala'] if F[b]['mala'] else F[a]['S']['3']['h']/F[b]['S']['3']['h']
        for c,z in list(F[b]['S'].items()):
            if c not in F[a]['S']:
                m=np.asarray(Image.fromarray(z['m'].astype(np.float32)).resize((max(1,round(z['m'].shape[1]*k)),max(1,round(z['m'].shape[0]*k))),Image.LANCZOS)).clip(0,1)
                F[a]['S'][c]=dict(z,m=m,**{q:z[q]*k for q in('y','w','h','d','l','dx')})
def napisi(F,t,k=1.0):
    """tekst -> maska 0..1, y osnovne linije u masci"""
    S=F['S']; x=0; mesta=[]; pre=None; raz=False
    for c in t:
        if c==' ': raz=True; continue
        for cc in ('""' if c=='"' else c):
            s=S[cc]
            if pre is not None: x+=(9 if cc==pre=='"' and not raz else S[pre]['d']+s['l'])+(F['razmak'] if raz else 0)
            mesta.append((s,x)); x+=s['w']; pre=cc; raz=False
    W=int(x)+12; gore=int(max(-s['y'] for s,_ in mesta))+3; dole=int(max(s['y']+s['m'].shape[0] for s,_ in mesta))+3; M=np.zeros((gore+dole,W+4),np.float32)
    for s,x in mesta:
        m=s['m']; X=int(round(x+s['dx']))+5; Y=int(round(gore+s['y'])); M[Y:Y+m.shape[0],X:X+m.shape[1]]=np.maximum(M[Y:Y+m.shape[0],X:X+m.shape[1]],m)
    if k!=1: im=Image.fromarray(M); M=np.asarray(im.resize((max(1,round(M.shape[1]*k)),max(1,round(M.shape[0]*k))),Image.LANCZOS)).clip(0,1); gore=round(gore*k)
    return M,gore
if __name__=='__main__':
    F={p:izvadi(p) for p in 'PRVBTNUCOH'}
    for p,f in F.items(): print(p,'redova',f['ok'],'preskoceno',f['lose'],'slova',len(f['S']),'mala',f['mala'],'razmak',round(f['razmak'],1),''.join(sorted(f['S'])))
    dopuni(F); pickle.dump(F,open(sys.argv[1],'wb'))
    H=[]
    for p,L in dict(P=['Nos raste kad laže ... ?','"Uh, čudan đak" + 75 = ... ?','Ž Š Đ Č HDFKMRTVGB – ć 1000'],R=['a) Mikelanđelo Mont Everest','b) Frankenštajna','c) kuhinjska so'],V=['Pinokio','Prometej','Istanbul','162'],T=['Srbija : Beograd','mačka : krljušt = tele ?'],N=['1, 1, 2, 3, 5, 8, ?','162 100, 81, 64, 49'],U=['3, 5, 7, 9, 11, 13'],C=['4 7 28 6 5 30 8 3 ?'],O=['VAROŠ (____) PADAVINA','LAGAN PREMAZ ORUŽJE POVRĆE'],H=['KRU GLU PTI ULI STOLI __'],B=['Karburator je/mučitelj karfiola ?'.replace('/',' '),'Betoven je bio slavni kuvar ?','Vaterpolo ĐŽ 1389.']).items():
        for t in L:
            t=''.join(c for c in t if c==' ' or c in F[p]['S']); M,_=napisi(F[p],t); H.append(M)
    W=max(h.shape[1] for h in H); C=np.ones((sum(h.shape[0]+14 for h in H),W)); y=0
    for h in H: C[y:y+h.shape[0],:h.shape[1]]-=h; y+=h.shape[0]+14
    Image.fromarray((C.clip(0,1)*255).astype(np.uint8)).save(sys.argv[2])
