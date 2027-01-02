$ErrorActionPreference = 'Stop'
$reserva = [Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback, 0)
$reserva.Start()
$puerto = $reserva.LocalEndpoint.Port
$reserva.Stop()
$powershell = (Get-Process -Id $PID).Path
$servidor = Join-Path $PSScriptRoot 'servidor-navegacion.ps1'
$proceso = Start-Process -FilePath $powershell -ArgumentList @('-NoProfile', '-File', ('"' + $servidor + '"'), '-Puerto', $puerto) -WindowStyle Hidden -PassThru
try {
    $base = "http://127.0.0.1:$puerto"
    $inicio = $null
    for ($i = 0; $i -lt 30 -and !$inicio; $i++) {
        if ($proceso.HasExited) { throw 'El servidor local terminó antes de iniciar.' }
        try { $inicio = Invoke-WebRequest -Uri "$base/escenarios" -TimeoutSec 2 -UseBasicParsing }
        catch { Start-Sleep -Milliseconds 100 }
    }
    if (!$inicio -or $inicio.Content -notmatch 'Abrir video 2') { throw 'No se cargó el panel de escenarios.' }
    foreach ($ruta in @('/sesion/a', '/sesion/b', '/media')) {
        $respuesta = Invoke-WebRequest -Uri "$base$ruta" -TimeoutSec 10 -UseBasicParsing
        if ($respuesta.StatusCode -ne 200 -or !$respuesta.Content) { throw "Respuesta vacía en $ruta" }
    }
    $descarga = Invoke-WebRequest -Uri "$base/archivo" -TimeoutSec 15 -UseBasicParsing
    if ($descarga.RawContentLength -ne 1048576 -or $descarga.Headers['Content-Disposition'] -notmatch 'attachment') {
        throw 'La descarga no tiene el tamaño o la disposición esperados.'
    }
    'Escenarios y descarga local correctos.'
} finally {
    if (!$proceso.HasExited) { Stop-Process -Id $proceso.Id; $proceso.WaitForExit() }
    $proceso.Dispose()
}
