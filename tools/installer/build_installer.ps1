# Графический установщик Age of Tree (как в ShootIn): один Setup.exe с игрой внутри.
# Сначала соберите игру: .\tools\export_windows.ps1 (появится папка build\AgeOfTree\).
# Потом этот скрипт: .\tools\installer\build_installer.ps1
# Результат: build\AgeOfTree-<версия>-Setup.exe — его и отдаём игрокам. Компилятор C# (csc.exe) есть в Windows.
param(
    [string]$Version = '0.1.0-beta'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$game = Join-Path $root 'build\AgeOfTree'
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$icon = Join-Path $root 'godot\assets\icon\age_of_tree.ico'
$out = Join-Path $root "build\AgeOfTree-$Version-Setup.exe"

foreach ($f in 'AgeOfTree.exe', 'AgeOfTree.pck', 'age_of_tree.dll') {
    if (-not (Test-Path (Join-Path $game $f))) { throw "Нет $f в $game — сначала соберите игру (tools\export_windows.ps1)." }
}
if (-not (Test-Path $csc)) { throw "Не найден компилятор C#: $csc" }

$work = Join-Path $env:TEMP "AgeOfTree-installer-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Force $work | Out-Null
try {
    # 1. данные игры: все файлы папки build\AgeOfTree в один архив (в корне архива — без папок)
    $payload = Join-Path $work 'payload.zip'
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [System.IO.Compression.ZipFile]::Open($payload, 'Create')
    try {
        foreach ($f in Get-ChildItem $game -File) {
            [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $f.FullName, $f.Name, 'Optimal')
        }
    } finally { $zip.Dispose() }
    Write-Host ("данные игры: {0:N1} МБ" -f ((Get-Item $payload).Length / 1MB))

    # 2. сведения о файлах (название и версия в «Свойствах» установщика и деинсталлятора)
    $v4 = (($Version -replace '-.*', '') + '.0.0.0').Split('.')[0..3] -join '.'
    $utf8 = New-Object System.Text.UTF8Encoding($true)
    function Write-Info($path, $title) {
        $text = @"
using System.Reflection;
[assembly: AssemblyTitle("$title")]
[assembly: AssemblyProduct("Age of Tree")]
[assembly: AssemblyCompany("Age of Tree")]
[assembly: AssemblyVersion("$v4")]
[assembly: AssemblyFileVersion("$v4")]
static class BuildInfo { public const string Version = "$Version"; }
"@
        [System.IO.File]::WriteAllText($path, $text, $utf8)
    }
    $infoSetup = Join-Path $work 'InfoSetup.cs'
    $infoUninstall = Join-Path $work 'InfoUninstall.cs'
    Write-Info $infoSetup 'Установка Age of Tree'
    Write-Info $infoUninstall 'Удаление Age of Tree'

    $src = Join-Path $PSScriptRoot 'Setup.cs'
    $common = @('/nologo', '/codepage:65001', '/target:winexe', '/optimize+', "/win32icon:$icon",
        "/win32manifest:$(Join-Path $PSScriptRoot 'Setup.manifest')",
        '/r:System.dll', '/r:System.Windows.Forms.dll', '/r:System.Drawing.dll',
        '/r:System.IO.Compression.dll', '/r:System.IO.Compression.FileSystem.dll')

    # 3. деинсталлятор (кладётся в папку игры)
    $uninstall = Join-Path $work 'Uninstall.exe'
    $r = & $csc @common '/define:UNINSTALLER' "/out:$uninstall" $src $infoUninstall 2>&1
    if ($LASTEXITCODE -ne 0) { $r | Out-Host; throw 'не собрался деинсталлятор' }

    # 4. установщик: данные игры и деинсталлятор внутри него
    $r = & $csc @common "/resource:$payload,payload.zip" "/resource:$uninstall,uninstall.exe" "/out:$out" $src $infoSetup 2>&1
    if ($LASTEXITCODE -ne 0) { $r | Out-Host; throw 'не собрался установщик' }
} finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}
Write-Host ("Готово: {0} ({1:N1} МБ)" -f $out, ((Get-Item $out).Length / 1MB)) -ForegroundColor Green
