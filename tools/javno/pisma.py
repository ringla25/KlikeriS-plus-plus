#!/usr/bin/env python3
"""Atlasi slova za sve sto igra pise sama i njihove sirine u src/slova.rs. Pisma su slobodna (OFL), izabrana da lice na natpise iz 2002:
RUKA Boogaloo (odgovori, naslovi), STRIP Comic Relief (BODOVI, VREME, dugmad), OPT Belleza (pitanja, saveti).   pisma.py IZLAZ_IMG"""
import sys,os
import numpy as np
from PIL import Image,ImageDraw,ImageFont
T=os.path.dirname(os.path.abspath(__file__)); O=sys.argv[1]; P=T+'/../pismo/'
Z=[chr(c) for c in range(32,127)]+list('čćšđžČĆŠĐŽ')+list('„“–…×÷•'); vel=84; cw,ch=int(vel*1.1),int(vel*1.34); asc=vel
# ime: (fajl, velicina, podebljanje, dodatni razmak)
PISMA={'RUKA':('Boogaloo-Regular.ttf',84,0,0),'STRIP':('ComicRelief-Bold.ttf',68,0,0),'OPT':('Belleza-Regular.ttf',80,1.3,2.5)}
KOR={}
for ime,(f,v,deb,raz) in PISMA.items():
    F=ImageFont.truetype(P+f,v); n=4; F4=ImageFont.truetype(P+f,v*n); im=Image.new('L',(16*cw,7*ch)); fali=[]
    prazno=bytes(F.getmask('\uffff')); K=[]
    for i,z in enumerate(Z):
        c=Image.new('L',(cw*n,ch*n)); d=ImageDraw.Draw(c); ima=z==' ' or bytes(F.getmask(z))!=prazno
        if ima: d.text((6*n,asc*n),z,font=F4,fill=255,anchor='ls',stroke_width=round(deb*n)); k=F.getlength(z)
        elif z=='Đ':                                                   # D sa crtom preko leve noge
            d.text((12*n,asc*n),'D',font=F4,fill=255,anchor='ls'); y=asc-round(v*.42); d.rounded_rectangle((3*n,y*n,34*n,(y+9)*n),2*n,fill=255); k=F.getlength('D')+6
        else: fali.append(z); d.text((6*n,asc*n),'•' if z in '×÷' else '-',font=F4,fill=255,anchor='ls'); k=F.getlength('-')
        im.paste(c.resize((cw,ch),Image.LANCZOS),(i%16*cw,i//16*ch)); K.append(round((k+raz)*64))
    if fali: print(ime,'nema',fali)
    A=np.asarray(im); Image.fromarray(np.dstack([np.full_like(A,255)]*3+[A])).save(f'{O}/FONT_{ime}.png',optimize=True); KOR[ime]=K
red='\n'.join(f'    {KOR[p]},' for p in PISMA)
open(T+'/../../src/slova.rs','w').write('''//! Sirine slova iz atlasa FONT_RUKA, FONT_STRIP i FONT_OPT. Pravi ga tools/javno/pisma.py; ne menjati rucno.
pub const EM: f32 = %d.0;
pub const CELIJA: (f32, f32) = (%d.0, %d.0);
/// prazan prostor levo od slova u celiji
pub const LEVO: f32 = 6.0;
pub const RUKA: usize = 0;
pub const STRIP: usize = 1;
pub const OPT: usize = 2;
#[rustfmt::skip]
const KORAK: [[u16; %d]; 3] = [
%s
];

/// Redni broj slova u atlasu; nepoznato je upitnik.
pub fn znak(c: char) -> usize {
    match c {
        ' '..='~' => c as usize - 32,
        _ => "čćšđžČĆŠĐŽ„“–…×÷•".chars().position(|x| x == c).map_or('?' as usize - 32, |i| 95 + i),
    }
}
pub fn korak(p: usize, z: usize) -> f32 {
    KORAK[p][z] as f32 / 64.0
}
/// Sirina teksta visine `v`.
pub fn sirina(p: usize, t: &str, v: f32) -> f32 {
    t.chars().map(|c| korak(p, znak(c))).sum::<f32>() * v / EM
}
/// Prelama tekst na redove ne sire od `w`.
pub fn redovi(p: usize, t: &str, v: f32, w: f32) -> Vec<String> {
    let mut o = vec![];
    for deo in t.split('\\n') {
        let mut r = String::new();
        for rec in deo.split(' ') {
            let novi = if r.is_empty() { rec.to_string() } else { format!("{r} {rec}") };
            if !r.is_empty() && sirina(p, &novi, v) > w {
                o.push(std::mem::replace(&mut r, rec.to_string()));
            } else {
                r = novi;
            }
        }
        o.push(r);
    }
    o
}
'''%(vel,cw,ch,len(Z),red))
