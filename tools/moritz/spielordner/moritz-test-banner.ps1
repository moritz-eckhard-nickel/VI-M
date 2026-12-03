# moritz-test-banner.ps1
# Rotes Banner auf dem zweiten Bildschirm, solange der Autotest laeuft. Nimmt dem Spiel nie den
# Fokus (ShowWithoutActivation, WS_EX_NOACTIVATE). Liest jede Sekunde den Schritt aus -Status
# und schliesst sich, wenn -Status "ENDE" enthaelt oder die Datei fehlt.
param([string]$Status)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing @'
using System;
using System.Drawing;
using System.Windows.Forms;
public class MoritzBanner : Form {
    public Label Big = new Label();
    public Label Small = new Label();
    public MoritzBanner(Rectangle area) {
        FormBorderStyle = FormBorderStyle.None;
        StartPosition = FormStartPosition.Manual;
        Bounds = area;
        BackColor = Color.FromArgb(200, 0, 0);
        TopMost = true;
        ShowInTaskbar = false;
        Big.Dock = DockStyle.Fill;
        Big.TextAlign = ContentAlignment.MiddleCenter;
        Big.ForeColor = Color.White;
        Big.Font = new Font("Segoe UI", 64, FontStyle.Bold);
        Big.Text = "ACHTUNG - AUTOTEST LAEUFT\nMaus und Tastatur nicht anfassen";
        Small.Dock = DockStyle.Bottom;
        Small.Height = 120;
        Small.TextAlign = ContentAlignment.MiddleCenter;
        Small.ForeColor = Color.White;
        Small.Font = new Font("Segoe UI", 28, FontStyle.Regular);
        Controls.Add(Big);
        Controls.Add(Small);
    }
    protected override bool ShowWithoutActivation { get { return true; } }
    protected override CreateParams CreateParams {
        get { CreateParams p = base.CreateParams; p.ExStyle |= 0x08000000 | 0x00000080 | 0x00000008; return p; }
    }
}
'@
$screen = [System.Windows.Forms.Screen]::AllScreens | Where-Object { -not $_.Primary } | Select-Object -First 1
if (-not $screen) { exit 0 }   # nur ein Bildschirm: kein Banner, das Spielfenster bleibt frei
$form = New-Object MoritzBanner ($screen.Bounds)
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 1000
$timer.Add_Tick({
    if (-not (Test-Path -LiteralPath $Status)) { $form.Close(); return }
    $t = (Get-Content -LiteralPath $Status -Raw -ErrorAction SilentlyContinue)
    # Nur das genaue Schlusswort: "Ende der Cutscene" oder "Beende das Spiel" schliessen nicht.
    if ($t -and $t.Trim() -ceq 'ENDE') { $form.Close(); return }
    if ($t) { $form.Small.Text = $t.Trim() }
})
$timer.Start()
[System.Windows.Forms.Application]::Run($form)
