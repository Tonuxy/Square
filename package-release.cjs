const fs=require("node:fs");
const exe="src-tauri/target/release/square-windows.exe",old="src-tauri/target/old";
const data=fs.readFileSync(exe);
if(!data.includes("app.square.launcher")||data.includes("app.square.qa")) throw Error("Unexpected build profile");
// Windows lets a running program be moved but not replaced, so Square.exe is always the new build.
fs.mkdirSync(old,{recursive:true});
for(const name of fs.readdirSync(old)) try { fs.unlinkSync(old+"/"+name) } catch {}
fs.copyFileSync(exe,old+"/next.exe");
const moved=old+"/"+Date.now()+".exe";
if(fs.existsSync("Square.exe")) fs.renameSync("Square.exe",moved);
try { fs.renameSync(old+"/next.exe","Square.exe") }
catch(error) { if(fs.existsSync(moved)) fs.renameSync(moved,"Square.exe"); throw error }
try { fs.unlinkSync(moved) } catch(error) { if(error.code!=="ENOENT") console.log("Square is still running the old build. Quit and reopen it.") }
console.log("Updated Square.exe");
