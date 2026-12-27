#requires -Version 7.2
[CmdletBinding(DefaultParameterSetName='Build')]
param(
    [Parameter(ParameterSetName='Build')]
    [Parameter(ParameterSetName='SignOne')]
    [Parameter(ParameterSetName='Verify')]
    [ValidatePattern('^[0-9A-Fa-f]{40}$')]
    [string]$Huella,
    [Parameter(Mandatory, ParameterSetName='Verify')]
    [string[]]$Verificar,
    [Parameter(Mandatory, ParameterSetName='Check')]
    [switch]$Comprobar,
    [Parameter(Mandatory, ParameterSetName='SignOne')]
    [string]$FirmarArchivo
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Assert-Authenticode([string]$File, [string]$Expected) {
    $s = Get-AuthenticodeSignature -LiteralPath $File
    if ($s.Status -ne 'Valid') { throw "$File · $($s.Status)" }
    if ($s.SignerCertificate.Thumbprint -ne $Expected) { throw "Editor inesperado en $File" }
    if (!$s.TimeStamperCertificate) { throw "Sin sello de tiempo en $File" }
    Write-Host "Firma válida · $File · $($s.SignerCertificate.Subject)"
}

if ($PSCmdlet.ParameterSetName -eq 'Verify') {
    foreach ($path in $Verificar) {
        if (!$Huella) {
            $first = Get-AuthenticodeSignature -LiteralPath $path
            if ($first.Status -ne 'Valid') { throw "$path · $($first.Status)" }
            $Huella = $first.SignerCertificate.Thumbprint
        }
        Assert-Authenticode $path $Huella
    }
    return
}

$now = Get-Date
$eligible = @(Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert | Where-Object {
    $_.HasPrivateKey -and $_.NotBefore -le $now -and $_.NotAfter -gt $now -and
    $_.Subject -ne $_.Issuer -and $_.Verify() -and (!$Huella -or $_.Thumbprint -eq $Huella)
})
if (!$eligible.Count) { throw 'Falta un certificado de firma de código válido con clave privada en Cert:\CurrentUser\My.' }
if ($Comprobar) { $eligible | Select-Object Subject, Issuer, Thumbprint, NotAfter; return }
if (!$Huella -or $eligible.Count -ne 1) { throw 'Elige el certificado con -Huella. Usa -Comprobar para consultar los certificados disponibles.' }
$sign = (Get-Command signtool.exe -CommandType Application | Select-Object -First 1).Source
function Invoke-VerifiedSign([string]$File) {
    & $sign sign /sha1 $Huella /fd SHA256 /tr $stamp /td SHA256 $File
    if ($LASTEXITCODE) { throw "No se pudo firmar $File" }
    & $sign verify /pa /tw $File
    if ($LASTEXITCODE) { throw "Error de verificación de SignTool en $File" }
    Assert-Authenticode $File $Huella
}
$root = Split-Path $PSScriptRoot -Parent
$stamp = 'http://timestamp.digicert.com'
if ($PSCmdlet.ParameterSetName -eq 'SignOne') {
    # Inno Setup signs its temporary uninstaller before embedding and deleting it.
    Invoke-VerifiedSign $FirmarArchivo
    return
}
$iscc = (Get-Command ISCC.exe -CommandType Application | Select-Object -First 1).Source
$pwsh = Join-Path $PSHOME 'pwsh.exe'
$build = Join-Path $root ('target\sign-' + [guid]::NewGuid().ToString('N'))
$source = Join-Path $build 'source'
$out = Join-Path $build 'packages'
New-Item $source,$out -ItemType Directory -Force | Out-Null
$commit = git -C $root rev-parse --verify HEAD
if ($LASTEXITCODE) { throw 'Se requiere una copia Git del proyecto.' }
$archive = Join-Path $build 'sources.zip'
git -C $root archive --format=zip -o $archive HEAD
if ($LASTEXITCODE) { throw 'No se pudo preparar el código fuente del commit.' }
Expand-Archive -LiteralPath $archive -DestinationPath $source
Push-Location $source
try {
    $meta = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE) { throw 'No se pudo leer la versión.' }
    $version = ($meta.packages | Where-Object name -eq 'smooth-shell').version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Se requiere una versión estable.' }
    $target = Join-Path $build 'cargo'
    cargo test --locked --target-dir $target --profile fast -p smooth-core -p smooth-shell
    if ($LASTEXITCODE) { throw 'Fallaron las pruebas.' }
    cargo build --locked --target-dir $target --profile fast -p smooth-shell
    if ($LASTEXITCODE) { throw 'Falló la compilación.' }
    $app = Join-Path $source 'ksn-tar.exe'
    Copy-Item (Join-Path $target 'fast\ksn-tar.exe') $app
    Invoke-VerifiedSign $app

    # Inno Setup replaces $q with quotes and $f with the quoted path to each signing target.
    $tool = '/Sksnsign=$q{0}$q -NoProfile -NonInteractive -File $q{1}$q -Huella {2} -FirmarArchivo $f' -f $pwsh.Replace('$','$$'),$PSCommandPath.Replace('$','$$'),$Huella
    & $iscc "/DAppVersion=$version" '/DKsnSigned' $tool 'installer\ksn-tar.iss'
    if ($LASTEXITCODE) { throw 'Falló la firma de Inno Setup.' }
    $setup = Join-Path $source 'ksn-tar-Setup-x64.exe'
    Assert-Authenticode $setup $Huella
    $zip = Join-Path $out 'ksn-tar-Windows-x64.zip'
    Compress-Archive -Path ksn-tar.exe,Probar.cmd,Restaurar-barra.cmd,Bloquear-red.ps1,README.md,LICENSE,Cargo.toml,Cargo.lock,crates,rustfmt.toml,docs,installer -DestinationPath $zip
    $check = Join-Path $build 'check'
    Expand-Archive -LiteralPath $zip -DestinationPath $check
    if ((Get-FileHash $app).Hash -ne (Get-FileHash (Join-Path $check 'ksn-tar.exe')).Hash) { throw 'El ZIP contiene otro ejecutable.' }
    Copy-Item $app,$setup -Destination $out
    Copy-Item $app (Join-Path $out 'SmoothLocal.exe')
    Write-Host "Paquetes firmados · v$version · $commit · $out"
    Get-ChildItem $out -File | Get-FileHash -Algorithm SHA256
} finally {
    Pop-Location
}
