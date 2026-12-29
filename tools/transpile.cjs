const fs=require('node:fs'),ts=require('./typescript.cjs')
const result=ts.transpileModule(fs.readFileSync(process.argv[2],'utf8'),{reportDiagnostics:true,compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}})
if(result.diagnostics.some(d=>d.category===ts.DiagnosticCategory.Error))process.exit(1)
fs.writeFileSync(process.argv[3],result.outputText,{flag:'wx'})

