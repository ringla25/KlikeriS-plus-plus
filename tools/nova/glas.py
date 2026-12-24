"""Govor citaca za nova pitanja: OmniVoice (lokalno, na grafickoj) sa originalnim snimkom kao uzorkom glasa.
upotreba: glas.py WAV_DIR IZLAZ ZADACI.json   (zadaci: [[ime, tekst, uzorak, seme], ...])"""
import os,sys,json,time
os.environ.setdefault('HSA_OVERRIDE_GFX_VERSION','10.3.0')
import torch,numpy as np,scipy.io.wavfile as w
from omnivoice import OmniVoice
UZ={'A':('N1_P02_04','Proizvod je mleka. Pitak je, kiseo, a bez njega burek sigurno ne bi bio ono što jeste. Zove se...'),
'B':('N1_P05_02','Jedan od materijala bez koga nam je svakodnevni život nezamisliv je sigurno guma. Koji materijal se koristi da bi dobili prirodnu gumu?'),
'C':('N1_P01_03','Najpoznatiji je filmski tajni agent. Radi za englesku obaveštajnu službu i ima dozvolu za ubijanje. Ime mu je Džejms, a preziva se...'),
'D':('N1_P01_09','U bajkama lepe devojke veoma često ljube žabe. Kada se to desi, nekom magijom žabe se pretvore u...'),
'E':('N3_A01_17','Ako napravim brodić od papira i pustim ga u Veliku Moravu, on može da doplovi do Atlantskog okeana.')}
W,O,Z=sys.argv[1:4]; os.makedirs(O,exist_ok=True)
def ucitaj(n):
    sr,a=w.read(f'{W}/{n}.wav'); return torch.from_numpy(a.astype(np.float32)/32768)[None],sr
if __name__=='__main__':
    m=OmniVoice.from_pretrained(os.path.expanduser('~/.local/share/klikeri-glas/model'),device_map='cuda:0',dtype=torch.float16); P={}
    for n,(ime,t,u,s) in enumerate(json.load(open(Z))):
        if os.path.exists(f'{O}/{ime}.wav'): continue
        if u not in P: P[u]=m.create_voice_clone_prompt(ref_audio=ucitaj(UZ[u][0]),ref_text=UZ[u][1])
        torch.manual_seed(s); t0=time.time(); a=m.generate(text=t,language='sr',voice_clone_prompt=P[u],num_step=32)[0]; a=np.asarray(a,np.float32).reshape(-1)
        w.write(f'{O}/{ime}.wav',m.sampling_rate if hasattr(m,'sampling_rate') else 24000,a); print(ime,round(len(a)/24000,1),'s za',round(time.time()-t0,1),flush=True)
