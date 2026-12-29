import sys,subprocess,hashlib,zipfile
from pathlib import Path
sys.path.insert(0,'tools/python')
import nbtlib as n
p=Path('qa/world')
p.mkdir(parents=True,exist_ok=False)
(p/'region').mkdir(exist_ok=True)
file=p/'level.dat'
n.File({'Data':n.Compound({'DataVersion':n.Int(3465),'LevelName':n.String('Synthetic'),'version':n.Int(19133),'Version':n.Compound({'Id':n.Int(3465),'Name':n.String('1.20.1')})})},gzipped=True).save(str(file))
before=file.read_bytes()
out=Path('qa/worldout');out.mkdir(exist_ok=True)
subprocess.run([sys.executable,'-I','-B','tools/convert.py',p.resolve(),'BEDROCK_R21_20',out.resolve()],check=True)
assert file.read_bytes()==before
assert 'level.dat' in zipfile.ZipFile(out/'world.mcworld').namelist()
print("world ok")

