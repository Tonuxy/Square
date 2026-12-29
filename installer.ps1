$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
foreach ($file in 'bin/python.exe','bin/ffmpeg.exe','bin/ffprobe.exe','bin/node.exe','chunker/chunker-cli/chunker-cli.exe','typescript.cjs','legacy.json','python/PIL/Image.py'){
 if (!(Test-Path "tools/$file")) {throw "Missing converter component $file"}
}
New-Item -ItemType Directory -Force qa/crt | Out-Null
foreach ($dll in 'msvcp140.dll','vcruntime140.dll','vcruntime140_1.dll'){Copy-Item "tools/bin/$dll" qa/crt}
npm.cmd run release
if ($LASTEXITCODE) {throw 'Build failed'}
node_modules/.bin/tauri.cmd bundle --bundles nsis --config installer.json
if ($LASTEXITCODE) {throw 'Installer failed'}
$version = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
Copy-Item "src-tauri/target/release/bundle/nsis/Square_${version}_x64-setup.exe" Square-Setup.exe
Get-Item Square-Setup.exe | Select-Object Name,Length
