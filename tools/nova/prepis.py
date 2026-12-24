import whisper,sys,json,os,torch
os.environ.setdefault('HSA_OVERRIDE_GFX_VERSION','10.3.0')
m=whisper.load_model('large-v3-turbo',device='cuda'); O={}
for f in sys.argv[2:]:
    r=m.transcribe(f,language='sr',fp16=True,temperature=0,condition_on_previous_text=False); O[os.path.basename(f)[:-4]]=r['text'].strip(); print(os.path.basename(f)[:-4],round(r['segments'][-1]['end'],1) if r['segments'] else 0,r['text'].strip(),flush=True)
json.dump(O,open(sys.argv[1],'w'),ensure_ascii=False,indent=0)
