#Requires -Version 7.0
param(
    [switch]$Level0,
    [switch]$Level1,
    [string]$Game = $env:REMAINS_GAME,
    [string]$FFDec = "$PSScriptRoot/../extracted/ffdec/ffdec-cli.jar"
)
$ErrorActionPreference = 'Stop'
if ($Level0 -and $Level1) {throw 'Choose one level'}
$Game = (Resolve-Path -LiteralPath $Game).Path
$work = Join-Path $PSScriptRoot "../extracted/trace-$([guid]::NewGuid().ToString('N'))"
$air = (New-Item -ItemType Directory -Path "$work/air" -Force).FullName
$patch = (New-Item -ItemType Directory -Path "$work/patch").FullName
$swf = Join-Path $Game 'pfe.swf'
Copy-Item -LiteralPath "$Game/Rooms" -Destination $air -Recurse
Copy-Item -Path "$Game/*.xml","$Game/texture*.swf","$Game/sound*.swf","$Game/sprite*.swf" -Destination $air
# A fresh application ID and SWF path isolate SharedObject slots.
[xml]$xml = Get-Content -Raw -LiteralPath "$Game/application.xml"
$xml.application.id = "local.MotionProbe$([guid]::NewGuid().ToString('N'))"
$xml.application.initialWindow.content = 'probe.swf'
$xml.application.initialWindow.visible = 'false'
$xml.Save("$air/application.xml")
& java -jar $FFDec -selectclass MainFE -export script "$work/base" $swf
if ($LASTEXITCODE) {throw 'MainFE export failed'}
$source = Get-Content -Raw -LiteralPath "$work/base/scripts/MainFE.as"
$hook = 'this.mainMenu = new MainMenu(this);'
if (!$source.Contains($hook)) {throw 'Unsupported MainFE'}
$source = $source.Replace($hook, "$hook addEventListener(Event.ENTER_FRAME, probe);")
if ($Level0 -or $Level1) {
    $source = $source.Replace('import fe.*;', 'import fe.*; import fe.loc.*; import fe.inter.*; import fe.serv.*; import fe.graph.*; import fe.weapon.*; import fe.rooms.*; import fe.unit.*;')
    if ($Level1) {
        $method = Get-Content -Raw -LiteralPath "$PSScriptRoot/level1.as.in"
    } else {
        $cases = (Get-Content -LiteralPath "$PSScriptRoot/level0.xml") -join ''
        $method = (Get-Content -Raw -LiteralPath "$PSScriptRoot/level0.as.in").Replace('LEVEL_ZERO_CASES', $cases)
    }
} else {
    $method = Get-Content -Raw -LiteralPath "$PSScriptRoot/probe.as.in"
}
$source.Insert($source.LastIndexOf('   }'), $method) | Set-Content "$patch/MainFE.as"
& java -jar $FFDec -importScript $swf "$air/probe.swf" $patch
if ($LASTEXITCODE) {throw 'MainFE import failed'}
$log = "$work/air.log"
$p = Start-Process -FilePath "$Game/adl64.exe" -WorkingDirectory $air -ArgumentList "-runtime `"$Game\runtimes\air\win64`" application.xml" -WindowStyle Hidden -PassThru -RedirectStandardOutput "$work/stdout.log" -RedirectStandardError $log
try {
    for ($i=0; $i -lt 240 -and !$p.HasExited; $i++) {
        Start-Sleep -Milliseconds 500
        if ((Get-Content $log -Tail 6) -contains 'DONE') {break}
    }
} finally {
    if (!$p.HasExited) {$p.Kill()}
    $p.WaitForExit()
}
$lines = Get-Content $log
if ($Level0 -or $Level1) {
    Write-Host "AIR log $log"
    if ($lines -match '^(ERROR|\w*Error:)' -or $lines -notcontains 'DONE') {throw "Incomplete capture. See $log"}
    $example = if ($Level1) {"level1"} else {"level0"}
    $fixture = if ($Level1) {"$PSScriptRoot/level1.as.in"} else {"$PSScriptRoot/level0.xml"}
    Get-FileHash $swf,$fixture,$log | ConvertTo-Json | Set-Content "$work/hashes.json"
    & cargo run --release --locked -p remains-import --example $example -- $Game $log
    if ($LASTEXITCODE) {throw "$example failed. See $log"}
    return
}
if ($lines -match '^ERROR' -or $lines -notcontains 'DONE' -or ($lines -match '^T ').Count -ne 2900 -or ($lines -match '^B ').Count -ne 640 -or ($lines -match '^R ').Count -ne 120) {
    throw "Incomplete capture. See $log"
}
Get-FileHash $swf,"$Game/Rooms/rooms_begin.xml",$log | ConvertTo-Json | Set-Content "$work/hashes.json"
Write-Host "AIR log $log"
& cargo run --release --locked -p remains-replay -- $Game $log
if ($LASTEXITCODE) {throw "Replay failed. See $log"}
