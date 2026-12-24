#!/usr/bin/env python3
"""Animacije: AVI -> blago ciscenje -> 4x AI upscale + verno spajanje kadrova (spoji.cpp) -> KLV.
Bezbedno za prekid: gotovi fajlovi se preskacu.   upotreba: video.py ANIMA_DIR IZLAZ_DIR TMP_DIR"""
import sys,os,glob,subprocess as sp,shutil,time
from concurrent.futures import ThreadPoolExecutor
A,O,T=sys.argv[1:4]; ALATI=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../target/release/')
UP=['/usr/share/upscayl/bin/upscayl-bin','-m','/usr/share/upscayl/models','-n','upscayl-standard-4x','-s','4','-j','3:4:4']
os.makedirs(O,exist_ok=True)
def velicina(p):
    r=sp.check_output(['ffprobe','-v','error','-select_streams','v','-show_entries','stream=width,height,r_frame_rate','-of','csv=p=0',p],text=True).strip().split(',')
    assert r[2]=='15/1',(p,r); return int(r[0]),int(r[1])
def spakuj(ime,W,H,n,grupa):
    """kadrovi jedne animacije iz zajednicke grupe -> KLV"""
    izl=f'{O}/{ime}.klv'; d=f'{T}/{grupa}'; m=f'{T}/{grupa}_{ime}'
    for k in ('in','out'):
        os.makedirs(f'{m}/{k}')
        for i in range(1,n+1): os.rename(f'{d}/{k}/{ime}-{i:05d}.png',f'{m}/{k}/{i:05d}.png')
    sp.run([ALATI+'spoji',m+'/in',m+'/out',str(n),str(W),str(H),'0.25','0',izl+'.yuv'],stdout=sp.DEVNULL,check=True)
    with open(izl+'.yuv','rb') as f: sp.run([ALATI+'kltool','video',str(W),str(H),'15','5',izl+'.tmp'],stdin=f,check=True,stdout=sp.DEVNULL)
    os.remove(izl+'.yuv'); os.rename(izl+'.tmp',izl); shutil.rmtree(m)
# krace animacije dele jedno pokretanje modela (pokretanje kosta 3-4 s)
L=[]
for p in sorted(glob.glob(A+'/*.avi'),key=os.path.getsize):
    ime=os.path.basename(p)[:-4].upper()
    if not os.path.exists(f'{O}/{ime}.klv'): L.append((ime,p,*velicina(p)))
t0=time.time(); posl=[]; g=0
shutil.rmtree(T,ignore_errors=True)
with ThreadPoolExecutor(1) as ex:
    while L:
        d=f'{T}/g{g}'; os.makedirs(d+'/in'); os.makedirs(d+'/out'); G=[]; uk=0
        while L and uk<600 and (not G or L[0][2]==G[0][2]):
            ime,p,w,h=L.pop(0); mali=w==160
            sp.run(['ffmpeg','-v','error','-i',p,'-vf',('crop=154:123:3:4,' if mali else '')+'hqdn3d=1:1:2:2',f'{d}/in/{ime}-%05d.png'],check=True)
            n=len(glob.glob(f'{d}/in/{ime}-*.png')); uk+=n; G.append((ime,p,w,h,n))
        sp.run(UP+['-i',d+'/in','-o',d+'/out'],check=True,stdout=sp.DEVNULL,stderr=sp.DEVNULL)
        assert len(os.listdir(d+'/out'))==uk,(g,uk)
        for ime,p,w,h,n in G: posl.append(ex.submit(spakuj,ime,*((480,384) if w==160 else (1200,896)),n,f'g{g}'))
        print(f'grupa {g}: {len(G)} animacija, {uk} kadrova, ostalo {len(L)}, {time.time()-t0:.0f}s',flush=True); g+=1
        while sum(not f.done() for f in posl)>60: time.sleep(.2)
for f in posl: f.result()
print('GOTOVO',len(os.listdir(O)))
