# Сборка Age of Tree для игроков (Windows): release-библиотека Rust → godot\bin\, экспорт в build\AgeOfTree\.
# Нужны шаблоны экспорта Godot 4.5.1 для Windows: лежат в D:\Godot\export_templates_4.5.1\templates\ (путь прописан
# в godot\export_presets.cfg, custom_template/*). Запуск из корня проекта:
#   .\tools\export_windows.ps1
param(
    [string]$Godot = 'C:\Users\Admin\Downloads\Godot_v4.5.1-stable_win64.exe\Godot_v4.5.1-stable_win64_console.exe',
    [switch]$SkipCargo
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$templates = 'D:\Godot\export_templates_4.5.1\templates\windows_release_x86_64.exe'
if (-not (Test-Path $templates)) {
    Write-Host "Нет шаблона экспорта Godot 4.5.1: $templates" -ForegroundColor Red
    Write-Host "Скачайте Godot_v4.5.1-stable_export_templates.tpz (GitHub godotengine, релиз 4.5.1-stable)"
    Write-Host "и распакуйте из него templates\windows_*.exe в D:\Godot\export_templates_4.5.1\templates\"
    exit 1
}
if (-not $SkipCargo) {
    Push-Location (Join-Path $root 'rust')
    cargo build --release
    if ($LASTEXITCODE -ne 0) { Pop-Location; throw 'cargo build --release не собрался' }
    Pop-Location
}
$bin = Join-Path $root 'godot\bin'
New-Item -ItemType Directory -Force $bin | Out-Null
Copy-Item (Join-Path $root 'target\release\age_of_tree.dll') $bin -Force
$out = Join-Path $root 'build\AgeOfTree'
if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory -Force $out | Out-Null
& $Godot --headless --path (Join-Path $root 'godot') --export-release 'Windows Desktop' (Join-Path $out 'AgeOfTree.exe')
if (-not (Test-Path (Join-Path $out 'AgeOfTree.exe'))) { throw 'экспорт не получился — смотрите вывод Godot выше' }
if (-not (Test-Path (Join-Path $out 'age_of_tree.dll'))) { Write-Host 'Внимание: рядом с exe нет age_of_tree.dll' -ForegroundColor Yellow }
Get-ChildItem $out | Select-Object Name, Length
# игрокам отдаём один файл — графический установщик (папка build\AgeOfTree остаётся промежуточной)
& (Join-Path $root 'tools\installer\build_installer.ps1')
Write-Host "Готово: build\AgeOfTree-0.1.0-beta-Setup.exe" -ForegroundColor Green
