# Run after npm ci with Windows x64 Python 3.12. All files stay local to tools.
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
python.exe -m pip install --target python --disable-pip-version-check -r requirements.txt
if ($LASTEXITCODE) {throw 'Python dependencies failed'}
Copy-Item ../node_modules/typescript/lib/typescript.js typescript.cjs
Copy-Item ../node_modules/typescript/LICENSE.txt typescript-LICENSE.txt
Copy-Item ../node_modules/minecraft-data/minecraft-data/data/pc/common/legacy.json legacy.json
if (!(Test-Path chunker/chunker-cli/chunker-cli.exe)) {
    Invoke-WebRequest 'https://github.com/HiveGamesOSS/Chunker/releases/download/1.22.1/chunker-cli-windows-x86.zip' -OutFile chunker.zip
    if ((Get-FileHash chunker.zip).Hash -ne 'E1BDEC4F0343C90A62F0E16CFE4E156BE0D49866B398B10405F71AA05CE9B10F') {throw 'Invalid tool checksum'}
    Expand-Archive chunker.zip chunker
    Remove-Item -LiteralPath chunker.zip
}

