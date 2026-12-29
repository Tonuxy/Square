from pathlib import Path
import tempfile, subprocess,sys,itertools
def test(inp,fmt):
    with tempfile.TemporaryDirectory(dir='qa') as root:
        output=Path(root).resolve()
        result=subprocess.run([sys.executable,'-I','-B','tools/convert.py',inp.resolve(),fmt,output],capture_output=True)
        if result.returncode:print('FAILED',inp,fmt,result.stdout[-150:],flush=True);return False
        return any(f.stat().st_size>0 for f in output.iterdir())
for group,initial in [('mp4 mov qt m4v avi gif','mp4'),('wav mp3 m4a ogg','wav'),('png jpg webp','png')]:
    def source(x):
        if x==initial:return Path('src-tauri/icons/icon.png') if x=='png' else Path('qa/inputs/test.'+x)
        return next(Path('qa/out'+x).glob('*.'+x))
    pairs=list(itertools.permutations(group.split(),2))
    print(group,sum(test(source(x),y) for x,y in pairs),'/',len(pairs),flush=True)
print('schem return',test(Path('qa/outschem/test.schem'),'litematic'))

