#!/usr/bin/env python3
"""Cita sifrovanu bazu pitanja igre "Imas li kefalo" (XOR kljuc od 33 bajta, jedan zapis = 33 bajta). kefalo.py KEFALO_DIR"""
import sys,collections
def baza(D):
    R=[]
    for g in 'ABC':
        d=open(f'{D}/Kefalo{g}/Pitanja/Pitanja.dat','rb').read(); R+=[(g,d[i:i+33]) for i in range(0,len(d),33)]
    M=set(b'0123456789ABCDEFGHMSTV+-*/:x.,\0'); K=[0]*33
    for j in range(11,33):
        # samo zapisi kojima niz jos traje (prethodni znaci nisu \0)
        L=[r for _,r in R if all(r[i]^K[i] for i in range(11 if j<22 else 22,j))]
        if not L: continue
        K[j]=max(range(256),key=lambda k:(sum((r[j]^k) in M for r in L)+.5*sum((r[j]^k)==0 for r in L)+.2*sum(chr(r[j]^k).isdigit() for r in L)))
    def niz(r,a,b):
        s=''
        for i in range(a,b):
            c=r[i]^K[i]
            if not c: break
            s+=chr(c)
        return s
    # broj pitanja: kolone 2 (nivo), 4 (grupa), 7 (redni broj), 9 i 10 (vreme) - kljuc iz imena slika
    return [(g,r,niz(r,11,22),niz(r,22,33)) for g,r in R]
if __name__=='__main__':
    for g,r,a,b in baza(sys.argv[1]): print(g,r[:11].hex(' '),repr(a),repr(b))
