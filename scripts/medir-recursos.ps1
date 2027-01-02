param(
    [Parameter(Mandatory)][int]$ProcesoRaiz,
    [string]$Etiqueta = 'Navegador',
    [ValidateRange(1, 3600)][int]$DuracionSegundos = 60,
    [ValidateRange(1, 60)][int]$IntervaloSegundos = 2,
    [string]$DirectorioSalida = '.\benchmark-results'
)

$ErrorActionPreference = 'Stop'
if (!(Get-Process -Id $ProcesoRaiz -ErrorAction SilentlyContinue)) { throw 'El proceso raíz no existe.' }
New-Item -ItemType Directory -Force -Path $DirectorioSalida | Out-Null
$muestras = [Collections.Generic.List[object]]::new()
$anteriores = @{}
$reloj = [Diagnostics.Stopwatch]::StartNew()
$nucleos = [Environment]::ProcessorCount
do {
    $arbol = Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId
    $ids = [Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($ProcesoRaiz)
    do {
        $cambio = $false
        foreach ($p in $arbol) {
            if ($ids.Contains([int]$p.ParentProcessId) -and $ids.Add([int]$p.ProcessId)) { $cambio = $true }
        }
    } while ($cambio)
    $privada = 0L; $residente = 0L; $cpu = 0.0; $procesos = 0; $handles = 0L
    $ahora = $reloj.Elapsed.TotalSeconds
    $nuevos = @{}
    foreach ($id in $ids) {
        try {
            $p = Get-Process -Id $id -ErrorAction Stop
            $clave = "$id-$($p.StartTime.Ticks)"
            $tiempo = $p.TotalProcessorTime.TotalSeconds
            if ($anteriores.ContainsKey($clave)) {
                $previo = $anteriores[$clave]
                if ($ahora -gt $previo.instante) { $cpu += [Math]::Max(0, $tiempo - $previo.cpu) / ($ahora - $previo.instante) }
            }
            $nuevos[$clave] = @{ cpu = $tiempo; instante = $ahora }
            $privada += $p.PrivateMemorySize64; $residente += $p.WorkingSet64; $procesos++
            $handles += $p.HandleCount
        } catch { } # El proceso puede haber terminado entre ambas consultas.
    }
    $anteriores = $nuevos
    $muestras.Add([pscustomobject]@{
        etiqueta = $Etiqueta; segundos = [Math]::Round($ahora, 2); procesos = $procesos
        handles = $handles
        privada_MiB = [Math]::Round($privada / 1MB, 2)
        residente_MiB = [Math]::Round($residente / 1MB, 2)
        cpu_sistema_pct = [Math]::Round(100 * $cpu / $nucleos, 2)
    })
    if (!(Get-Process -Id $ProcesoRaiz -ErrorAction SilentlyContinue)) { break }
    if ($reloj.Elapsed.TotalSeconds -lt $DuracionSegundos) { Start-Sleep -Seconds $IntervaloSegundos }
} while ($reloj.Elapsed.TotalSeconds -lt $DuracionSegundos)
$nombre = ($Etiqueta -replace '[^a-zA-Z0-9_-]', '_') + '-' + (Get-Date -Format 'yyyyMMdd-HHmmss')
$muestras | Export-Csv -NoTypeInformation -Encoding utf8 -Path (Join-Path $DirectorioSalida "$nombre.csv")
[pscustomobject]@{
    etiqueta = $Etiqueta; muestras = $muestras.Count
    privada_media_MiB = [Math]::Round(($muestras | Measure-Object privada_MiB -Average).Average, 2)
    privada_max_MiB = ($muestras | Measure-Object privada_MiB -Maximum).Maximum
    residente_media_MiB = [Math]::Round(($muestras | Measure-Object residente_MiB -Average).Average, 2)
    handles_max = ($muestras | Measure-Object handles -Maximum).Maximum
} | Format-List
