# Arma el paquete portable de Windows en dist\: compila en release y deja
# simulador-planta-<versión>-windows-x64.zip (exe, LEEME.txt, LICENSE) con su SHA-256.
# No publica ni sube nada. Uso, desde la raíz del repositorio:
#   powershell -ExecutionPolicy Bypass -File scripts\empaquetar.ps1
# Con -TargetDir usa otra carpeta de compilación (la de `cargo --target-dir`).
param([string]$TargetDir = "target")

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "Versión $version"

cargo build -p brew-app --release --target-dir $TargetDir
if ($LASTEXITCODE -ne 0) { throw "la compilación falló" }

$name = "simulador-planta-$version-windows-x64"
$stage = Join-Path "dist" $name
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item (Join-Path $TargetDir "release\brew-app.exe") (Join-Path $stage "simulador-planta.exe")
if (Test-Path LICENSE) { Copy-Item LICENSE (Join-Path $stage "LICENSE.txt") }
$leeme = @"
Simulador de planta $version (preliminar)

Para abrirlo: descomprime esta carpeta donde quieras y abre simulador-planta.exe.
No hace falta instalar nada: el ejecutable trae todo lo que necesita.

Requisitos: Windows 10 (versión 1903 o más nueva) u 11, de 64 bits, con una tarjeta de video que maneje DirectX 10.1
(cualquier equipo de los últimos diez años).

Tus proyectos se guardan en %APPDATA%\brew-sim\workspace.db, no en esta carpeta:
puedes borrarla o reemplazarla por una versión nueva sin perderlos. Al abrir una
versión nueva, la base se actualiza sola y antes deja un respaldo junto a ella.
Los errores se anotan en %APPDATA%\brew-sim\brew-sim.log.

Todo corre en modo prueba: no hay hardware conectado. El modo real no es seguro
para operar una planta.

Si Windows muestra «Windows protegió tu PC», elige «Más información» y
«Ejecutar de todas formas»: el ejecutable aún no está firmado.

Licencia: Apache 2.0 (LICENSE.txt).
"@
Set-Content -Path (Join-Path $stage "LEEME.txt") -Value $leeme -Encoding utf8

$zip = Join-Path "dist" "$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip
$hash = (Get-FileHash -Algorithm SHA256 $zip).Hash.ToLower()
Set-Content -Path "$zip.sha256" -Value "$hash  $name.zip" -Encoding ascii

$exe = Get-Item (Join-Path $stage "simulador-planta.exe")
Write-Host ("Ejecutable: {0:N1} MiB" -f ($exe.Length / 1MB))
Write-Host "Paquete:    $((Resolve-Path $zip).Path)"
Write-Host "SHA-256:    $hash"
