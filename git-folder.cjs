// Copies the publishable source into ../Square-Git. It never commits or uploads anything.
const fs=require('node:fs'),path=require('node:path'),{execFileSync}=require('node:child_process')
const from=__dirname,to=path.resolve(from,'../Square-Git')
if(!fs.existsSync(to+'/.git'))throw Error('Clone https://github.com/Tonuxy/Square.git to '+to+' first')
const git=(cwd,...a)=>execFileSync('git',a,{cwd,encoding:'utf8',maxBuffer:1<<26}).split('\0').filter(Boolean)
// .gitignore keeps out builds, converters, tests' output and private sources.
const files=git(from,'ls-files','-coz','--exclude-standard').filter(f=>fs.existsSync(path.join(from,f))&&f.toLowerCase()!=='agents.md')
const wanted=new Map(files.map(f=>[f==='README.md'?'GUIDE.md':f,f]))
const own=new Set(['README.md','LICENSE']) // Written on GitHub, never replaced.
for(const [name,src] of wanted){
 if(/fern_|\.(exe|db|pfx|pem|key|env)$/i.test(name))throw Error('Refusing to publish '+name)
 if(own.has(name))continue
 fs.mkdirSync(path.dirname(path.join(to,name)),{recursive:true})
 fs.copyFileSync(path.join(from,src),path.join(to,name))
}
for(const old of git(to,'ls-files','-z'))if(!wanted.has(old)&&!own.has(old))fs.rmSync(path.join(to,old),{force:true})
console.log(wanted.size+' files ready in '+to)
