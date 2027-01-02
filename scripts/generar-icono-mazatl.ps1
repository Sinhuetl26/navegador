param(
    [string]$Destino = (Join-Path $PSScriptRoot '..\assets\navegador.ico')
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

function New-Puntos([double[]]$Coordenadas) {
    $puntos = [System.Collections.Generic.List[System.Drawing.PointF]]::new()
    for ($i = 0; $i -lt $Coordenadas.Length; $i += 2) {
        $puntos.Add([System.Drawing.PointF]::new($Coordenadas[$i], $Coordenadas[$i + 1]))
    }
    return ,$puntos.ToArray()
}

function New-ImagenMazatl([int]$Tamano) {
    $lienzo = [System.Drawing.Bitmap]::new(1024, 1024)
    $grafico = [System.Drawing.Graphics]::FromImage($lienzo)
    $ruta = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $fondo = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#202531'))
    $acento = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#83b7ff'))
    $claro = [System.Drawing.SolidBrush]::new([System.Drawing.ColorTranslator]::FromHtml('#c7d0df'))
    $pluma = [System.Drawing.Pen]::new([System.Drawing.ColorTranslator]::FromHtml('#83b7ff'), 2.5)
    try {
        $grafico.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $grafico.ScaleTransform(16, 16)
        $ruta.AddArc(0, 0, 32, 32, 180, 90)
        $ruta.AddArc(32, 0, 32, 32, 270, 90)
        $ruta.AddArc(32, 32, 32, 32, 0, 90)
        $ruta.AddArc(0, 32, 32, 32, 90, 90)
        $ruta.CloseFigure()
        $grafico.FillPath($fondo, $ruta)
        $grafico.FillPolygon($acento, (New-Puntos @(13,13,19,27,28,33,32,43,36,33,45,27,51,13,44,21,39,22,35,30,32,33,29,30,25,22,20,21)))
        $pluma.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
        $pluma.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
        $pluma.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
        $grafico.DrawLines($pluma, (New-Puntos @(13,13,17,23,11,19,8,12)))
        $grafico.DrawLines($pluma, (New-Puntos @(17,27,28,33,32,43,36,33,45,27)))
        $grafico.DrawLines($pluma, (New-Puntos @(51,13,47,23,53,19,56,12)))
        $grafico.FillPolygon($claro, (New-Puntos @(27,38,32,51,37,38,32,43)))
        $grafico.FillPolygon($acento, (New-Puntos @(15,29,25,32,29,39,20,36)))
        $grafico.FillPolygon($acento, (New-Puntos @(49,29,39,32,35,39,44,36)))
        $grafico.FillPolygon($fondo, (New-Puntos @(26,36,30,39,26,38)))
        $grafico.FillPolygon($fondo, (New-Puntos @(38,36,34,39,38,38)))
        $salida = [System.Drawing.Bitmap]::new($Tamano, $Tamano)
        $reduccion = [System.Drawing.Graphics]::FromImage($salida)
        try {
            $reduccion.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $reduccion.DrawImage($lienzo, 0, 0, $Tamano, $Tamano)
        } finally { $reduccion.Dispose() }
        return $salida
    } finally {
        $grafico.Dispose(); $lienzo.Dispose(); $ruta.Dispose()
        $fondo.Dispose(); $acento.Dispose(); $claro.Dispose(); $pluma.Dispose()
    }
}

$imagenes = [System.Collections.Generic.List[byte[]]]::new()
$tamanos = @(16, 24, 32, 48, 64, 128, 256)
foreach ($tamano in $tamanos) {
    $imagen = New-ImagenMazatl $tamano
    $memoria = [System.IO.MemoryStream]::new()
    try {
        $imagen.Save($memoria, [System.Drawing.Imaging.ImageFormat]::Png)
        $imagenes.Add($memoria.ToArray())
    } finally { $imagen.Dispose(); $memoria.Dispose() }
}
$archivo = [System.IO.File]::Create([System.IO.Path]::GetFullPath($Destino))
$escritor = [System.IO.BinaryWriter]::new($archivo)
try {
    $escritor.Write([uint16]0); $escritor.Write([uint16]1); $escritor.Write([uint16]$tamanos.Count)
    $posicion = 6 + 16 * $tamanos.Count
    for ($i = 0; $i -lt $tamanos.Count; $i++) {
        $dimension = [byte]($tamanos[$i] % 256)
        $escritor.Write($dimension); $escritor.Write($dimension)
        $escritor.Write([byte]0); $escritor.Write([byte]0)
        $escritor.Write([uint16]1); $escritor.Write([uint16]32)
        $escritor.Write([uint32]$imagenes[$i].Length); $escritor.Write([uint32]$posicion)
        $posicion += $imagenes[$i].Length
    }
    foreach ($imagen in $imagenes) { $escritor.Write([byte[]]$imagen) }
} finally { $escritor.Dispose(); $archivo.Dispose() }
