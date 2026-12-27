#!/usr/bin/env python3
"""Slicice tastera daljinskog i dzojstika za traku sa uputstvima: komande.py DATA"""
import sys
from PIL import Image,ImageDraw,ImageFont
S=4;N=96;F='/usr/share/fonts/TTF/DejaVuSans-Bold.ttf'
TAMNO=(52,10,92,255);BELO=(255,252,240,255);SIVO=(150,130,180,255);ZUTO=(255,206,40,255);CRV=(214,30,60,255)
def osnova(b=BELO,sir=N):
    i=Image.new('RGBA',(sir*S,N*S));d=ImageDraw.Draw(i);d.rounded_rectangle((3*S,3*S,(sir-3)*S,(N-3)*S),(N-6)//2*S,b,TAMNO,5*S);return i,d
def tekst(d,t,v,c=TAMNO,sir=N,dy=0):
    f=ImageFont.truetype(F,v*S);d.text((sir*S/2,N*S/2+dy*S),t,font=f,fill=c,anchor='mm')
def krst(dirke):
    i,d=osnova();c=N*S/2
    for n,(x,y) in {'L':(-1,0),'D':(1,0),'G':(0,-1),'O':(0,1)}.items():
        a,b=c+x*27*S,c+y*27*S;w=13*S
        # vrh strelice i dva ugla
        t=[(a+x*w,b+y*w),(a-x*w*.7+y*w,b-y*w*.7+x*w),(a-x*w*.7-y*w,b-y*w*.7-x*w)]
        d.polygon(t,fill=CRV if n in dirke else (214,204,226,255))
    d.ellipse((c-9*S,c-9*S,c+9*S,c+9*S),fill=(214,204,226,255));return i
o={'STRELICE':krst('LDGO'),'LD':krst('LD'),'GD':krst('GO'),'L':krst('L'),'D':krst('D'),'DOLE':krst('O'),'GORE':krst('G')}
i,d=osnova(ZUTO);tekst(d,'OK',38);o['OK']=i
i,d=osnova();c=N*S/2
d.arc((30*S,34*S,72*S,72*S),-90,90,TAMNO,8*S);d.line((28*S,38*S,52*S,38*S),TAMNO,8*S);d.line((40*S,68*S,52*S,68*S),TAMNO,8*S);d.polygon([(16*S,38*S),(34*S,22*S),(34*S,54*S)],fill=TAMNO);o['NAZAD']=i
i,d=osnova()
for y in (32,48,64): d.line((28*S,y*S,68*S,y*S),TAMNO,7*S)
o['MENI']=i
i,d=osnova();d.polygon([(26*S,28*S),(26*S,68*S),(56*S,48*S)],fill=TAMNO);[d.rectangle((x*S,29*S,(x+7)*S,67*S),TAMNO) for x in (58,70)];o['DALJE']=i
for n,b in {'A':(96,200,90,255),'B':(236,90,80,255),'X':(90,150,240,255),'START':BELO}.items():
    i,d=osnova(b);tekst(d,n if n!='START' else '☰',52 if n!='START' else 46);o['DZ_'+n]=i
for n,i in o.items(): i.resize((i.width//S,N),Image.LANCZOS).save(f'{sys.argv[1]}/nova/img/KOM_{n}.png')
