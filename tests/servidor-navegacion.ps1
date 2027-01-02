param([int]$Puerto = 18765)

# Servidor local para comprobar favicons y descargas sin servicios externos.
$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $Puerto)
$listener.Start()
try {
    while ($true) {
        $cliente = $listener.AcceptTcpClient()
        try {
            $cliente.ReceiveTimeout = 2000
            $flujo = $cliente.GetStream()
            $lector = [System.IO.StreamReader]::new($flujo, [System.Text.Encoding]::ASCII, $false, 1024, $true)
            $peticion = $lector.ReadLine()
            if (!$peticion) { continue }
            $cabeceras = @()
            while (($linea = $lector.ReadLine()) -and $linea.Length -gt 0) { $cabeceras += $linea }
            $ruta = ($peticion -split ' ')[1]
            $tipo = 'text/html; charset=utf-8'
            $extra = ''
            switch ($ruta) {
                '/icon.svg' {
                    $tipo = 'image/svg+xml'
                    $datos = [System.Text.Encoding]::UTF8.GetBytes('<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="32" height="32" rx="6" fill="#15b8a6"/><circle cx="16" cy="16" r="8" fill="white"/></svg>')
                }
                '/archivo' {
                    $tipo = 'application/octet-stream'
                    $extra = "Content-Disposition: attachment; filename=prueba-descarga.bin`r`n"
                    $datos = [byte[]]::new(1048576)
                }
                '/cookie/crear' {
                    $extra = "Set-Cookie: navegador_prueba=activo; Path=/; Max-Age=3600; HttpOnly; SameSite=Lax`r`n"
                    $datos = [Text.Encoding]::UTF8.GetBytes('<h1>Cookie de prueba creada</h1><a href="/cookie/leer">Comprobar cookie</a>')
                }
                '/cookie/leer' {
                    $presente = [bool]($cabeceras | Where-Object { $_ -match '^Cookie:.*\bnavegador_prueba=activo\b' })
                    $estado = if ($presente) { 'recibida' } else { 'ausente' }
                    $datos = [Text.Encoding]::UTF8.GetBytes("<h1>Cookie de prueba $estado</h1>")
                }
                '/media' {
                    $datos = [IO.File]::ReadAllBytes((Join-Path $PSScriptRoot 'media-local.html'))
                }
                '/escenarios' {
                    $datos = [IO.File]::ReadAllBytes((Join-Path $PSScriptRoot 'escenarios-locales.html'))
                }
                { $_ -in '/sesion/a', '/sesion/b' } {
                    $nombre = if ($ruta -eq '/sesion/a') { 'A' } else { 'B' }
                    $datos = [Text.Encoding]::UTF8.GetBytes("<!doctype html><meta charset=utf-8><title>Sesión $nombre</title><h1>Pestaña $nombre</h1><a href=/escenarios>Volver a escenarios</a>")
                }
                default {
                    $datos = [System.Text.Encoding]::UTF8.GetBytes('<!doctype html><meta charset="utf-8"><link rel="icon" href="/icon.svg"><title>Prueba local</title><h1>Prueba local</h1><a href="/archivo">Descargar archivo de prueba</a>')
                }
            }
            $cabecera = [System.Text.Encoding]::ASCII.GetBytes("HTTP/1.1 200 OK`r`nContent-Type: $tipo`r`nContent-Length: $($datos.Length)`r`n${extra}Connection: close`r`n`r`n")
            $flujo.Write($cabecera, 0, $cabecera.Length)
            for ($i = 0; $i -lt $datos.Length; $i += 16384) {
                $flujo.Write($datos, $i, [Math]::Min(16384, $datos.Length - $i))
                if ($ruta -eq '/archivo') { Start-Sleep -Milliseconds 25 }
            }
        } catch { Write-Verbose $_ } finally { $cliente.Dispose() }
    }
} finally { $listener.Stop() }
