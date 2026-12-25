#!/usr/bin/env python3
"""Vektorske slicice za mini igre: likovi, camac, brod i dvanaest motiva za parove.   sitnice.py IZLAZ_IMG"""
import sys,os,subprocess as sp
O=sys.argv[1]; C='stroke="#1c1030" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"'
def svg(ime,w,h,t,k=3):
    s=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">{t}</svg>'
    sp.run(['rsvg-convert','-w',str(w*k),'-h',str(h*k),'-o',f'{O}/{ime}.png'],input=s.encode(),check=True)
def lik(ime,koza,kosa,odelo,oblik,dod=''):
    svg(ime,64,64,f'<path d="M8 63Q10 47 32 47Q54 47 56 63Z" fill="{odelo}" {C}/>{oblik[0].format(k=kosa,C=C)}<ellipse cx="32" cy="31" rx="15" ry="17" fill="{koza}" {C}/>{oblik[1].format(k=kosa,C=C)}<circle cx="26" cy="31" r="2.2" fill="#1c1030"/><circle cx="38" cy="31" r="2.2" fill="#1c1030"/><path d="M25 39Q32 45 39 39" fill="none" {C}/>{dod}')
KR=('','<path d="M16 27Q15 11 32 11Q49 11 48 27Q42 18 32 20Q22 18 16 27Z" fill="{k}" {C}/>'); DU=('<path d="M14 50Q9 9 32 9Q55 9 50 50Q41 53 32 50Q23 53 14 50Z" fill="{k}" {C}/>','<path d="M17 29Q19 13 32 14Q45 13 47 29Q38 25 33 18Q27 26 17 29Z" fill="{k}" {C}/>')
RE=('<circle cx="11" cy="32" r="8" fill="{k}" {C}/><circle cx="53" cy="32" r="8" fill="{k}" {C}/>',KR[1])
lik('LIK_M1','#ffd9b0','#6a3a14','#2c78f0',KR); lik('LIK_Z1','#ffe0c0','#f0b818','#e83060',DU); lik('LIK_M2','#f0c090','#201820','#28b050',KR,f'<circle cx="26" cy="31" r="6" fill="none" {C}/><circle cx="38" cy="31" r="6" fill="none" {C}/>'); lik('LIK_Z2','#ffd9b0','#c8401c','#a040e8',RE)
svg('CAMAC',150,66,f'<path d="M4 20Q75 38 146 20Q138 58 112 60H38Q12 58 4 20Z" fill="#c87830" {C}/><path d="M12 34Q75 50 138 34M22 47Q75 60 128 47" fill="none" stroke="#7a4010" stroke-width="3"/><path d="M52 6L96 58" stroke="#f4d890" stroke-width="6" stroke-linecap="round"/>')
BR=f'<path d="M8 44H56L48 58H16Z" fill="#e83848" {C}/><path d="M31 6V42" {C}/><path d="M34 8Q56 24 54 40H34Z" fill="#fff6d0" {C}/><path d="M28 14Q12 28 12 40H28Z" fill="#8ad8ff" {C}/>'
svg('BROD',64,64,BR)
sr='M48 74C10 48 12 20 32 20C42 20 47 28 48 32C49 28 54 20 64 20C84 20 86 48 48 74Z'
M=[('#8ad8ff',f'<circle cx="48" cy="42" r="17" fill="#ffd820" {C}/>'+''.join(f'<path d="M48 14V6" transform="rotate({a} 48 42)" {C.replace("1c1030","e88a00")}/>' for a in range(0,360,45))),
('#ffd0e4',f'<path d="{sr}" fill="#f02848" {C}/>'),('#b8f0c8',f'<path d="M20 44Q46 14 70 44Q46 74 20 44Z" fill="#ff9020" {C}/><path d="M68 44L86 28V60Z" fill="#ff9020" {C}/><circle cx="34" cy="40" r="3.4" fill="#1c1030"/>'),
('#d8c8ff',f'<path d="M24 42H72V74H24Z" fill="#fff0c0" {C}/><path d="M16 44L48 14L80 44Z" fill="#e84030" {C}/><path d="M41 74V54H55V74Z" fill="#7a4a20" {C}/>'),
('#fff0a0',f'<path d="M48 26C28 14 18 34 26 54C32 72 42 74 48 70C54 74 64 72 70 54C78 34 68 14 48 26Z" fill="#e82838" {C}/><path d="M48 26Q48 14 56 8" fill="none" {C}/><path d="M50 18Q62 8 70 16Q60 24 50 18Z" fill="#38b848" {C}/>'),
('#c0e8ff',f'<path d="M12 44A36 32 0 0 1 84 44Q75 36 66 44Q57 36 48 44Q39 36 30 44Q21 36 12 44Z" fill="#a040e8" {C}/><path d="M48 42V68Q48 76 40 74" fill="none" {C}/>'),
('#a8ecff',f'<ellipse cx="48" cy="34" rx="20" ry="25" fill="#ff5090" {C}/><path d="M44 60H52L48 57Z" fill="#ff5090" {C}/><path d="M48 60Q42 68 50 76" fill="none" {C}/><path d="M38 24Q40 17 46 16" stroke="#fff" stroke-width="4" fill="none" stroke-linecap="round"/>'),
('#ffe0b0',f'<g transform="translate(16 10)">{BR}</g>'),('#ffe8f8',f'<path d="M42 50H54V76H42Z" fill="#9a5a20" {C}/><path d="M48 6L76 34H64L82 56H14L32 34H20Z" fill="#30b050" {C}/>'),
('#c8ffd8',f'<circle cx="48" cy="42" r="30" fill="#fff" {C}/><path d="M48 28L61 38L56 53H40L35 38Z" fill="#2a2040" {C}/><path d="M48 28V13M61 38L76 33M56 53L65 66M40 53L31 66M35 38L20 33" {C}/>'),
('#f0d0ff',f'<circle cx="30" cy="42" r="17" fill="#ffd020" {C}/><circle cx="30" cy="42" r="6" fill="#f0d0ff" {C}/><path d="M47 37H84V58H75V47H68V56H60V47H47Z" fill="#ffd020" {C}/>'),
('#2a3a90',f'<path d="M48 8L58 32L84 34L64 50L70 75L48 61L26 75L32 50L12 34L38 32Z" fill="#ffe840" {C}/>')]
for i,(b,t) in enumerate(M): svg(f'PAR_{i+1:02d}',96,84,f'<rect x="1.5" y="1.5" width="93" height="81" rx="9" fill="{b}" stroke="#fff" stroke-width="3"/>{t}')

def kliker(ime,boja):
    """po uzoru na klikere sa table prvog nivoa: siv stakleni kliker, kosi kapak, tamna crta i dva odsjaja dole desno"""
    from colorsys import rgb_to_hls,hls_to_rgb
    hx=lambda c:'#%02x%02x%02x'%tuple(int(max(0,min(255,v))) for v in c); mn=lambda k:hx([v*k for v in boja]); sv=lambda k:hx([v+(255-v)*k for v in boja])
    telo=('#a9c6de','#8db0cd','#719dbd','#8fb4d2') if ime=='T' else ('#a3b4c4','#8a9db1','#6d8198','#93a9c0')
    d=f'<defs><linearGradient id="t" x1=".2" y1="0" x2=".7" y2="1"><stop offset="0" stop-color="{telo[0]}"/><stop offset=".35" stop-color="{telo[1]}"/><stop offset=".65" stop-color="{telo[2]}"/><stop offset="1" stop-color="{telo[3]}"/></linearGradient><radialGradient id="r" cx=".56" cy=".45" r=".56"><stop offset=".8" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="{'#d4e8fa' if ime=='T' else '#42566c'}" stop-opacity=".6"/></radialGradient><radialGradient id="s"><stop offset=".25" stop-color="#fffaf2"/><stop offset="1" stop-color="#fff6ea" stop-opacity="0"/></radialGradient><clipPath id="c"><circle cx="46" cy="44.5" r="40.4"/></clipPath>'
    d+=f'<linearGradient id="g" x1="0" y1=".8" x2="1" y2=".3"><stop offset="0" stop-color="{mn(.42)}"/><stop offset=".3" stop-color="{mn(.86)}"/><stop offset=".6" stop-color="{mn(1)}"/><stop offset="1" stop-color="{sv(.18)}"/></linearGradient><linearGradient id="k" x1="0" y1=".6" x2="1" y2="0"><stop offset="0" stop-color="{mn(.10)}"/><stop offset=".55" stop-color="{mn(.24)}"/><stop offset="1" stop-color="{mn(.80)}"/></linearGradient></defs>'
    t=d+'<circle cx="53" cy="56" r="40.4" fill="#000" opacity=".34"/><g clip-path="url(#c)"><circle cx="46" cy="44.5" r="40.6" fill="url(#t)"/><circle cx="46" cy="44.5" r="40.6" fill="url(#r)"/>'
    if ime=='T': t+='<ellipse cx="18" cy="24" rx="20" ry="16" fill="url(#s)"/>'
    else:
        t+='<ellipse cx="13" cy="26" rx="12" ry="14" fill="url(#s)"/>'
        t+='<path d="M12 59C18 50 24 34 35 23C50 20 70 25 86 26C89 38 82 53 68 62C52 72 28 70 12 59Z" fill="url(#g)"/><path d="M12 59C18 50 24 34 35 23C50 20 70 25 86 26C70 29 52 29 40 34C31 39 22 50 12 59Z" fill="url(#k)"/>'
        t+=f'<path d="M22 53C34 45 48 50 60 45C70 41 78 36 86 29C80 41 70 48 58 50C46 52 34 49 22 53Z" fill="{mn(.13)}"/><path d="M14 60C30 70 52 71 66 62" fill="none" stroke="{sv(.45)}" stroke-width="1.6" opacity=".7"/>'
        t+='<circle cx="62.5" cy="55" r="5.4" fill="#fff"/><ellipse cx="74" cy="47" rx="4.4" ry="8" transform="rotate(16 74 47)" fill="#fff" opacity=".94"/>'
    svg('KLIK_'+ime,100,100,t+'</g>',4)
    if os.environ.get('VELIKI'): O_=globals()['O']; globals()['O']=os.environ['VELIKI']; svg('KLIK_'+ime,100,100,t+'</g>',10); globals()['O']=O_
for b,c in dict(R=(236,48,16),G=(20,250,10),B=(16,128,250),Y=(250,240,30),M=(214,64,250),T=(0,0,0)).items(): kliker(b,c)

import base64
def drustvo(ime,pod,rub,sen):
    """pet klikera u krug na dugmetu za igru u drustvu"""
    from math import sin,cos,pi
    sl=lambda b:base64.b64encode(open(f'{O}/KLIK_{b}.png','rb').read()).decode()
    t=f'<circle cx="{21+sen}" cy="{21+sen}" r="18" fill="#1c1040" opacity=".35"/><circle cx="21" cy="21" r="18" fill="{pod}" stroke="{rub}" stroke-width="1"/><path d="M8 13A16 16 0 0 1 31 9" fill="none" stroke="#fff" stroke-width="1.4" opacity=".6" stroke-linecap="round"/>'
    for i,b in enumerate('RGBYM'): a=-pi/2+i*2*pi/5; t+=f'<image x="{21+9.6*cos(a)-5.9:.2f}" y="{21+9.6*sin(a)-5.9:.2f}" width="12.6" height="12.6" href="data:image/png;base64,{sl(b)}"/>'
    svg(ime,42,42,t,6)
drustvo('UI_DUGMEDRUSTVO','#b0b4fa','#461482',1.2); drustvo('UI_ICODRUSTVO1','#fff046','#141400',1.8); drustvo('UI_ICODRUSTVO2','#ffe020','#141400',.6)
