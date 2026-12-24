#!/usr/bin/env python3
"""Trazi slobodne fotografije na Wikimedia Commons i cuva po 5 kandidata sa podacima o autoru i licenci.
upotreba: trazi.py SPISAK IZLAZ_DIR [regex]"""
import sys,os,re,json,time,urllib.request,urllib.parse
from concurrent.futures import ThreadPoolExecutor
UA={'User-Agent':'KlikeriSlike/1.0 (non-commercial hobby script)'}
DOBRE=re.compile(r'^(public domain|pd|cc0|cc by(-sa)? [\d.]+|cc-by|cc by|no restrictions)',re.I)
def uzmi(u):
    for i in range(6):
        try: return urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=40).read()
        except urllib.error.HTTPError as e:
            if e.code==404: return b''
            time.sleep(min(int(e.headers.get('Retry-After') or 0),60) or 5*(i+1))
        except OSError: time.sleep(2*(i+1))
    return b''
def trazi(q,n):
    time.sleep(1); p=dict(action='query',format='json',generator='search',gsrsearch=q+' filetype:bitmap',gsrnamespace=6,gsrlimit=n,prop='imageinfo',iiprop='url|size|extmetadata',iiurlwidth=960)
    d=json.loads(uzmi('https://commons.wikimedia.org/w/api.php?'+urllib.parse.urlencode(p)) or b'{}')
    r=[]
    for s in sorted(d.get('query',{}).get('pages',{}).values(),key=lambda s:s['index']):
        i=s['imageinfo'][0]; m=i['extmetadata']; g=lambda k:re.sub(r'<[^>]+>|\s+',' ',m.get(k,{}).get('value','')).strip()
        if min(i['width'],i['height'])<480 or not DOBRE.match(g('LicenseShortName')): continue
        r.append(dict(naslov=s['title'],url=i.get('thumburl',i['url']),strana=i['descriptionurl'],autor=g('Artist')[:90],licenca=g('LicenseShortName'),w=i['width'],h=i['height']))
    return r
def posao(l):
    ime,*q=l.split('|'); K=[]
    if os.path.exists(f'{out}/{ime}.json') and json.load(open(f'{out}/{ime}.json')): return ime,'ima'
    time.sleep(1.5)
    for x in q:
        for c in trazi(x,12)[:3]:
            if c['url'] not in [k['url'] for k in K]: K.append(c)
    for i,c in enumerate(K):
        f=f'{out}/{ime}_{i}.jpg'; c['fajl']=f
        if not os.path.exists(f):
            b=uzmi(c['url']); time.sleep(1.2)
            if b: open(f,'wb').write(b)
    json.dump(K,open(f'{out}/{ime}.json','w'),ensure_ascii=False); return ime,len(K)
if __name__=='__main__':
    out=sys.argv[2]; os.makedirs(out,exist_ok=True); rx=sys.argv[3] if len(sys.argv)>3 else '.'
    L=[l for l in open(sys.argv[1]).read().split('\n') if l and re.match(rx,l)]
    with ThreadPoolExecutor(1) as e:
        for r in e.map(posao,L): print(*r,end='; ',flush=True)
