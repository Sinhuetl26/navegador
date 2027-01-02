param(
    [Parameter(Mandatory)][string[]]$Archivos,
    [string]$Salida
)

$ErrorActionPreference = 'Stop'
function Get-Percentil {
    param([double[]]$Valores, [double]$Fraccion)
    if ($Valores.Count -eq 0) { return $null }
    $ordenados = @($Valores | Sort-Object)
    if ($Fraccion -eq 0.5 -and $ordenados.Count % 2 -eq 0) {
        $mitad = $ordenados.Count / 2
        return [Math]::Round(($ordenados[$mitad - 1] + $ordenados[$mitad]) / 2, 2)
    }
    $indice = [Math]::Max(0, [Math]::Ceiling($Fraccion * $ordenados.Count) - 1)
    return [Math]::Round($ordenados[$indice], 2)
}
function Convertir-Medida {
    param([string]$Valor)
    return [double]::Parse($Valor, [Globalization.CultureInfo]::InvariantCulture)
}

$corridas = foreach ($archivo in $Archivos) {
    $filas = @(Import-Csv -LiteralPath $archivo)
    if ($filas.Count -lt 2) { throw "Se necesitan al menos dos muestras en $archivo" }
    $etiqueta = $filas[0].etiqueta
    if ($filas | Where-Object { $_.etiqueta -ne $etiqueta }) { throw "Etiquetas mezcladas en $archivo" }
    $privada = @($filas | ForEach-Object { Convertir-Medida $_.privada_MiB })
    $residente = @($filas | ForEach-Object { Convertir-Medida $_.residente_MiB })
    # La primera muestra carece de intervalo previo para calcular CPU.
    $cpu = @($filas | Select-Object -Skip 1 | ForEach-Object { Convertir-Medida $_.cpu_sistema_pct })
    [pscustomobject]@{
        etiqueta = $etiqueta; archivo = (Resolve-Path -LiteralPath $archivo).Path; muestras = $filas.Count
        privada_mediana_MiB = Get-Percentil $privada 0.5
        privada_p95_MiB = Get-Percentil $privada 0.95
        residente_mediana_MiB = Get-Percentil $residente 0.5
        cpu_mediana_pct = Get-Percentil $cpu 0.5
    }
}
if ($Salida) { $corridas | Export-Csv -LiteralPath $Salida -NoTypeInformation -Encoding utf8 }
$corridas
