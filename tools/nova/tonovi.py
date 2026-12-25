#!/usr/bin/env python3
"""Tonovi novih mini-igara, odsvirani uzorcima pravih instrumenata iz zbirke FluidR3 (MIT): tacno, netacno i sest tonova marimbe.
tonovi.py FluidR3_GM.sf2 ZVUK_DIR"""
import sys,os,subprocess,tempfile,struct
import numpy as np
from scipy.io import wavfile
T=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[T,T+'/..']
import zvuk
SF,O=sys.argv[1:3]
def vlq(n):
    o=[n&127]
    while n>127: n>>=7; o.append(n&127|128)
    return bytes(o[::-1])
def midi(note):
    # note: (pocetak ms, trajanje ms, visina, jacina, instrument)
    d=[]; kan={}
    for a,t,v,j,i in note:
        c=kan.setdefault(i,len(kan)); d+=[(a+20,bytes([0x90|c,v,j])),(a+20+t,bytes([0x80|c,v,0]))]
    d+=[(0,bytes([0xC0|c,i])) for i,c in kan.items()]; d.sort(key=lambda x:x[0]); o=b'\0\xff\x51\x03'+(500000).to_bytes(3,'big'); p=0
    for a,b in d: o+=vlq(a-p)+b; p=a
    o+=vlq(1200)+b'\xff\x2f\0'
    return b'MThd'+struct.pack('>IHHH',6,0,1,500)+b'MTrk'+struct.pack('>I',len(o))+o
def ton(n,note,db,duz):
    with tempfile.TemporaryDirectory() as t:
        open(t+'/a.mid','wb').write(midi(note)); subprocess.run(['fluidsynth','-ni','-g','1','-r','48000','-o','synth.chorus.active=0','-o','synth.reverb.level=.25','-o','synth.reverb.room-size=.2','-F',t+'/a.wav',SF,t+'/a.mid'],check=True,capture_output=True)
        x=wavfile.read(t+'/a.wav')[1].astype(float).mean(1)
    p=np.flatnonzero(abs(x)>.01*abs(x).max())[0]; x=x[max(0,p-48):][:int(duz*48000)]; x[:24]*=np.linspace(0,1,24); k=len(x)//3; x[-k:]*=np.linspace(1,0,k)**1.5; x*=10**(db/20)/abs(x).max()
    subprocess.run([zvuk.ALAT,'zvuk','48000',f'{O}/SFX{n}.kla'],input=(x*32767).round().astype('<i2').tobytes(),check=True)
MAR,ZV,FAG=12,9,70
ton(29,[(0,200,76,95,ZV),(0,200,76,90,MAR),(110,400,83,95,ZV),(110,400,83,90,MAR)],-14,.75)
ton(30,[(0,130,51,90,FAG),(0,130,50,70,FAG),(170,260,46,90,FAG),(170,260,45,70,FAG)],-15,.62)
for i,v in enumerate((64,66,68,71,73,76)): ton(31+i,[(0,350,v,100,MAR),(0,300,v+12,34,ZV)],-13,.7)
