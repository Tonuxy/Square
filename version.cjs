// Run once per user-confirmed update, then build normally.
const fs = require('node:fs')
const version = process.argv[2]
if (!/^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/.test(version) ||
    version.split('.').some(n=> Number(n)>65535)) {
  throw Error('Confirm the update version and run node version.cjs X.Y.Z')
}
const packageVersion=/"name": "square",\s*"version": "(\d+\.\d+\.\d+)"/
const edits=[
 ['package.json',packageVersion],
 ['package-lock.json',new RegExp(packageVersion,'g'),2],
 ['src-tauri/tauri.conf.json',/"version": "(\d+\.\d+\.\d+)"/],
 ['src-tauri/Cargo.toml',/name = "square"\s*version = "(\d+\.\d+\.\d+)"/],
 ['src-tauri/Cargo.lock',/name = "square"\s*version = "(\d+\.\d+\.\d+)"/]
].map(([path,re,count=1])=>{
 const src=fs.readFileSync(path,'utf8')
 let changes=0
 const result=src.replace(re,(line,old)=>{changes++;return line.replace(old,version)})
 if(changes!==count)throw Error('Unexpected version metadata in '+path)
 return [path,result]
})
for(const [path,result] of edits)fs.writeFileSync(path,result)
console.log('Square '+version)

