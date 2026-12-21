#Requires -Version 7.0
param(
    [string]$Game = $env:REMAINS_GAME,
    [string]$FFDec = "$PSScriptRoot/../extracted/ffdec/ffdec-cli.jar"
)
$ErrorActionPreference = 'Stop'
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
$method = Get-Content -Raw -LiteralPath "$PSScriptRoot/probe.as.in"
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
if ($lines -match '^ERROR' -or $lines -notcontains 'DONE' -or ($lines -match '^T ').Count -ne 2900 -or ($lines -match '^B ').Count -ne 640 -or ($lines -match '^R ').Count -ne 120) {
    throw "Incomplete capture. See $log"
}
Get-FileHash $swf,"$Game/Rooms/rooms_begin.xml",$log | ConvertTo-Json | Set-Content "$work/hashes.json"
Write-Host "AIR log $log"
& cargo run --release --locked -p remains-replay -- $Game $log
if ($LASTEXITCODE) {throw "Replay failed. See $log"}
