# From the project root, after starting the Firestore emulator using firebase.party.json.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
New-Item -ItemType Directory -Force qa | Out-Null
if (!$env:SQUARE_FERN_DIR) { throw 'Set SQUARE_FERN_DIR before building.' }
$previous = $env:TAURI_CONFIG
try {
    npm.cmd run build -- --mode party-qa
    if ($LASTEXITCODE) { throw 'QA frontend failed' }
    $policy = (Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).app.security.csp
    $policy = $policy.Replace('https://firestore.googleapis.com','http://127.0.0.1:8787')
    $suffix = [Guid]::NewGuid().ToString('N').Substring(0,8)
    foreach ($role in 'Party','Guest') {
        $env:TAURI_CONFIG = @{
            identifier = "app.square.qa.$($role.ToLower())$suffix"
            app = @{ security = @{ csp = $policy } }
        } | ConvertTo-Json -Compress -Depth 6
        cargo build --manifest-path src-tauri/Cargo.toml --release --locked
        if ($LASTEXITCODE) { throw 'QA application failed' }
        Copy-Item src-tauri/target/release/square-windows.exe "Square${role}QA.exe"
    }
} finally {
    $env:TAURI_CONFIG = $previous
}

