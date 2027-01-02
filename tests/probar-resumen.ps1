$ErrorActionPreference = 'Stop'
$dir = Join-Path ([IO.Path]::GetTempPath()) ('navegador-resumen-' + [guid]::NewGuid())
[IO.Directory]::CreateDirectory($dir) | Out-Null
$archivo = Join-Path $dir 'muestras.csv'
try {
    @(
        [pscustomobject]@{etiqueta='Prueba'; privada_MiB=100; residente_MiB=150; cpu_sistema_pct=0}
        [pscustomobject]@{etiqueta='Prueba'; privada_MiB=120; residente_MiB=170; cpu_sistema_pct=2}
        [pscustomobject]@{etiqueta='Prueba'; privada_MiB=140; residente_MiB=190; cpu_sistema_pct=4}
        [pscustomobject]@{etiqueta='Prueba'; privada_MiB=160; residente_MiB=210; cpu_sistema_pct=6}
    ) | Export-Csv -LiteralPath $archivo -NoTypeInformation
    $r = & (Join-Path $PSScriptRoot '../scripts/resumir-mediciones.ps1') -Archivos $archivo
    if ($r.privada_mediana_MiB -ne 130 -or $r.privada_p95_MiB -ne 160 -or $r.cpu_mediana_pct -ne 4) {
        throw 'El resumen no coincide con las muestras conocidas.'
    }
    'Resumen de mediciones correcto.'
} finally {
    if (Test-Path -LiteralPath $archivo) { Remove-Item -LiteralPath $archivo }
    [IO.Directory]::Delete($dir, $false)
}
