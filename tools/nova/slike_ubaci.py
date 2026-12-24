#!/usr/bin/env python3
"""Izabrane fotografije sece na meru table, pravi nove slagalice i pise izvore. slike_ubaci.py SLIKE_DIR DOP_DIR IZLAZ"""
import sys,os,json,re
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
SL,DOP,OUT=sys.argv[1:4]; os.makedirs(OUT,exist_ok=True)
IZBOR='''1_01_12:1 1_01_13:0 1_01_14:1 1_01_15:0 1_01_16:1 1_01_17:0 1_02_14:0 1_02_15:0 1_02_16:0 1_02_17:0 1_02_18:1 1_02_19:0 1_05_19:0 1_05_20:1 1_05_21:0 1_05_22:2 1_05_23:0 1_05_24:0
1_06_18:0 1_06_19:0 1_06_20:0 1_06_21:0 1_06_22:3 1_06_23:0 1_07_15:0 1_07_16:0 1_07_17:0 1_07_18:2 1_07_19:0 1_07_20:0 1_08_16:0 1_08_17:2 1_08_18:3 1_08_19:0 1_08_21:0 1_09_15:0 1_09_16:0 1_09_17:0 1_09_18:0 1_09_19:0 1_09_20:0
4_01_10:2 4_01_11:1 4_01_12:3 4_01_13:2 4_01_14:0 4_03_14:2 4_03_15:0 4_03_16:0 4_03_17:0 4_03_18:1 4_05_13:0 4_05_14:0 4_05_15:2 4_05_16:0 4_05_17:0 4_06_14:0 4_06_15:1 4_06_16:1 4_06_17:0 4_06_18:0
4_07_12:0 4_07_13:0 4_07_14:0 4_07_15:0 4_07_16:0 4_08_10:0 4_08_11:0 4_08_12:2 4_08_13:0 4_08_14:3 4_09_12:2 4_09_13:0 4_09_14:1 4_09_15:0 4_09_16:0'''.split()
VIS={'1_09_18':0,'4_01_10':.06}      # koliko od vrha pocinje isecak uspravne slike (podrazumevano .2)
# slagalice: fotografija, sredina i poluprecnici mekog izreza (udeo sirine, visine), kvadrat x,y,stranica u udelima sirine, podloga
SLAG={6:('2_06',0,(0,.0,1.0),(.52,.5,.50,.56),(255,214,120)),7:('2_07',0,(0,.0,1.0),(.52,.5,.47,.52),(226,238,255)),8:('2_08',1,(.12,0,.77),(.5,.5,.5,.5),(120,235,255)),9:('2_09',3,(.36,.0,.69),(.45,.5,.50,.52),(150,255,150)),10:('2_10',1,(.17,0,.67),(.5,.48,.52,.5),(255,190,235))}
IZ_DOP={'4_01_10','4_05_14','4_06_15','4_07_15','4_08_14'}
IZV=[]
def podaci(n,i):
    for d in (DOP,SL):
        f=f'{d}/{n}_{i}.jpg'
        if os.path.exists(f) and (d==DOP)==(n in IZ_DOP):
            z=next(x for x in json.load(open(f'{d}/{n}.json')) if os.path.basename(x['fajl'])==os.path.basename(f)); return f,z
    raise SystemExit(f'nema {n}_{i}')
cist=lambda t:re.sub(r'\s+',' ',re.sub('<[^>]+>','',t or 'nepoznat')).strip()[:90]
for z in IZBOR:
    n,i=z.split(':'); f,m=podaci(n,i); a=Image.open(f).convert('RGB'); w,h=a.size; r=801/639
    if w/h>r: c=h*r; a=a.crop((int((w-c)/2),0,int((w+c)/2),h))
    else: c=w/r; y=(h-c)*VIS.get(n,.2 if h>w else .5); a=a.crop((0,int(y),w,int(y+c)))
    a.resize((801,639),Image.LANCZOS).save(f'{OUT}/N{n[0]}_S{n[2:]}.png',optimize=True,icc_profile=None); IZV.append((f'N{n[0]}_S{n[2:]}',m))
def plocica(a):
    """svetla gornja i leva, tamna donja i desna ivica, kao na originalnim plocicama"""
    a=a.copy()
    for k,j in [(0,.75),(1,.75),(2,.6),(3,.38),(4,.18)]:
        a[k,k:165-k]+=(255-a[k,k:165-k])*j*.8; a[k:165-k,k]+=(255-a[k:165-k,k])*j*.8; a[164-k,k:165-k]*=1-j; a[k:165-k,164-k]*=1-j
    return a
for p,(n,i,(kx,ky,ks),(cx,cy,rx,ry),b) in SLAG.items():
    f,m=podaci(n,i); a=Image.open(f).convert('RGB'); w,h=a.size; s=min(ks*w,h,w-kx*w); a=np.asarray(a.crop((int(kx*w),int(ky*h),int(kx*w+s),int(ky*h+s))).resize((660,660),Image.LANCZOS)).astype(np.float32)
    y,x=np.mgrid[0:660,0:660]/660; d=np.hypot((x-cx)/rx,(y-cy)/ry); q=np.arctan2(y-cy,x-cx); d+=.025*np.sin(5*q)+.02*np.sin(9*q+1); t=np.clip((1-d)/.16,0,1); t=(t*t*(3-2*t))[...,None]
    na=lambda bo:a*t+np.array(bo,np.float32)*(1-t); c=na(b); snimi=lambda n,a:Image.fromarray(a.clip(0,255).astype(np.uint8)).save(f'{OUT}/{n}.png',optimize=True)
    for k in range(1,16): r_,s_=divmod(k-1,4); snimi(f'N2_P{p}_{k:02d}',plocica(c[r_*165:r_*165+165,s_*165:s_*165+165]))
    Image.fromarray(na((255,255,110)).clip(0,255).astype(np.uint8)).resize((360,360),Image.LANCZOS).save(f'{OUT}/N2_POK{p}.png',optimize=True); IZV.append((f'N2_POK{p}',m))
with open(f'{OUT}/izvori-slika.txt','w') as g:
    g.write('Fotografije uz nova pitanja su sa Wikimedia Commons, isecene na meru table.\nSlika u igri | naslov | autor | licenca | adresa\n\n')
    for n,m in IZV: g.write(' | '.join([n,m['naslov'].replace('File:',''),cist(m['autor']),m['licenca'],m['strana']])+'\n')
