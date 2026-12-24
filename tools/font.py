#!/usr/bin/env python3
"""Cifre rezultata (AI uvecane) i atlasi slova. upotreba: font.py RES_DIR TMP IZLAZ_IMG"""
import sys,io,subprocess as sp,os
import numpy as np
from PIL import Image,ImageDraw,ImageFont
res,tmp,out=sys.argv[1:4]; os.makedirs(tmp+'/d',exist_ok=True); os.makedirs(tmp+'/e',exist_ok=True)
b=open(res+'/TFKLIKERIS.IListBrojac.Bitmap.bin','rb').read(); a=Image.open(io.BytesIO(b[28:134482])).convert('RGB')
for i in range(10):
    c=a.crop((i%4*42,i//4*50,i%4*42+42,i//4*50+50)); Image.fromarray(np.pad(np.asarray(c),((10,10),(10,10),(0,0)),'edge')).save(f'{tmp}/d/{i}.png')
sp.run(['/usr/share/upscayl/bin/upscayl-bin','-m','/usr/share/upscayl/models','-n','upscayl-standard-4x','-s','4','-i',tmp+'/d','-o',tmp+'/e'],check=True,stderr=sp.DEVNULL,stdout=sp.DEVNULL)
o=Image.new('RGB',(420*3,150))
for i in range(10): o.paste(Image.open(f'{tmp}/e/{i}.png').convert('RGB').crop((40,40,208,240)).resize((126,150),Image.LANCZOS),(i*126,0))
o.save(out+'/CIFRE.png')
# atlas: 16 kolona, bela slova sa providnoscu; prvo ASCII 32..126 pa nasa slova (isti redosled je u tekst.rs)
Z=[chr(c) for c in range(32,127)]+list('čćšđžČĆŠĐŽ')
for ime,f,vel in(('MONO','/usr/share/fonts/liberation/LiberationMono-Bold.ttf',96),('SANS','/usr/share/fonts/liberation/LiberationSans-Regular.ttf',72)):
    F=ImageFont.truetype(f,vel); cw,ch=int(vel*1.1),int(vel*1.3); im=Image.new('L',(16*cw,7*ch)); d=ImageDraw.Draw(im); asc=F.getmetrics()[0]
    for i,z in enumerate(Z): d.text((i%16*cw+4,i//16*ch+asc),z,font=F,fill=255,anchor='ls')
    A=np.asarray(im); Image.fromarray(np.dstack([np.full_like(A,255)]*3+[A])).save(f'{out}/FONT_{ime}.png')
    print(ime,vel,cw,ch,asc,[round(F.getlength(z)*64) for z in Z])
