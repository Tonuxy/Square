# Windows x64. Run once on a build machine after tools/setup.ps1.
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
New-Item -ItemType Directory -Force qa,tools/bin |Out-Null
Invoke-WebRequest -UseBasicParsing https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip -OutFile qa/python.zip
if ((Get-FileHash qa/python.zip).Hash -ne '4ACBED6DD1C744B0376E3B1CF57CE906F9DC9E95E68824584C8099A63025A3C3'){ throw 'Python checksum mismatch' }
Expand-Archive qa/python.zip tools/bin -Force
$crt=Get-ChildItem 'C:/Program Files (x86)/Microsoft Visual Studio/*/*/VC/Redist/MSVC/*/x64/Microsoft.VC*.CRT/msvcp140.dll' |Sort-Object LastWriteTime -Descending |Select-Object -First 1
if(!$crt){throw 'Install Visual C++ x64 redistributable build components'}
Get-ChildItem $crt.DirectoryName -Filter *.dll|Copy-Item -Destination tools/bin -Force
foreach ($program in 'node.exe','ffmpeg.exe','ffprobe.exe'){ Copy-Item (Get-Command $program).Source tools/bin -Force }
$node=tools/bin/node.exe -p 'process.version'
Invoke-WebRequest -UseBasicParsing "https://raw.githubusercontent.com/nodejs/node/$node/LICENSE" -OutFile tools/node-license.txt
