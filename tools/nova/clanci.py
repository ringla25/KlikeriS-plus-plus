#!/usr/bin/env python3
"""Zbirni upiti: slike iz clanaka na Vikipediji -> licence na Commons -> preuzimanje. Uz to i uvod clanka za proveru cinjenica.
upotreba: clanci.py SPISAK IZLAZ_DIR"""
import sys,os,re,json,time,urllib.parse
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from trazi import uzmi,DOBRE
def api(sajt,**p):
    time.sleep(1.5); return json.loads(uzmi(f'https://{sajt}/w/api.php?'+urllib.parse.urlencode(dict(action='query',format='json',redirects=1,**p))) or b'{}')
out=sys.argv[2]; os.makedirs(out,exist_ok=True); L=[l.split('|') for l in open(sys.argv[1]).read().split('\n') if l]
T={b:a for a,b in L}; imgs={}; uvod={}
for i in range(0,len(L),20):
    q=dict(titles='|'.join(b for a,b in L[i:i+20]),prop='images|pageimages|extracts',piprop='name',pilimit=50,imlimit=500,exintro=1,explaintext=1,exlimit=20); c={}
    while 1:
        d=api('en.wikipedia.org',**q,**c); Q=d.get('query',{}); ren={x['to']:x['from'] for x in Q.get('normalized',[])+Q.get('redirects',[])}
        for s in Q.get('pages',{}).values():
            t=s['title']
            while t not in T and t in ren: t=ren[t]
            if t not in T: print('?',s['title']); continue
            k=T[t]; z=imgs.setdefault(k,[])
            if s.get('pageimage'): z.insert(0,'File:'+s['pageimage'].replace('_',' '))
            z+=[x['title'] for x in s.get('images',[]) if re.search(r'\.(jpe?g|png|tiff?)$',x['title'],re.I)]
            if s.get('extract'): uvod[k]=s['extract']
        if 'continue' not in d: break
        c=d['continue']
imgs={k:list(dict.fromkeys(v)) for k,v in imgs.items()}
json.dump(uvod,open(out+'/uvod.json','w'),ensure_ascii=False); sve=sorted({x for v in imgs.values() for x in v[:9]}); info={}
for i in range(0,len(sve),50):
    d=api('commons.wikimedia.org',titles='|'.join(sve[i:i+50]),prop='imageinfo',iiprop='url|size|extmetadata',iiurlwidth=960); Q=d.get('query',{}); ren={x['to']:x['from'] for x in Q.get('normalized',[])+Q.get('redirects',[])}
    for s in Q.get('pages',{}).values():
        if 'imageinfo' not in s: continue
        j=s['imageinfo'][0]; m=j['extmetadata']; g=lambda k:re.sub(r'<[^>]+>|\s+',' ',m.get(k,{}).get('value','')).strip()
        if min(j['width'],j['height'])<420 or not DOBRE.match(g('LicenseShortName')): continue
        info[ren.get(s['title'],s['title'])]=info[s['title']]=dict(naslov=s['title'],url=j.get('thumburl',j['url']),strana=j['descriptionurl'],autor=g('Artist')[:90],licenca=g('LicenseShortName'))
print(len(imgs),'clanaka',len(sve),'slika',len(info),'slobodnih',flush=True)
for k in T.values():
    K=[dict(info[x]) for x in imgs.get(k,[]) if x in info][:4]
    for i,c in enumerate(K):
        f=c['fajl']=f'{out}/{k}_{i}.jpg'
        if not os.path.exists(f):
            b=uzmi(c['url']); b and open(f,'wb').write(b); time.sleep(.5)
    json.dump(K,open(f'{out}/{k}.json','w'),ensure_ascii=False); print(k,len(K),end='; ',flush=True)
