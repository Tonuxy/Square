"""Local worker. One input, one new output directory, no shell or network."""
import sys, os, re, json, csv, shutil, tempfile, subprocess, zipfile, struct
from pathlib import Path
BASE = Path(__file__).resolve().parent
sys.path.insert(0, str(BASE / 'python'))
src, fmt, root = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
ext = src.suffix.lower()[1:]
dst = root / (src.stem + '.' + fmt)
def require(cond, msg):
    if not cond:
        raise ValueError(msg)
def tool(name):
    exe=BASE/'bin'/(name+'.exe')
    if not exe.exists(): exe=shutil.which(name+'.exe')
    require(exe, 'Install '+name+' and make it available on PATH.')
    return exe

def media(video):
    args = [tool('ffmpeg'),'-nostdin','-v','error','-n','-progress','pipe:1','-protocol_whitelist','file','-i',str(src),'-map_metadata','-1']
    probe = subprocess.run([tool('ffprobe'),'-v','error','-protocol_whitelist','file','-show_entries','format=duration','-of','csv=p=0',str(src)],capture_output=True)
    try: duration=float(probe.stdout)
    except ValueError: duration=0
    if fmt in video:
        args += ['-map','0:v:0','-map','0:a?','-vf','pad=ceil(iw/2)*2:ceil(ih/2)*2','-pix_fmt','yuv420p']
        if fmt=='avi': args+=['-c:v','mpeg4','-q:v','3','-c:a','libmp3lame']
        elif fmt=='webm': args+=['-c:v','libvpx-vp9','-c:a','libopus','-cpu-used','5']
        else: args+=['-c:v','libx264','-preset','veryfast','-crf','19','-c:a','aac','-f','mov' if fmt in ('mov','qt') else 'mp4' if fmt in ('mp4','m4v') else 'matroska']
    elif fmt=='gif':
        args+=['-an','-vf',"fps=15,scale='min(960,iw)':-1:flags=lanczos,split[a][b];[a]palettegen=stats_mode=single[p];[b][p]paletteuse=new=1",'-loop','0']
    else:
        codec={'mp3':'libmp3lame','wav':'pcm_s16le','flac':'flac','ogg':'libvorbis','m4a':'aac','aac':'aac','opus':'libopus'}[fmt]
        args+=['-vn','-map','0:a:0','-c:a',codec]
    with subprocess.Popen(args+[str(dst)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL) as proc:
        for line in proc.stdout:
            if duration>0 and line.startswith(b'out_time_us='):
                try: print(min(98,10+int(88*int(line.split(b'=')[1])/1e6/duration)))
                except ValueError: pass
    require(proc.returncode==0,'FFmpeg could not convert this stream. Check the codecs and audio tracks.')

def world():
    cli=BASE/'chunker/chunker-cli/chunker-cli.exe'
    require(src.is_dir() and (src/'level.dat').is_file() and re.fullmatch(r'(JAVA_|BEDROCK_R)[0-9_]+',fmt),'Choose a valid Minecraft world and edition.')
    require(not root.resolve().is_relative_to(src.resolve()),'Destination must be outside the source world.')
    def check(folder,names):
        for name in names:
            p=Path(folder)/name
            require(not (p.is_symlink() or p.is_junction()), 'World contains links. Select a self-contained copy.')
        return ['session.lock']
    with tempfile.TemporaryDirectory(dir=root) as work:
        source=Path(work)/'input'
        converted=Path(work)/'world'
        shutil.copytree(src,source,ignore=check)
        print(23)
        with subprocess.Popen([cli,'-i',source,'-o',converted,'-f',fmt],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=work) as proc:
            for line in proc.stdout:
                m=re.search(rb'(\d+(?:\.\d+)?)%',line)
                if m: print(min(88,23+int(float(m[1])*.65)))
        require(proc.returncode==0 and (converted/'level.dat').is_file(),'Chunker could not read this version or world. Close Minecraft and check the save.')
        print(90)
        archive=root/(src.name+('.mcworld' if fmt.startswith('BEDROCK') else '.zip'))
        with zipfile.ZipFile(archive,'x',zipfile.ZIP_DEFLATED) as z:
            for path in converted.rglob('*'):
                if path.is_file(): z.write(path,path.relative_to(converted))
        return archive

def structure():
    import litemapy as l, nbtlib as n
    if ext=='litematic':
        data=l.Schematic.load(str(src))
        regions=list(data.regions.values())
        require(len(regions)==1,'Export a single region from Litematica before converting.')
        r=regions[0]
        version=int(data.to_nbt()['MinecraftDataVersion'])
    else:
        r,version=l.Region.from_sponge_nbt(n.load(str(src)))
    print(40)
    if fmt=='litematic': r.as_schematic().save(str(dst))
    elif fmt=='schem': r.to_sponge_nbt(version).save(str(dst))
    elif fmt=='nbt': r.to_structure_nbt(version).save(str(dst))
    elif fmt=='schematic':
        mapping=json.loads((BASE/'legacy.json').read_text())['blocks']
        def normalized(s):
            name,_,props=s.partition('[')
            return name,tuple(sorted(props.rstrip(']').split(',')))
        table={normalized(v):tuple(map(int,k.split(':'))) for k,v in reversed(list(mapping.items()))}
        blocks,meta=[],[]
        for y in sorted(r.range_y()):
            for z in sorted(r.range_z()):
                for x in sorted(r.range_x()):
                    state=r[x,y,z].to_block_state_identifier()
                    entry=table.get(normalized(state))
                    require(entry and entry[0]<256,'A block has no exact legacy mapping. Use SCHEM instead.')
                    blocks.append(entry[0]);meta.append(entry[1])
        def arr(values): return n.ByteArray([v if v<128 else v-256 for v in values])
        obj=dict(Width=n.Short(abs(r.width)),Height=n.Short(abs(r.height)),Length=n.Short(abs(r.length)),Materials=n.String('Alpha'),Blocks=arr(blocks),Data=arr(meta),Entities=n.List[n.Compound](),TileEntities=n.List[n.Compound]())
        n.File(obj,root_name='Schematic',gzipped=True).save(str(dst))

def markdown():
    from markdown_it import MarkdownIt
    tokens=MarkdownIt().parse(src.read_text(encoding='utf-8-sig'))
    blocks=[]
    for i,t in enumerate(tokens):
        if t.type=='inline':
            prev=tokens[i-1]
            text=''.join(c.content if c.type not in ('hardbreak','softbreak') else '\n' for c in t.children if c.type!='html_inline')
            if i>=2 and tokens[i-2].type=='list_item_open':text='• '+text
            blocks.append((int(prev.tag[1]) if prev.type=='heading_open' else 0,text))
        if t.type in ('fence','code_block'): blocks.append((0,t.content))
    print(45)
    if fmt=='docx':
        from docx import Document
        doc=Document()
        for level,text in blocks:
            if level: doc.add_heading(text,level)
            else:doc.add_paragraph(text)
        doc.save(dst)
    else:
        from reportlab.platypus import SimpleDocTemplate,Paragraph,Spacer
        from reportlab.lib.styles import getSampleStyleSheet
        from reportlab.pdfbase import pdfmetrics
        from reportlab.pdfbase.ttfonts import TTFont
        from html import escape
        pdfmetrics.registerFont(TTFont('UI',str(Path(os.environ['WINDIR'])/'Fonts/segoeui.ttf')))
        styles=getSampleStyleSheet()
        story=[]
        for level,text in blocks:
            style=styles['Heading'+str(level) if level else 'BodyText']
            style.fontName='UI'
            story.extend([Paragraph(escape(text).replace('\n','<br/>'),style),Spacer(1,6)])
        SimpleDocTemplate(str(dst)).build(story or [Spacer(1,1)])

def tensors():
    import gguf, numpy as np
    # General GGUF data container, preserving original tensor names and types.
    with src.open('rb') as f:
        size=struct.unpack('<Q',f.read(8))[0]
        require(0<size<=100000000,'Invalid Safetensors header.')
        fields=json.loads(f.read(size))
    fields.pop('__metadata__',None)
    require(fields,'No tensors found.')
    writer=gguf.GGUFWriter(str(dst),'safetensors')
    writer.add_name(src.stem)
    dt={'F32':'<f4','F16':'<f2','F64':'<f8','I8':'i1','I16':'<i2','I32':'<i4','I64':'<i8','BF16':'<u2'}
    for idx,(key,t) in enumerate(fields.items()):
        dtype=t['dtype']
        require(dtype in dt and len(key.encode())<=64,'Unsupported tensor type or name longer than 64 bytes.')
        a,b=t['data_offsets']
        require(0<=a<b<=src.stat().st_size-size-8,'Invalid tensor range.')
        data=np.memmap(src,dtype=dt[dtype],mode='r',offset=size+8+a,shape=tuple(t['shape']) or (1,))
        require(data.nbytes==b-a,'Tensor size mismatch.')
        writer.add_tensor(key,data,raw_dtype=gguf.GGMLQuantizationType.BF16 if dtype=='BF16' else None)
    writer.write_header_to_file()
    writer.write_kv_data_to_file()
    writer.write_tensors_to_file()
    writer.close()

def main():
    print(8)
    video='mp4 mov qt m4v avi mkv webm'.split()
    audio='mp3 wav ogg m4a flac aac opus'.split()
    if src.is_dir():return world()
    if ext in ('png','jpg','jpeg','webp') and fmt in ('png','jpg','webp'):
        from PIL import Image,ImageOps
        with Image.open(src) as original:
            im=ImageOps.exif_transpose(original)
            if fmt=='jpg':
                rgba=im.convert('RGBA')
                im=Image.new('RGB',rgba.size,'white')
                im.paste(rgba,mask=rgba.getchannel('A'))
            print(55)
            im.save(dst,quality=95,lossless=fmt=='webp')
    elif (ext in video+['gif'] and fmt in video+audio+['gif']) or (ext in audio and fmt in audio):media(video)
    elif ext in ('litematic','schem') and fmt in ('schem','schematic','litematic','nbt'):structure()
    elif ext=='ts' and fmt=='js':
        subprocess.run([tool('node'),BASE/'transpile.cjs',src,dst],check=True)
    elif ext=='csv' and fmt=='json':
        with src.open(encoding='utf-8-sig',newline='') as f:
            reader=csv.DictReader(f)
            require(reader.fieldnames and len(set(reader.fieldnames))==len(reader.fieldnames),'CSV needs unique headers.')
            rows=list(reader)
            require(all(None not in row for row in rows),'CSV contains extra columns.')
            dst.write_text(json.dumps(rows,ensure_ascii=False,indent=2),encoding='utf-8')
    elif ext=='json' and fmt=='csv':
        rows=json.loads(src.read_text(encoding='utf-8-sig'))
        if isinstance(rows,dict):rows=[rows]
        require(isinstance(rows,list) and rows and all(isinstance(r,dict) for r in rows),'Use an object or array of objects.')
        with dst.open('x',encoding='utf-8-sig',newline='') as f:
            w=csv.DictWriter(f,fieldnames=list(dict.fromkeys(k for row in rows for k in row)))
            w.writeheader()
            for row in rows:w.writerow({k:json.dumps(v,ensure_ascii=False) if isinstance(v,(list,dict)) else v for k,v in row.items()})
    elif ext in ('md','markdown') and fmt in ('pdf','docx'):markdown()
    elif ext=='safetensors' and fmt=='gguf':tensors()
    else: raise ValueError('Unsupported input or output type.')
    return dst

try:
    output=main()
    require(output.is_file() and output.stat().st_size,'No data was produced.')
    print(100)
except Exception as e:
    if dst.is_file() and dst.parent==root:dst.unlink()
    print('ERROR '+(str(e) if isinstance(e,ValueError) else 'Could not convert this file ('+type(e).__name__+'). Check the format and local dependencies.').splitlines()[0][:200])
    sys.exit(1)

