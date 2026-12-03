# moritz-shots.ps1: Solange das Spiel laeuft, alle 5 s ein Bild des Bildschirms mit dem Spiel.
#
#   .\moritz-shots.ps1            wartet auf das Spiel, nimmt auf, endet mit dem Spiel
#   -Every 5 -Tag "runde5"        Abstand in s, Kennung im Ordnernamen
#
# Die Bilder landen in E:\gta6\moritz-local\shots\<zeit>-<tag> (JPEG, ausserhalb jedes Repos:
# Regel 1, nichts davon wird committet). Gedacht zum Durchsehen nach Bildfehlern.
param([int]$Every = 5, [string]$Tag = 'spiel', [int]$WaitMinutes = 60)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$root = 'E:\gta6\moritz-local\shots'
$until = (Get-Date).AddMinutes($WaitMinutes)
function Get-Game { Get-Process victory -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1 }
while (-not ($g = Get-Game)) { if ((Get-Date) -gt $until) { 'kein Spiel'; return }; Start-Sleep -Seconds 2 }
$dir = Join-Path $root ((Get-Date -Format 'yyyyMMdd-HHmmss') + '-' + $Tag)
New-Item -ItemType Directory -Force $dir | Out-Null
$codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' }
$ep = New-Object System.Drawing.Imaging.EncoderParameters 1
$ep.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), 70L
$start = Get-Date
"Bilder nach $dir"
while ($g = Get-Game) {
    try {
        $b = [System.Windows.Forms.Screen]::FromHandle($g.MainWindowHandle).Bounds
        $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
        $gr = [System.Drawing.Graphics]::FromImage($bmp)
        $gr.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        $title = $g.MainWindowTitle -replace '.*VIctory-NVIDIA ', '' -replace '[^\w. ()-]', ''
        $name = '{0:0000}s {1}.jpg' -f ((Get-Date) - $start).TotalSeconds, $title
        $bmp.Save((Join-Path $dir $name), $codec, $ep)
        $gr.Dispose(); $bmp.Dispose()
    } catch { }
    Start-Sleep -Seconds $Every
    $g = $null
}
"fertig: $((Get-ChildItem $dir).Count) Bilder"
