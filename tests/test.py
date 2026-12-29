from pathlib import Path
import sys,subprocess,struct,json,wave
sys.path.insert(0,'tools/python')
import litemapy as l,gguf
p=Path('qa/inputs');p.mkdir(parents=True,exist_ok=False)
r=l.Region(0,0,0,2,2,2);r[0,0,0]=l.BlockState("minecraft:stone");r.as_schematic().save(str(p/'test.litematic'))
(p/'test.csv').write_text('name,x\nAb,2\n')
(p/'test.json').write_text('[{"amount":3}]')
(p/'test.ts').write_text('const a: number = 4')
(p/'test.md').write_text('# Hello\n\nA **test**')
h=json.dumps({'data':{'dtype':'F32','shape':[2],'data_offsets':[0,8]}}).encode()
(p/'test.safetensors').write_bytes(struct.pack('<Q',len(h))+h+bytes(8))
with wave.open(str(p/'test.wav'),'wb') as w:w.setparams((1,2,44100,0,'NONE',''));w.writeframes(bytes(44100))
subprocess.run(['ffmpeg','-loglevel','error','-y','-f','lavfi','-i','color=c=red:s=64x64:d=0.4',str(p/'test.mp4')])
for x,targets in {'wav':'mp3 ogg m4a opus','mp4':'mov qt m4v avi gif','md':'pdf docx','csv':'json','json':'csv','ts':'js','litematic':'schem schematic nbt','png':'jpg webp','safetensors':'gguf'}.items():
 for y in targets.split():
    out=Path('qa')/('out'+y);out.mkdir(exist_ok=False)
    assert not list(out.iterdir())
    src=p/('test.'+x) if x!='png' else Path('src-tauri/icons/icon.png')
    result=subprocess.run([sys.executable,'-I','-B','tools/convert.py',src.resolve(),y,out.resolve()],capture_output=True)
    print(x,y,result.returncode,result.stdout[-150:] if result.returncode else '',result.stderr[-200:],flush=True)
    assert result.returncode==0
    if y=='gguf' and not result.returncode:print(gguf.GGUFReader(out/'test.gguf').tensors[0].name)


