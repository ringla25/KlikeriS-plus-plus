#!/usr/bin/env python3
"""Upisuje nova pitanja u data/pitanja.txt i kopira nove slike u data/img. Moze da se pokrene vise puta.
upotreba: ubaci.py TABLE_DIR FOTO_DIR PETI_DIR"""
import sys,os,glob,shutil
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import pitanja as p
K=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../..'); TAB,FOTO,PET=sys.argv[1:4]
DRUGI={(1,5,24):'IGLO;IGLU'}  # dva ravnopravna oblika
VR={'u':0,'r':1,'l':1,'s':2}
nova=[f'{n}|{k}|{b}|{kom}|{VR[v]}|{DRUGI.get((n,k,b),p.cist(odg))}|{d[1] if v=="s" else ""}' for b,(n,k,t,kom,v,odg,d,sl,g) in p.sa_brojem()]
stara=[l.rstrip('\n') for l in open(K+'/data/pitanja.txt')]; kljuc=lambda l:tuple(l.split('|')[:3])
peti=[l.strip() for l in open(PET+'/peti.txt') if l.strip()]; zam={kljuc(l) for l in nova+peti}
stara=[l for l in stara if l.startswith('#') or kljuc(l) not in zam]; g=[l for l in stara if l.startswith('#')]
red=sorted([l for l in stara if not l.startswith('#')]+nova+peti,key=lambda l:tuple(map(int,l.split('|')[:3])))
open(K+'/data/pitanja.txt','w').write('\n'.join(g+red)+'\n')
# stare varijante tabli za ista nova pitanja se prvo uklanjaju, da ne ostane ponuda koje vise nema
for b,z in p.sa_brojem():
    for v in 'ORSP':
        f=f'{K}/data/img/N{z[0]}_{v}{z[1]:02d}_{b:02d}.png'
        if os.path.exists(f): os.remove(f)
for d,m in ((TAB,'*.png'),(FOTO,'*.png'),(PET,'*.png')):
    for f in glob.glob(f'{d}/{m}'): shutil.copy(f,K+'/data/img/')
shutil.copy(FOTO+'/izvori-slika.txt',K+'/data/')
print(len(nova),'pitanja,',len(peti),'zadataka 5. nivoa, ukupno',len(red))
