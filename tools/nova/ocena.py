"""slicnost glasa sa originalom (resemblyzer) i mere snimka. ocena.py WAV_DIR SNIMCI..."""
import sys,glob,os,numpy as np
from resemblyzer import VoiceEncoder,preprocess_wav
e=VoiceEncoder('cpu'); W=sys.argv[1]; em=lambda f:e.embed_utterance(preprocess_wav(f))
O={f'{n}':em(f'{W}/{n}.wav') for n in 'N1_P01_01 N1_P05_06 N1_P07_01 N4_P05_02 N4_P09_07 N1_P09_03 N3_A02_03 N3_A07_05 N1_P02_09 N4_P06_05'.split() if os.path.exists(f'{W}/{n}.wav')}
C=np.mean(list(O.values()),0); C/=np.linalg.norm(C)
print('original prema proseku:',{k:round(float(v@C),3) for k,v in O.items()})
for f in sys.argv[2:]: print(os.path.basename(f)[:-4],round(float(em(f)@C),3))
