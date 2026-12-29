$ErrorActionPreference='Stop'
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
$packages=@{}
Get-AppxPackage | ForEach-Object { if(!$_.IsFramework) { $packages[$_.PackageFamilyName]=$_ } }
$roots=@{}
Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Root -match '^[A-Za-z]:\\$' -and !$_.DisplayRoot } | ForEach-Object {
  Get-ChildItem -Path (Join-Path $_.Root 'XboxGames\*\Content\MicrosoftGame.config') -File -ErrorAction SilentlyContinue | ForEach-Object {
    try {
      [xml]$config=Get-Content -LiteralPath $_.FullName -Raw -Encoding UTF8
      $roots[[string]$config.Game.Identity.Name]=$_.DirectoryName
    }catch{}
  }
}
$games=foreach($app in Get-StartApps){
  if($app.AppID -notmatch '^([^!]+)!(.+)$'){continue}
  $p=$packages[$Matches[1]]
  if(!$p){continue}
  $root=$p.InstallLocation
  if(!$root){continue}
  $registered=$roots[$p.Name]
  $store=''
  $xbox=$false
  foreach($dir in @($root,$registered)){
    if(!$dir){continue}
    try {
      $cfg=Join-Path $dir 'MicrosoftGame.config'
      if(!(Test-Path -LiteralPath $cfg)){continue}
      [xml]$doc=Get-Content -LiteralPath $cfg -Raw -Encoding UTF8
      if($doc.Game.Identity.Name -ne $p.Name){continue}
      $xbox=$true
      if([string]$p.SignatureKind -eq 'Store' -and $doc.Game.StoreId -match '^[A-Z0-9]{12}$'){$store=[string]$doc.Game.StoreId}
      $root=$dir
      break
    }catch{}
  }
  $known=$p.Name -match 'Minecraft|Roblox|MicrosoftSolitaireCollection|CandyCrush|Asphalt|^Microsoft\.(Minesweeper|Mahjong|Jigsaw|Sudoku|Forza|Halo|AgeofEmpires|FlightSimulator)'
  if(!$xbox -and !$known){
    try{
      $manifest=Join-Path $root 'AppxManifest.xml'
      if(!(Select-String -LiteralPath $manifest -Pattern 'windows.gameExplorer|xboxlive|xboxservices|windows.gameList' -Quiet -ErrorAction Stop)){continue}
    } catch {continue}
  }
  $logo=''
  foreach($name in @('LargeLogo.png','GraphicsLogo.png','Logo.png','Assets\Square150x150Logo.png','Assets\Logo.png','StoreLogo.png')){
    $file=Join-Path $root $name
    if(Test-Path -LiteralPath $file -ErrorAction SilentlyContinue){$logo=$file;break}
  }
  [pscustomobject]@{name=$app.Name;target=$app.AppID;store=$store;logo=$logo;xbox=$xbox}
}
ConvertTo-Json -InputObject @($games) -Compress

