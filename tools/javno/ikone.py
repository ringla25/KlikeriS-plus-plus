#!/usr/bin/env python3
"""Slicice mini igara: tabla iz same igre u zutom ramu kao glavni prozor.   ikone.py SCENE IZLAZ_IMG   (SCENE pravi test igraonica_za_pregled)"""
import sys,os,ast
import numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image
from scipy.ndimage import gaussian_filter,distance_transform_edt
T=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[T,T+'/..']; ULAZ,O=sys.argv[1:3]; sys.argv[1]=O
import pregled,stil
RED='parovi ponovi kombinacija lazovi broj nizovi rec uljez figura papir razlike boje poslovice procena sah sudoku ukrstenica mine slika pogodi oseti zagonetke redosled sluh put'.split()
W,H=402,348
def ram(u):
    q=lambda a,b,c:[tuple((1-s)**2*np.array(a)+2*s*(1-s)*np.array(b)+s*s*np.array(c)) for s in np.linspace(0,1,24)]
    return stil.poligon(W,H,q((8+u,8+u),(200,6+u),(388-u,16+u))+q((388-u,16+u),(400-u,160),(376-u,312-u))+q((376-u,312-u),(200,340-u),(16+u,330-u))+q((16+u,330-u),(4+u,160),(8+u,8+u)))
def ikona(a):
    i,L=a; pregled.K=1.6; t=pregled.crtaj(L,525,300); w,h=t.size; t=t.crop((round(w*.1),0,round(w*.9),h)).resize((W,H),Image.LANCZOS); r,u=ram(0),ram(17); l=stil.reljef(np.where(u>.5,0,r),9,9); se=stil.senka(r,7,8,5,.45)
    z=np.array([255,240,0])*(1+.55*np.minimum(l,0))[...,None]+np.maximum(l,0)[...,None]*90; s=np.asarray(t).astype(float)*(1-.4*stil.meko(u*(1-np.clip(np.roll(np.roll(u,9,0),8,1),0,1)),5))[...,None]
    a=stil.slozi(W,H,[(se,(60,30,10)),(np.clip(stil.meko(r>.4,1.4)*2.2,0,1),(40,24,20)),(r,z),(np.clip(stil.meko(u>.4,1.2)*2.2,0,1),(30,24,20)),(u,s)]); stil.snimi(f'MI{21+i}_IKONA',a)
if __name__=='__main__':
    S={}
    for b in open(ULAZ).read().split('# ')[1:]:
        z,*L=b.strip().split('\n'); S[z.split()[0]]=L
    with ProcessPoolExecutor(8) as p: list(p.map(ikona,[(i,S['tabla_'+k]) for i,k in enumerate(RED)]))
