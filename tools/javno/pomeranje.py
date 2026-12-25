#!/usr/bin/env python3
"""Cetiri kratka zvuka pomeranja u mini igrama, racunata kao udarac u drvo i staklo (prigusene sinusoide).   pomeranje.py ZVUK_DIR"""
import sys,os,subprocess
import numpy as np
T=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,T+'/..'); import zvuk
def udar(x,t0,f,odnosi,gas,jac,sum_=0):
    n=int(t0*48000); t=np.arange(len(x)-n)/48000; r=np.random.default_rng(int(f))
    for k,(o,g) in enumerate(odnosi): x[n:]+=jac*g*np.sin(2*np.pi*f*o*t)*np.exp(-t*gas*(1+.6*k))*(1-np.exp(-t*3000))
    x[n:]+=sum_*jac*np.convolve(r.normal(0,1,len(t)),np.ones(9)/9,'same')*np.exp(-t*220)
DRVO=[(1,1),(2.57,.45),(4.95,.2)]; STAKLO=[(1,1),(2.32,.5),(4.25,.35),(6.6,.15)]
def snimi(n,duz,db,U):
    x=np.zeros(int(duz*48000)); [udar(x,*u) for u in U]; k=len(x)//4; x[-k:]*=np.linspace(1,0,k); x*=10**(db/20)/abs(x).max()
    subprocess.run([zvuk.ALAT,'zvuk','48000',f'{sys.argv[1]}/SFX{n}.kla'],input=(x*32767).round().astype('<i2').tobytes(),check=True)
snimi(20,.25,-17,[(.0,820,DRVO,60,1,.4),(.05,1100,DRVO,70,.5,.2)])
snimi(21,.32,-14,[(.0,300,DRVO,38,1,.8),(.012,150,DRVO,30,.7)])
snimi(22,.22,-17,[(.0,560,DRVO,80,.7,.8),(.055,430,DRVO,60,1,.6)])
snimi(23,.40,-17,[(.0,2100,STAKLO,34,1,.1),(.075,2350,STAKLO,40,.5),(.13,2250,STAKLO,44,.28)])
