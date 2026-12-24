#!/usr/bin/env python3
"""Priprema slika: vadi originalne BMP slike i resurse iz .exe, uvecava ih 4x lokalnim AI modelom,
vraca originalne boje (back-projection) i cuva kao PNG u 3x rezoluciji.
upotreba: slike.py pripremi|zavrsi  IGRA_DIR  RESURSI_DIR  BUILD_DIR  IZLAZ_DIR"""
import sys,os,io,glob,re,subprocess
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter,binary_closing,binary_opening
PAD=10; SC=3
def izvori(igra,res):
    r={}
    for p in glob.glob(igra+'/Slike/**/*',recursive=True):
        if p.lower().endswith('.bmp'):
            d,f=os.path.split(p); r[os.path.basename(d).upper()+'_'+os.path.splitext(f)[0].upper()]=p
    for p in glob.glob(res+'/TFKLIKERIS.*.Picture.Data.bin'):
        r['UI_'+p.split('.')[-4].upper()]=p
    return r
def ucitaj(p):
    b=open(p,'rb').read()
    if p.endswith('.bin'): b=b[b.index(b'BM'):]
    return Image.open(io.BytesIO(b)).convert('RGB')
def jedinice(igra,res):
    """(ime, slika) - plocice mozaika se spajaju u jednu sliku da nema savova"""
    iz=izvori(igra,res)
    for s in range(1,6):
        im=Image.new('RGB',(220,220))
        for k in range(16):
            n='N2_P0_00' if k==15 else f'N2_P{s}_{k+1:02d}'
            im.paste(ucitaj(iz[n]).resize((55,55)),((k%4)*55,(k//4)*55))
        yield f'MOZ_{s}',im
    for n,p in sorted(iz.items()):
        if re.match(r'N2_P[1-5]_',n): continue
        yield n,ucitaj(p)
def pripremi(a):
    n,im=a[0]; o=a[1]
    x=np.pad(np.asarray(im),((PAD,PAD),(PAD,PAD),(0,0)),'edge')
    Image.fromarray(x).save(f'{o}/in/{n}.png')
def verno(im,B):
    """Fotografije: AI ne sme da izmislja lice. Na kozi mesa pola stvarnog (rasciscenog) snimka, drugde malo."""
    w,h=im.size; a=np.asarray(im).astype(np.int32)
    k=(a[...,0]>>3<<10|a[...,1]>>3<<5|a[...,2]>>3).ravel(); _,c=np.unique(k,return_counts=True)
    if c.max()/k.size>.45 or len(c)<150: return B                    # tekst, tabele, crtezi na jednobojnoj podlozi
    r=subprocess.run(['ffmpeg','-v','error','-f','rawvideo','-pix_fmt','rgb24','-s',f'{w}x{h}','-i','-','-vf','format=yuv444p,nlmeans=s=3.5:p=5:r=11,format=rgb24','-f','rawvideo','-'],input=a.astype(np.uint8).tobytes(),stdout=subprocess.PIPE,check=True)
    c=np.frombuffer(r.stdout,np.uint8).reshape(h,w,3)
    O=np.asarray(Image.fromarray(c).resize((w*4,h*4),Image.BICUBIC)).astype(np.float32)
    O=O+(O-gaussian_filter(O,(2,2,0)))*.8
    yc=np.asarray(Image.fromarray(c).convert('YCbCr')).astype(int)
    boja=(np.abs(yc[...,1]-128)+np.abs(yc[...,2]-128)).mean()
    if boja<6: K=np.full((h,w),.55)                                    # crno-bela fotografija: nema boje koze
    else:
        K=(yc[...,2]>135)&(yc[...,2]<178)&(yc[...,1]>85)&(yc[...,1]<126)&(yc[...,0]>50)
        K=binary_closing(np.pad(binary_opening(K,iterations=1),8),iterations=6)[8:-8,8:-8]
        K=gaussian_filter(K.astype(np.float32),2)
    K=np.asarray(Image.fromarray(K.astype(np.float32)).resize((w*4,h*4),Image.BICUBIC)).clip(0,1)[...,None]
    q=.10+.45*K
    return B*(1-q)+O.clip(0,255)*q
def zavrsi(a):
    (n,im),o,izl=a
    w,h=im.size
    big=Image.open(f'{o}/x4/{n}.png').convert('RGB').crop((PAD*4,PAD*4,(PAD+w)*4,(PAD+h)*4))
    orig=np.asarray(im).astype(np.float32); B=np.asarray(big).astype(np.float32)
    for _ in range(2):
        low=B.reshape(h,4,w,4,3).mean((1,3))
        d=gaussian_filter(orig-low,(1.6,1.6,0),mode='nearest')
        D=np.stack([np.asarray(Image.fromarray(d[...,c]).resize((w*4,h*4),Image.BICUBIC)) for c in range(3)],-1)
        B=np.clip(B+D,0,255)
    if re.match(r'N[14]_S|MOZ_|N2_POK',n): B=verno(im,B)
    out=Image.fromarray((B+.5).astype(np.uint8)).resize((w*SC,h*SC),Image.LANCZOS)
    if n.startswith('MOZ_'):
        s=n[4]
        for k in range(15):
            x,y=(k%4)*55*SC,(k//4)*55*SC
            out.crop((x,y,x+55*SC,y+55*SC)).save(f'{izl}/N2_P{s}_{k+1:02d}.png')
    else: out.save(f'{izl}/{n}.png')
if __name__=='__main__':
    k,igra,res,o,izl=sys.argv[1:6]
    J=[j for j in jedinice(igra,res) if len(sys.argv)<7 or re.match(sys.argv[6],j[0])]; print(len(J),'slika')
    with ProcessPoolExecutor(8) as ex:
        if k=='pripremi': list(ex.map(pripremi,((j,o) for j in J),chunksize=16))
        else: list(ex.map(zavrsi,((j,o,izl) for j in J),chunksize=8))
