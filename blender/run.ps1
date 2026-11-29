# Запуск Python-скрипта в Blender без окна.
#   .\blender\run.ps1 blender\scripts\berserker.py
# Лог скрипта печатается в консоль и сохраняется в blender\logs\<имя>.log
param(
    [Parameter(Mandatory)][string]$Script,
    [int]$TimeoutSec = 900
)

$ErrorActionPreference = 'Stop'
$scriptPath = (Resolve-Path $Script).Path
$name = [IO.Path]::GetFileNameWithoutExtension($scriptPath)
$logDir = Join-Path $PSScriptRoot 'logs'
New-Item -ItemType Directory -Force $logDir | Out-Null
$log = Join-Path $logDir "$name.log"
$done = Join-Path $logDir "$name.done"
Remove-Item $log, $done -ErrorAction SilentlyContinue

# Blender из Microsoft Store: запуск только через алиас, напрямую из WindowsApps доступ запрещён.
$launcher = Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps\blender-launcher.exe'
if (-not (Test-Path $launcher)) {
    $cmd = Get-Command blender -ErrorAction SilentlyContinue
    if (-not $cmd) { throw 'Blender не найден (ни алиас Microsoft Store, ни PATH).' }
    $launcher = $cmd.Source
}

$blenderArgs = @('--background', '--factory-startup', '--python', (Join-Path $PSScriptRoot '_runner.py'), '--', $scriptPath, $log, $done) |
    ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } }
Start-Process -FilePath $launcher -ArgumentList $blenderArgs -WindowStyle Hidden

$sw = [Diagnostics.Stopwatch]::StartNew()
while (-not (Test-Path $done)) {
    if ($sw.Elapsed.TotalSeconds -gt $TimeoutSec) { throw "Таймаут $TimeoutSec с. Лог (если есть): $log" }
    Start-Sleep -Milliseconds 500
}
if (Test-Path $log) { Get-Content $log }
if ((Get-Content $done -Raw).Trim() -ne 'ok') { Write-Error "Скрипт завершился с ошибкой, см. $log"; exit 1 }

# Лист ключевых поз (системный Python с Pillow; внутри Blender Pillow нет)
$animDir = Join-Path $PSScriptRoot "renders\$name\anim"
if ((Test-Path $animDir) -and (Get-Command python -ErrorAction SilentlyContinue)) {
    python -P (Join-Path $PSScriptRoot 'contact_sheet.py') $animDir (Join-Path $PSScriptRoot "renders\$name\anim_sheet.png")
}
"Готово за {0:N1} с" -f $sw.Elapsed.TotalSeconds
