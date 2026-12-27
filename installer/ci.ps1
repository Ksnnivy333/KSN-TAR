# Run only in the temporary Windows VM created for a release.
param([Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:KSN_RUNNER_KIND -ne 'github-hosted') {
    throw 'Use this smoke test only on a GitHub-hosted Windows runner.'
}
function Invoke-SetupStep([string]$File, [string[]]$Options) {
    $proc = Start-Process -FilePath $File -ArgumentList $Options -WindowStyle Hidden -PassThru
    if (!$proc.WaitForExit(120000)) { throw "Timeout: $File" }
    if ($proc.ExitCode -ne 0) { throw "$File exited with $($proc.ExitCode)" }
}

$compiler = Join-Path $env:RUNNER_TEMP 'inno-6.7.4.exe'
$tools = Join-Path $env:RUNNER_TEMP 'inno-compiler'
Invoke-WebRequest -Uri 'https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe' -OutFile $compiler
if ((Get-FileHash $compiler -Algorithm SHA256).Hash -ne 'a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c') {
    throw 'Inno Setup hash mismatch'
}
$silent = @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-')
Invoke-SetupStep $compiler ($silent + @('/CURRENTUSER',('/DIR="{0}"' -f $tools)))
& (Join-Path $tools 'ISCC.exe') "/DAppVersion=$Version" "$PSScriptRoot\ksn-tar.iss"
if ($LASTEXITCODE) { throw 'Installer build failed' }

$setup = (Resolve-Path './ksn-tar-Setup-x64.exe').Path
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\ksn-tar_is1'
$dir = Join-Path $env:LOCALAPPDATA 'Programs\ksn-tar'
$app = Join-Path $dir 'ksn-tar.exe'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'ksn-tar\ksn-tar.lnk'
if ((Test-Path $dir) -or (Test-Path $key)) { throw 'Expected a clean runner' }

# Exercise both first install and reinstall. Do not start a desktop shell on the runner.
foreach ($pass in 1,2) {
    Invoke-SetupStep $setup ($silent + @('/LANG=es'))
    $entry = Get-ItemProperty $key
    if ($entry.DisplayName -ne 'ksn-tar' -or $entry.DisplayVersion -ne $Version) { throw 'Windows registration mismatch' }
    if (!(Test-Path $shortcut)) { throw 'Missing Start menu shortcut' }
    if ((Get-FileHash $app).Hash -ne (Get-FileHash './ksn-tar.exe').Hash) { throw 'Installed binary mismatch' }
    Write-Host "Installation $pass verified: $($entry.DisplayName) $($entry.DisplayVersion)"
}
$uninstaller = $entry.UninstallString.Trim('"')
if ((Split-Path $uninstaller) -ne $dir -or (Split-Path $uninstaller -Leaf) -notmatch '^unins\d+\.exe$') { throw 'Unexpected uninstaller path' }
Invoke-SetupStep $uninstaller $silent
for ($i=0; $i -lt 20 -and (Test-Path $app); $i++) { Start-Sleep -Seconds 1 }
if ((Test-Path $key) -or (Test-Path $app) -or (Test-Path $shortcut)) { throw 'Incomplete uninstall' }
Write-Host 'Windows uninstall entry, executable and Start shortcut removed.'
