#!/usr/bin/env python3
"""Pozadinska muzika, sopstvena kompozicija pravljena u LoopCraftu. Od spice TV kviza ima tempo (129) i niz akorada E-Bm-D-A,
a melodija, bas i aranzman su novi. muzika.py IZLAZ.wav   (pesma se cuva i kao tools/muzika/klikeri.loopcraft)"""
import sys,os,json,random,subprocess
os.makedirs('tools/muzika',exist_ok=True)
L=[]; T=96; TAKT=4*T; r=random.Random(2002)
def k(i,**p): L.append(json.dumps(dict(id=i,params=p)))
k('file.newFromTemplate',template='empty'); k('transport.tempo',bpm=129); k('transport.swing',amount=.12)
INS=[('drum-machine',None,.34,0),('bass-line','Rubber Sub',.30,0),('pluck','Steel',.40,-.35),('pluck','Muted',.34,.38),('fm','Electric Piano',.30,.18),('fm','Bell',.13,-.15),('additive','Drawbar Organ',.12,0),('piano','Soft Felt',.36,0)]
BUB,BAS,GIT,GI2,EP,ZVO,ORG,KLA=range(8)
for i,(v,p,j,s) in enumerate(INS):
    k('channel.add',kind=v,name=p or 'Bubanj')
    if p: k('preset.apply',channel=i,kind=v,name=p)
    k('channel.set',channel=i,volume=j,pan=s)
AK={'E':(40,[52,56,59,64]),'Bm':(35,[50,54,59,62]),'D':(38,[50,57,62,66]),'A':(33,[52,57,61,64]),'F#m':(42,[49,54,57,61]),'B':(35,[51,54,59,63])}
def n(c,p,t,kl,d,v): k('note.add',channel=c,pattern=p,start=max(0,int(round(t*T))),key=kl,len=max(6,int(d*T)),vel=round(min(1,max(.05,v+r.uniform(-.05,.05))),3))
# melodije: (udarac, nota, trajanje) kroz cetiri takta
M1=[(0,71,.9),(1.5,68,.45),(2,69,.45),(2.5,71,1),(4,74,.9),(5.5,71,.45),(6,66,1.4),(8,69,.45),(8.5,66,.45),(9,69,.45),(9.5,74,1.2),(12,73,1.4),(13.5,69,.45),(14,64,1.2)]
M2=[(0,76,.45),(.5,74,.45),(1,71,.9),(2.5,68,.45),(3,71,.45),(4,69,.45),(4.5,71,.45),(5,74,1.3),(8,78,.9),(9.5,76,.45),(10,74,.9),(11,69,.45),(12,71,.45),(12.5,73,.45),(13,69,1.8)]
M3=[(1,64,.45),(1.5,68,.45),(2,71,1.4),(5,66,.45),(5.5,71,.45),(6,74,1.4),(9,69,.45),(9.5,74,.45),(10,78,1.4),(13,76,.45),(13.5,73,.45),(14,69,1.4)]
def deo(p,ak,bub=1,bas=1,git=1,gi2=0,ep=0,org=0,kla=0,mel=None,mi=EP,prelaz=False):
    for t,a in enumerate(ak):
        b,h=AK[a]; o=4*t
        if bas:
            for u,q,d,v in ((0,0,.9,.72),(1.5,0,.4,.5),(2,7 if b<40 else -5,.8,.58),(3,0,.4,.5)): n(BAS,p,o+u,b+q,d,v)
            if t%2: n(BAS,p,o+3.5,b+2,.4,.42)
        if git:
            for u,v in ((0,.5),(1,.28),(1.5,.36),(2.5,.40),(3,.26),(3.5,.34)):
                for j,x in enumerate(h if u%1==0 else h[1:]): n(GIT,p,o+u+.018*(j if u%1==0 else 3-j),x,.45,v)
        if gi2:
            for j in range(8): n(GI2,p,o+j/2,(h+[h[1]+12])[[0,2,3,1,4,3,2,1][j]],.3,.34)
        if ep:
            for x in h[1:]: n(EP,p,o+.5,x,1.2,.30); n(EP,p,o+2.5,x,.9,.24)
        if org:
            for x in h[:3]: n(ORG,p,o,x+12,3.9,.35)
        if kla:
            for j,u in enumerate((0,1,1.5,2.5,3)): n(KLA,p,o+u,h[[0,2,3,1,2][j]]+(12 if j%2 else 0),1.6,.38)
        if bub:
            for u in (0,2.5) if bub>1 else (0,): n(BUB,p,o+u,60,.2,.62)
            if bub>1: n(BUB,p,o+1,64,.2,.40); n(BUB,p,o+3,64,.2,.44)
            for j in range(8): n(BUB,p,o+j/2,62,.1,.30 if j%2 else .17)
    if mel:
        for z in range(len(ak)//4):
            for u,x,d in mel[z%len(mel)]: n(mi,p,16*z+u,x,d,.52)
            if mi==EP:
                for u,x,d in mel[z%len(mel)][-3:]: n(ZVO,p,16*z+u,x+12,d,.35)
    if prelaz:
        for j in range(4): n(BUB,p,4*len(ak)-1+j/4,(66,66,65,65)[j],.2,.34+.05*j)
I=['E','Bm','D','A']; B=['A','D','E','E','A','D','B','E']; F=['F#m','D','A','E']*2
FORMA=[('uvod',I*2,dict(bub=1,gi2=1)),('tema 1',I*2,dict(bub=2,mel=[M1,M3],prelaz=True)),('tema 2',I*2,dict(bub=2,gi2=1,org=1,mel=[M2,M1])),('most',B,dict(bub=2,ep=1,org=1,prelaz=True)),
('predah',F,dict(bub=0,git=0,kla=1)),('tema 3',I*2,dict(bub=1,kla=1,gi2=1,mel=[M3,M2],mi=GIT,git=0,prelaz=True)),('tema 4',I*2,dict(bub=2,gi2=1,mel=[M1,M2])),('povratak',I*2,dict(bub=1,ep=1,gi2=1))]
t=0
for p,(ime,ak,o) in enumerate(FORMA):
    if p: k('pattern.add',name=ime)
    else: k('pattern.set',pattern=0,name=ime)
    deo(p,ak,**o); d=len(ak)*TAKT; k('playlist.addClip',track=0,start=t,pattern=p,len=d); k('marker.add',tick=t,name=ime); t+=d
# mala soba, da instrumenti stoje u istom prostoru iza glasa
k('mixer.addEffect',insert=0,kind='reverb'); k('preset.apply',insert=0,slot=0,kind='reverb',name='Small Room'); k('mixer.effect',insert=0,slot=0,mix=.16)
open('tools/muzika/klikeri.jsonl','w').write('\n'.join(L)+'\n')
q=subprocess.run(['loopcraft-nightly-cli','script','tools/muzika/klikeri.jsonl','--bounce',sys.argv[1],'--rate','48000','--tail','wrap','--normalize','-3','--save','tools/muzika/klikeri.loopcraft','--quiet'],capture_output=True,text=True)
print(len(L),'komandi,',t/TAKT,'taktova;',(q.stdout+q.stderr)[-400:]); sys.exit(q.returncode)
