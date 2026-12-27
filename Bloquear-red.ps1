#Requires -RunAsAdministrator
[CmdletBinding(SupportsShouldProcess)]
param([switch]$Quitar)
$ErrorActionPreference = 'Stop'
$program = Join-Path $PSScriptRoot 'SmoothLocal.exe'
$name = 'SmoothLocal-Portable-Block-Out'
$rule = Get-NetFirewallRule -Name $name -ErrorAction SilentlyContinue
if ($Quitar) {
    if ($rule -and $PSCmdlet.ShouldProcess($name, 'Quitar bloqueo')) {
        Remove-NetFirewallRule -Name $name
    }
    return
}
if (!(Test-Path -LiteralPath $program -PathType Leaf)) { throw "Falta $program" }
if ($rule) {
    $path = ($rule | Get-NetFirewallApplicationFilter).Program
    if ($path -ne $program) { throw "Regla existente para $path. Usa -Quitar antes de cambiar de ruta." }
}
if ($PSCmdlet.ShouldProcess($program, 'Bloquear conexiones salientes')) {
    if ($rule) {
        Set-NetFirewallRule -Name $name -Direction Outbound -Action Block -Profile Any -Enabled True
    } else {
        New-NetFirewallRule -Name $name -DisplayName 'SmoothLocal portable - bloquear salida' -Program $program -Direction Outbound -Action Block -Profile Any -Enabled True
    }
    Get-NetFirewallRule -Name $name -PolicyStore ActiveStore | Format-Table Name,Enabled,Direction,Action
}
