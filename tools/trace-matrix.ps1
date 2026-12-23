#Requires -Version 7.0
param(
    [switch]$Level2,
    [switch]$Level3,
    [switch]$Level4,
    [switch]$Level5,
    [string]$Game = $env:REMAINS_GAME,
    [string]$FFDec = "$PSScriptRoot/../extracted/ffdec/ffdec-cli.jar"
)
$ErrorActionPreference = 'Stop'
$Game = (Resolve-Path -LiteralPath $Game).Path
$FFDec = (Resolve-Path -LiteralPath $FFDec).Path
$swf = Join-Path $Game 'pfe.swf'
$oldOffset = $env:MATRIX_OFFSET
Push-Location "$PSScriptRoot/.."
try {
    if (([int][bool]$Level2 + [int][bool]$Level3 + [int][bool]$Level4 + [int][bool]$Level5) -gt 1) {throw 'Select a single level'}
    $feature = if ($Level5) {'level-five-reference'} elseif ($Level4) {'level-four-reference'} elseif ($Level3) {'level-three-reference'} else {'level-two-reference'}
    $folder = if ($Level5) {'extracted/matrix5'} elseif ($Level4) {'extracted/matrix4'} elseif ($Level3) {'extracted/matrix3'} elseif ($Level2) {'extracted/matrix2'} else {'extracted/matrix'}
    $options = @()
    if ($Level4) {$options += '--level4'}
    if ($Level5) {$options += '--level5'}
    if ($Level3) {$options += '--level3'}
    if ($Level2) {$options += '--level2'}
    $work = (New-Item -ItemType Directory -Force $folder).FullName
    $air = (New-Item -ItemType Directory -Force "$work/air").FullName
    $patch = (New-Item -ItemType Directory -Force "$work/patch").FullName
    python tools/air_matrix.py @options
    if ($LASTEXITCODE) {throw 'Failed to generate method inventory'}
    [xml]$xml = Get-Content -Raw -LiteralPath "$Game/application.xml"
    $xml.application.id = "local.Matrix$([guid]::NewGuid().ToString('N'))"
    $xml.application.initialWindow.content = 'probe.swf'
    $xml.application.initialWindow.visible = 'false'
    $xml.Save("$air/application.xml")
    'Remains level 1' | Set-Content "$air/sample.txt" -Encoding ascii -NoNewline
    Copy-Item tools/matrix.as.in "$patch/MainFE.as"
    & java -jar $FFDec -importScript $swf "$work/base.swf" $patch
    if ($LASTEXITCODE) {throw 'MainFE import failed'}
    # Res.getDate formats a fixed epoch timestamp in the AIR machine's local zone.
    $env:MATRIX_OFFSET = [string]([TimeZoneInfo]::Local.GetUtcOffset([DateTimeOffset]::FromUnixTimeMilliseconds(2)).TotalMinutes)
    if ($Level2 -or $Level3 -or $Level4 -or $Level5) {
        # The reference is used only to compare observations. Avoid optimizing
        # thousands of temporary dynamic expressions on each clean build.
        & cargo run --release --locked --config profile.release.package.remains-logic.opt-level=0 -p remains-import --example air_matrix --features remains-logic/$feature -- "$work/cases.txt" $swf "$work/base.swf" > "$work/reference.log"
        if ($LASTEXITCODE) {throw 'Reference capture failed'}
        $options += '--reference'
    }
    & cargo run --release --locked -p remains-import --example air_matrix -- "$work/cases.txt" $swf "$work/base.swf" > "$work/rust.log"
    if ($LASTEXITCODE) {throw 'AVM2 check or Rust capture failed'}
    $log = "$air/air.log"
    $probes = @('probe.swf')
    if ($Level5) { $probes += 'constructors.swf' }
    foreach ($probe in $probes) {
        $xml.application.initialWindow.content = $probe
        $xml.Save("$air/application.xml")
        $capture = "$air/$probe.log"
        $p = Start-Process -FilePath "$Game/adl64.exe" -WorkingDirectory $air -ArgumentList "-runtime `"$Game\runtimes\air\win64`" application.xml" -WindowStyle Hidden -PassThru -RedirectStandardOutput "$air/out.log" -RedirectStandardError $capture
        try {
            for ($i=0; $i -lt 240 -and !$p.HasExited; $i++) {
                Start-Sleep -Milliseconds 250
                if ((Get-Content $capture -Tail 6) -contains 'DONE') {break}
            }
        } finally {
            if (!$p.HasExited) {$p.Kill()}
            $p.WaitForExit()
        }
    }
    $probes | ForEach-Object { Get-Content -LiteralPath "$air/$_.log" } | Set-Content -LiteralPath $log
    $files = @($swf,"$work/cases.txt","$air/probe.swf",$log,"$work/rust.log")
    if ($Level2 -or $Level3 -or $Level4 -or $Level5) {$files += "$work/reference.log"}
    if ($Level5) { $files += "$air/constructors.swf" }
    Get-FileHash -LiteralPath $files | ConvertTo-Json | Set-Content "$work/hashes.json"
    python tools/air_matrix.py @options compare
    if ($LASTEXITCODE) {throw "Matrix failed. See $work/report.txt"}
} finally {
    $env:MATRIX_OFFSET = $oldOffset
    Pop-Location
}
