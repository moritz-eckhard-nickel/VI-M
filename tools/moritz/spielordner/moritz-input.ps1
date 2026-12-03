# moritz-input.ps1: Eingaben aufnehmen und abspielen, als FPS-Tester.
#
# Von Hand (ein Fenster offen lassen, dann spielen):
#   F9   Aufnahme starten / stoppen (die Datei landet in .\inputs\rec-<zeit>.txt)
#   F8   Sync-Punkt in der Aufnahme: "hier ist das Spiel bereit" (z.B. Titelmenue da,
#        Spielszene geladen). Beim Abspielen wird dort gewartet, bis das Spiel wieder so
#        weit ist (Draws im Fenstertitel), und erst dann geht es weiter.
#   F10  die letzte Aufnahme abspielen (oder die mit -File)
#   F11  Abspielen abbrechen
#
# Parameter:
#   -Auto       Aufnahme startet von selbst, sobald das Spielfenster da ist
#   -Once       nach dem Stoppen der Aufnahme beenden (fuer moritz-autotest.ps1 -Record)
#   -PlayNow X  ohne Tasten: auf das Spielfenster warten, X abspielen, auswerten, beenden
#   -CloseGame  mit -PlayNow: danach das Spiel schliessen
#   -SaveName   wird in die Aufnahme geschrieben (welcher Schnappschuss, moritz-save.ps1)
#   -Tag        Kennung fuer die Ergebnisse (z.B. "4.1 performance")
#   -RecordKey / -PlayKey / -StopKey / -SyncKey   andere Tasten, z.B. -RecordKey U
#
# Alle 2 s wird der FPS-Wert aus dem Fenstertitel gelesen (Victory schreibt ihn jede
# Sekunde: "VIctory-NVIDIA 12 fps 80.1 ms/frame 2800 draws/frame"). Beim Aufnehmen
# landen die Werte als Referenz in der Aufnahme, beim Abspielen in inputs\run-<zeit>.csv
# neben dem Referenzwert derselben Stelle. Danach kommt die Auswertung (2-s-Werte und die
# 5-s-Zeilen des Logs) nach inputs\results.txt.
#
# Das Spiel ist nicht deterministisch: Gleiche Eingaben laufen nur vom selben Spielstand
# aus gleich (moritz-save.ps1) und am besten auf kurzen, einfachen Wegen. Nichts davon
# (Aufnahmen, Ergebnisse) wird committet.
param(
    [switch]$Auto,
    [switch]$Once,
    [string]$File,
    [string]$PlayNow,
    [switch]$CloseGame,
    [string]$SaveName = '',
    [string]$Tag = '',
    [string]$RecordKey = 'F9',
    [string]$PlayKey = 'F10',
    [string]$StopKey = 'F11',
    [string]$SyncKey = 'F8',
    [switch]$CompileOnly
)
$ErrorActionPreference = 'Stop'
$dir = Join-Path $PSScriptRoot 'inputs'
New-Item -ItemType Directory -Force $dir | Out-Null
Add-Type -AssemblyName System.Windows.Forms
function Get-Vk([string]$k) { [int][System.Windows.Forms.Keys]::Parse([System.Windows.Forms.Keys], $k, $true) }

$src = @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;

// Statusfenster auf dem zweiten Bildschirm: immer oben, nimmt dem Spiel nie den Fokus.
public class MoritzStatus : Form
{
    public Label Text1 = new Label();
    Screen screen;
    public MoritzStatus()
    {
        FormBorderStyle = FormBorderStyle.None;
        BackColor = System.Drawing.Color.FromArgb(18, 18, 22);
        ForeColor = System.Drawing.Color.White;
        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = false;
        TopMost = true;
        Text1.Dock = DockStyle.Fill;
        Text1.Font = new System.Drawing.Font("Consolas", 15f);
        Text1.Padding = new Padding(18);
        Controls.Add(Text1);
        screen = Screen.PrimaryScreen;
        foreach (Screen s in Screen.AllScreens) if (!s.Primary) { screen = s; break; }
        Place();
    }
    public void Place()
    {
        System.Drawing.Rectangle a = screen.WorkingArea;
        int w = Math.Min(760, a.Width), h = Math.Min(620, a.Height);
        System.Drawing.Rectangle want = screen.Primary
            ? new System.Drawing.Rectangle(a.Right - w, a.Top, w, h)       // nur ein Bildschirm: oben rechts
            : new System.Drawing.Rectangle(a.Left + (a.Width - w) / 2, a.Top + (a.Height - h) / 2, w, h);
        if (Bounds != want) Bounds = want;
        if (!TopMost) TopMost = true;
    }
    protected override bool ShowWithoutActivation { get { return true; } }
    protected override CreateParams CreateParams
    {
        get { CreateParams p = base.CreateParams; p.ExStyle |= 0x08000000 | 0x00000080 | 0x00000008; return p; } // NOACTIVATE, TOOLWINDOW, TOPMOST
    }
    protected override void WndProc(ref Message m)
    {
        if (m.Msg == 0x0021) { m.Result = (IntPtr)3; return; }   // WM_MOUSEACTIVATE: MA_NOACTIVATE
        base.WndProc(ref m);
    }
}

// Abschnitte des Spiels aus den Draws im Fenstertitel: 0 Ladebild (<= 5), 1 Menue/Logo
// (< 100), 2 Szene/Cutscene. Ein Wechsel gilt, wenn der neue Abschnitt 1,5 s steht; als
// Sync-Punkt zaehlt er, wenn er in eine Szene fuehrt (oder vom Ladebild ins Menue) und der
// Abschnitt davor mindestens 3 s dauerte. Aufnahme und Abspielen sehen dieselben Wechsel.
public class MoritzPhases
{
    public static int Of(double draws) { return draws <= 5 ? 0 : draws < 100 ? 1 : 2; }
    public static string Name(int p) { return p == 0 ? "Ladebild" : p == 1 ? "Menue/Logo" : p == 2 ? "Szene" : "?"; }
    int stable = -1, cand = -1; long stableSince, candSince, sceneEnded = -1; double candDraws;
    public readonly List<long[]> Seen = new List<long[]>();   // [Zeit des Beginns, Abschnitt, Draws]
    public int Current { get { return stable; } }
    public void Update(long now, double[] c)
    {
        if (c == null) return;
        int p = Of(c[3]);
        if (p != cand) { cand = p; candSince = now; candDraws = c[3]; }
        if (cand != stable && now - candSince >= 1500)
        {
            // In eine Szene: mindestens 3 s keine Szene davor (Lade- und Menuebilder zusammen).
            // Ins Menue: mindestens 3 s Ladebild davor.
            bool sync = stable >= 0 && (cand == 2 ? sceneEnded >= 0 && candSince - sceneEnded >= 3000
                                                   : cand == 1 && stable == 0 && candSince - stableSince >= 3000);
            if (sync) lock (Seen) Seen.Add(new long[] { candSince, cand, (long)candDraws });
            if (stable == 2 || stable == -1) sceneEnded = candSince;
            stable = cand; stableSince = candSince;
        }
    }
    public int Count { get { lock (Seen) return Seen.Count; } }
    public long[] At(int i) { lock (Seen) return i < Seen.Count ? Seen[i] : null; }
}

public class MoritzInput : NativeWindow
{
    MoritzPhases phases = new MoritzPhases();
    Thread phaseThread;
    volatile bool tracking;
    volatile string waitInfo = "";
    // Messfenster ab einer "R"-Zeile (Benchmark: erst messen, wenn die Szene steht und gelaufen wird).
    DateTime measureFromUtc = DateTime.MinValue;
    long measureFromRec = long.MinValue;

    void StartPhases(Func<long> time)
    {
        phases = new MoritzPhases();
        tracking = true;
        MoritzPhases mine = phases;
        phaseThread = new Thread(delegate ()
        {
            while (tracking) { mine.Update(time(), Caption()); Thread.Sleep(250); }
        });
        phaseThread.IsBackground = true; phaseThread.Start();
    }

    void StopPhases() { tracking = false; if (phaseThread != null) phaseThread.Join(1000); }

    [StructLayout(LayoutKind.Sequential)] struct RAWINPUTDEVICE { public ushort Page; public ushort Usage; public uint Flags; public IntPtr Target; }
    [StructLayout(LayoutKind.Sequential)] struct MOUSEINPUT { public int dx; public int dy; public uint data; public uint flags; public uint time; public IntPtr extra; }
    [StructLayout(LayoutKind.Sequential)] struct KEYBDINPUT { public ushort vk; public ushort scan; public uint flags; public uint time; public IntPtr extra; }
    [StructLayout(LayoutKind.Explicit, Size = 40)] struct INPUT { [FieldOffset(0)] public uint type; [FieldOffset(8)] public MOUSEINPUT mi; [FieldOffset(8)] public KEYBDINPUT ki; }

    [DllImport("user32.dll", SetLastError = true)] static extern bool RegisterRawInputDevices(RAWINPUTDEVICE[] d, uint n, uint size);
    [DllImport("user32.dll")] static extern uint GetRawInputData(IntPtr h, uint cmd, IntPtr data, ref uint size, uint header);
    [DllImport("user32.dll")] static extern bool RegisterHotKey(IntPtr h, int id, uint mods, uint vk);
    [DllImport("user32.dll")] static extern uint SendInput(uint n, INPUT[] inputs, int size);
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int vk);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int InternalGetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint ms);

    const int WM_INPUT = 0x00FF, WM_HOTKEY = 0x0312;
    static readonly Regex CaptionRe = new Regex(@"VIctory-NVIDIA (\d+) fps(?: \(frame gen (\d+) fps\))? ([\d.]+) ms/frame (\d+) draws/frame");

    string dir, saveName, tag; int recVk, playVk, stopVk, syncVk; string playFile; bool once;
    volatile bool recording, playing;
    Stopwatch clock = new Stopwatch();
    List<string> lines = new List<string>();
    long lastMoveMs = -1; int accX, accY;
    string lastFile;
    System.Windows.Forms.Timer autoTimer;

    // Die 2-s-Proben: beim Aufnehmen in die Aufnahme, beim Abspielen in die CSV.
    readonly object sampleLock = new object();
    Thread sampler;
    volatile bool sampling;
    Func<long> sampleTime;
    List<double[]> samples = new List<double[]>();

    public MoritzInput(string dir, int recVk, int playVk, int stopVk, int syncVk, string playFile, bool auto, bool once, string saveName, string tag)
    {
        if (string.IsNullOrEmpty(playFile)) playFile = null;
        this.dir = dir; this.recVk = recVk; this.playVk = playVk; this.stopVk = stopVk; this.syncVk = syncVk;
        this.playFile = playFile; this.once = once; this.saveName = saveName ?? ""; this.tag = tag ?? "";
        timeBeginPeriod(1);
        CreateHandle(new CreateParams());
        RAWINPUTDEVICE[] d = new RAWINPUTDEVICE[2];
        d[0].Page = 1; d[0].Usage = 2; d[0].Flags = 0x100; d[0].Target = Handle; // Maus, INPUTSINK
        d[1].Page = 1; d[1].Usage = 6; d[1].Flags = 0x100; d[1].Target = Handle; // Tastatur, INPUTSINK
        if (!RegisterRawInputDevices(d, 2, (uint)Marshal.SizeOf(typeof(RAWINPUTDEVICE)))) throw new Exception("RegisterRawInputDevices failed");
        RegisterHotKey(Handle, 1, 0x4000, (uint)recVk);
        RegisterHotKey(Handle, 2, 0x4000, (uint)playVk);
        RegisterHotKey(Handle, 3, 0x4000, (uint)syncVk);
        string[] old = Directory.GetFiles(dir, "rec-*.txt");
        if (old.Length > 0) { Array.Sort(old); lastFile = old[old.Length - 1]; }
        Say("bereit. " + (Keys)recVk + " = Aufnahme an/aus, " + (Keys)syncVk + " = Sync-Punkt, " + (Keys)playVk + " = abspielen (" + (playFile ?? lastFile ?? "noch keine Aufnahme") + "), " + (Keys)stopVk + " = abbrechen");
        this.auto = auto;
        status = new MoritzStatus();
        status.Show();
        statusTimer = new System.Windows.Forms.Timer(); statusTimer.Interval = 250;
        statusTimer.Tick += delegate { UpdateStatus(); };
        statusTimer.Start();
        if (auto)
        {
            Say("-Auto: warte auf das Spielfenster ...");
            autoTimer = new System.Windows.Forms.Timer(); autoTimer.Interval = 250;
            autoTimer.Tick += delegate { if (!recording && GameWindow() != IntPtr.Zero && GameInFront()) { autoTimer.Stop(); StartRec(); } };
            autoTimer.Start();
        }
    }

    MoritzStatus status;
    System.Windows.Forms.Timer statusTimer;
    bool auto;
    int syncs, keysDown;
    string lastKey = "-", lastSaved = "", playInfo = "";
    double[] lastCaption;
    long captionAt;

    void UpdateStatus()
    {
        if (status == null || status.IsDisposed) return;
        status.Place();
        if (clock.ElapsedMilliseconds - captionAt > 1000 || !recording) { lastCaption = Caption(); captionAt = clock.ElapsedMilliseconds; }
        StringBuilder s = new StringBuilder();
        string state;
        System.Drawing.Color c;
        if (recording) { state = "AUFNAHME LAEUFT  " + TimeSpan.FromMilliseconds(clock.ElapsedMilliseconds).ToString(@"mm\:ss"); c = System.Drawing.Color.FromArgb(220, 40, 40); }
        else if (playing) { state = "ABSPIELEN  " + playInfo; c = System.Drawing.Color.FromArgb(40, 120, 220); }
        else if (auto && GameWindow() == IntPtr.Zero) { state = "warte auf das Spielfenster ..."; c = System.Drawing.Color.FromArgb(120, 120, 40); }
        else if (auto) { state = "bereit: Spiel anklicken, Aufnahme startet dann"; c = System.Drawing.Color.FromArgb(120, 120, 40); }
        else { state = "bereit (keine Aufnahme)"; c = System.Drawing.Color.FromArgb(50, 50, 60); }
        status.BackColor = c;
        s.AppendLine(state);
        s.AppendLine();
        if (recording)
        {
            s.AppendLine("Eintraege:    " + lines.Count + "   Sync-Punkte: " + syncs);
            s.AppendLine("Tasten:       " + keysDown + " gedrueckt, zuletzt " + lastKey);
        }
        if (lastCaption != null)
            s.AppendLine(string.Format(CultureInfo.InvariantCulture, "Spiel jetzt:  {0:0} fps, {1:0.0} ms/frame, {2:0} draws", lastCaption[0], lastCaption[2], lastCaption[3]));
        else s.AppendLine("Spiel jetzt:  (kein FPS im Fenstertitel)");
        if (recording || playing) s.AppendLine("Abschnitt:    " + MoritzPhases.Name(phases.Current) + "   Sync-Wechsel: " + phases.Count + (waitInfo.Length > 0 ? "  (" + waitInfo + ")" : ""));
        if (lastSaved.Length > 0) s.AppendLine("Gespeichert:  " + lastSaved);
        s.AppendLine();
        s.AppendLine("SO GEHT'S");
        s.AppendLine((Keys)recVk + "   Aufnahme starten / STOPPEN");
        s.AppendLine("Sync geht von selbst: Ladebild, Menue,");
        s.AppendLine("Szene/Cutscene werden erkannt. Einfach");
        s.AppendLine("spielen wie sonst, Cutscenes skippen ok.");
        s.AppendLine("Kurzer, einfacher Weg ist am besten.");
        s.AppendLine((Keys)syncVk + "   (optional) Sync-Punkt von Hand");
        s.AppendLine((Keys)playVk + "  letzte Aufnahme abspielen");
        s.AppendLine((Keys)stopVk + "  Abspielen abbrechen");
        s.AppendLine();
        s.AppendLine("Spielstand: " + (saveName.Length > 0 ? saveName : "-"));
        status.Text1.Text = s.ToString();
    }

    public void PlayAndExit(string f, bool closeGame)
    {
        Thread t = new Thread(delegate ()
        {
            int code = 0;
            try
            {
                Say("warte auf das Spielfenster ...");
                IntPtr w = IntPtr.Zero;
                Stopwatch waited = Stopwatch.StartNew();
                while ((w = GameWindow()) == IntPtr.Zero)
                {
                    if (waited.Elapsed.TotalMinutes > 45) { Say("kein Spielfenster nach 45 min"); Environment.Exit(2); }
                    Thread.Sleep(250);
                }
                Say("Spielfenster da");
                BringToFront(w);
                code = Play(f, false) ? 0 : 1;
            }
            catch (Exception e) { Say("Fehler: " + e.Message); code = 3; }
            if (closeGame) CloseGameNow();
            Environment.Exit(code);
        });
        t.IsBackground = true; t.Start();
    }

    // Abbruch nur, wenn F11 eine halbe Sekunde gedrueckt bleibt (kein zufaelliger Treffer).
    bool StopHeld()
    {
        if (GetAsyncKeyState(stopVk) >= 0) return false;
        for (int i = 0; i < 5; i++) { Thread.Sleep(100); if (GetAsyncKeyState(stopVk) >= 0) return false; }
        Say((Keys)stopVk + " gedrueckt gehalten: Abbruch");
        return true;
    }

    // Holt das Spielfenster nach vorne: Windows laesst SetForegroundWindow nur zu, wenn
    // gerade eine Eingabe kam, daher vorher ein kurzes Alt (VK_MENU).
    static void BringToFront(IntPtr w)
    {
        for (int i = 0; i < 120 && !GameInFront(); i++)
        {
            Key(0x12, 0x38, false, true); Key(0x12, 0x38, false, false);
            SetForegroundWindow(w);
            Thread.Sleep(500);
            IntPtr now = GameWindow(); if (now != IntPtr.Zero) w = now;
        }
        Say(GameInFront() ? "Spiel hat den Fokus" : "Spiel hat nach 60 s noch nicht den Fokus");
    }
    static void Say(string s) { Console.WriteLine(DateTime.Now.ToString("HH:mm:ss") + "  " + s); }

    static Process GameProcess()
    {
        foreach (Process p in Process.GetProcessesByName("victory")) { try { if (p.MainWindowHandle != IntPtr.Zero) return p; } catch { } }
        return null;
    }

    static IntPtr GameWindow()
    {
        Process p = GameProcess();
        return p == null ? IntPtr.Zero : p.MainWindowHandle;
    }

    static void CloseGameNow()
    {
        Process p = GameProcess();
        if (p == null) { foreach (Process q in Process.GetProcessesByName("victory")) p = q; }
        if (p == null) return;
        Say("schliesse das Spiel ...");
        try { p.CloseMainWindow(); if (!p.WaitForExit(15000)) { p.Kill(); p.WaitForExit(10000); } } catch (Exception e) { Say("Schliessen: " + e.Message); }
    }

    static bool GameInFront()
    {
        uint pid; GetWindowThreadProcessId(GetForegroundWindow(), out pid);
        try { string n = Process.GetProcessById((int)pid).ProcessName.ToLowerInvariant(); return n.Contains("victory") || n.Contains("game_scarlett"); }
        catch { return false; }
    }

    // [fps, Frame-Gen-fps, ms/frame, draws/frame] aus dem Fenstertitel, oder null.
    static double[] Caption()
    {
        IntPtr w = GameWindow();
        if (w == IntPtr.Zero) return null;
        StringBuilder sb = new StringBuilder(1024);
        InternalGetWindowText(w, sb, sb.Capacity);
        Match m = CaptionRe.Match(sb.ToString());
        if (!m.Success) return null;
        double fps = D(m.Groups[1].Value);
        return new double[] { fps, m.Groups[2].Success ? D(m.Groups[2].Value) : fps, D(m.Groups[3].Value), D(m.Groups[4].Value) };
    }

    void StartSampling(Func<long> time)
    {
        lock (sampleLock) { samples.Clear(); }
        sampleTime = time; sampling = true;
        sampler = new Thread(delegate ()
        {
            while (sampling)
            {
                for (int i = 0; i < 20 && sampling; i++) Thread.Sleep(100);
                if (!sampling) break;
                double[] c = Caption();
                long t = sampleTime();
                lock (sampleLock) { samples.Add(c == null ? new double[] { t, double.NaN, double.NaN, double.NaN, double.NaN } : new double[] { t, c[0], c[1], c[2], c[3] }); }
            }
        });
        sampler.IsBackground = true; sampler.Start();
    }

    List<double[]> StopSampling()
    {
        sampling = false;
        if (sampler != null) sampler.Join(3000);
        lock (sampleLock) { return new List<double[]>(samples); }
    }

    void StartRec()
    {
        if (playing) return;
        lines.Clear(); lastMoveMs = -1; accX = accY = 0; syncs = 0; keysDown = 0; lastKey = "-";
        clock.Restart(); recording = true;
        StartSampling(delegate { return clock.ElapsedMilliseconds; });
        StartPhases(delegate { return clock.ElapsedMilliseconds; });
        Console.Beep(1200, 120);
        Say("AUFNAHME laeuft" + (GameInFront() ? "" : " (Achtung: das Spiel hat gerade nicht den Fokus)") + ". " + (Keys)syncVk + " = Sync-Punkt, " + (Keys)recVk + " = Stopp");
    }

    void StopRec()
    {
        recording = false; FlushMove();
        lines.Add(clock.ElapsedMilliseconds + " E");
        List<double[]> s = StopSampling();
        StopPhases();
        for (int i = 0; i < phases.Count; i++) { long[] x = phases.At(i); lines.Add(x[0] + " P " + x[1] + " " + x[2]); }
        Say("automatische Sync-Punkte: " + phases.Count);
        string f = Path.Combine(dir, "rec-" + DateTime.Now.ToString("yyyyMMdd-HHmmss") + ".txt");
        List<string> head = new List<string>();
        head.Add("# moritz-input v2, ms seit Start: K vk scan ext 1/0 | M dx dy | B flags | W delta | S sync draws fps | F fps fg ms draws (2-s-Probe) | E ende");
        head.Add("# save=" + saveName);
        head.Add("# recorded=" + DateTime.Now.ToString("s"));
        foreach (double[] x in s) if (!double.IsNaN(x[1])) lines.Add(string.Format(CultureInfo.InvariantCulture, "{0} F {1} {2} {3} {4}", (long)x[0], x[1], x[2], x[3], x[4]));
        List<string> body = new List<string>(lines);
        // Stabil nach der Zeit sortieren (die Reihenfolge gleichzeitiger Eingaben bleibt).
        List<KeyValuePair<long, int>> order = new List<KeyValuePair<long, int>>();
        for (int i = 0; i < body.Count; i++) order.Add(new KeyValuePair<long, int>(long.Parse(body[i].Substring(0, body[i].IndexOf(' '))), i));
        order.Sort(delegate (KeyValuePair<long, int> a, KeyValuePair<long, int> b) { int c = a.Key.CompareTo(b.Key); return c != 0 ? c : a.Value.CompareTo(b.Value); });
        List<string> sorted = new List<string>();
        foreach (KeyValuePair<long, int> kv in order) sorted.Add(body[kv.Value]);
        File.WriteAllLines(f, head);
        File.AppendAllLines(f, sorted);
        lastFile = f; playFile = null; lastSaved = Path.GetFileName(f);
        Console.Beep(600, 200);
        Say("Aufnahme gespeichert: " + f + " (" + (clock.ElapsedMilliseconds / 1000.0).ToString("0.0", CultureInfo.InvariantCulture) + " s, " + lines.Count + " Eintraege)");
        Summary("Aufnahme", s);
        if (once) { UpdateStatus(); Application.DoEvents(); Thread.Sleep(3000); Environment.Exit(0); }
    }

    void Sync()
    {
        if (!recording) return;
        FlushMove();
        double[] c = Caption();
        double draws = c == null ? 0 : c[3], fps = c == null ? 0 : c[0];
        lines.Add(string.Format(CultureInfo.InvariantCulture, "{0} S {1} {2}", clock.ElapsedMilliseconds, draws, fps));
        syncs++;
        Say("Sync-Punkt bei " + (clock.ElapsedMilliseconds / 1000.0).ToString("0.0", CultureInfo.InvariantCulture) + " s (" + draws + " draws, " + fps + " fps)");
    }

    void FlushMove()
    {
        if (lastMoveMs >= 0 && (accX != 0 || accY != 0)) lines.Add(lastMoveMs + " M " + accX + " " + accY);
        accX = accY = 0; lastMoveMs = -1;
    }

    protected override void WndProc(ref Message m)
    {
        if (m.Msg == WM_HOTKEY)
        {
            int id = m.WParam.ToInt32();
            if (id == 1) { if (recording) StopRec(); else StartRec(); }
            else if (id == 3) Sync();
            else if (id == 2 && !recording && !playing) { string f = playFile ?? lastFile; if (f == null) Say("noch keine Aufnahme da"); else { Thread t = new Thread(delegate () { Play(f, true); }); t.IsBackground = true; t.Start(); } }
        }
        else if (m.Msg == WM_INPUT && recording) Raw(m.LParam);
        base.WndProc(ref m);
    }

    void Raw(IntPtr h)
    {
        int hs = IntPtr.Size == 8 ? 24 : 16;
        uint size = 0;
        GetRawInputData(h, 0x10000003, IntPtr.Zero, ref size, (uint)hs);
        IntPtr buf = Marshal.AllocHGlobal((int)size);
        try
        {
            if (GetRawInputData(h, 0x10000003, buf, ref size, (uint)hs) != size) return;
            int type = Marshal.ReadInt32(buf, 0);
            long t = clock.ElapsedMilliseconds;
            if (type == 0)
            {
                ushort flags = (ushort)Marshal.ReadInt16(buf, hs + 0);
                ushort bflags = (ushort)Marshal.ReadInt16(buf, hs + 4);
                short bdata = Marshal.ReadInt16(buf, hs + 6);
                int dx = Marshal.ReadInt32(buf, hs + 12), dy = Marshal.ReadInt32(buf, hs + 16);
                if ((flags & 1) == 0 && (dx != 0 || dy != 0))
                {
                    if (lastMoveMs != t) FlushMove();
                    lastMoveMs = t; accX += dx; accY += dy;
                }
                int btn = bflags & 0x3FF;
                if (btn != 0) { FlushMove(); lines.Add(t + " B " + btn); }
                if ((bflags & 0x400) != 0) { FlushMove(); lines.Add(t + " W " + bdata); }
            }
            else if (type == 1)
            {
                ushort make = (ushort)Marshal.ReadInt16(buf, hs + 0);
                ushort kflags = (ushort)Marshal.ReadInt16(buf, hs + 2);
                ushort vk = (ushort)Marshal.ReadInt16(buf, hs + 6);
                if (vk == 0 || vk == 0xFF || vk == recVk || vk == playVk || vk == stopVk || vk == syncVk) return;
                FlushMove();
                bool kd = (kflags & 1) == 0; if (kd) { keysDown++; lastKey = ((Keys)vk).ToString(); }
                lines.Add(t + " K " + vk + " " + make + " " + ((kflags & 2) != 0 ? 1 : 0) + " " + ((kflags & 1) == 0 ? 1 : 0));
            }
        }
        finally { Marshal.FreeHGlobal(buf); }
    }

    static void Send(INPUT i) { SendInput(1, new INPUT[] { i }, Marshal.SizeOf(typeof(INPUT))); }
    static void Key(ushort vk, ushort scan, bool ext, bool down)
    {
        INPUT i = new INPUT(); i.type = 1; i.ki.vk = vk; i.ki.scan = scan;
        i.ki.flags = (uint)((ext ? 1 : 0) | (down ? 0 : 2)); Send(i);
    }

    // Wartet am Sync-Punkt, bis das Spiel wieder so weit ist: der Fenstertitel zeigt
    // mindestens 60 % der Draws von der Aufnahme, zweimal hintereinander (1 s Abstand).
    // maxSeconds > 0 (Open-World-Test, 4. Feld der S-Zeile): danach abbrechen statt weiterzumachen,
    // denn dann haengt der Weg (Figur steckt im Haus) und die Messung waere falsch.
    bool weakSync;
    bool WaitSync(double draws, ref bool aborted, double maxSeconds = 0)
    {
        double need = Math.Max(1, draws * 0.6);
        Say("Sync: warte auf >= " + need.ToString("0", CultureInfo.InvariantCulture) + " draws/frame" + (maxSeconds > 0 ? " (hoechstens " + maxSeconds + " s)" : "") + " ...");
        Stopwatch w = Stopwatch.StartNew();
        int ok = 0;
        while (w.Elapsed.TotalMinutes < 15)
        {
            if (maxSeconds > 0 && w.Elapsed.TotalSeconds > maxSeconds)
            {
                double[] last = Caption();
                Say("WEG HAENGT: nach " + maxSeconds + " s nur " + (last == null ? "?" : last[3].ToString("0", CultureInfo.InvariantCulture)) + " draws/frame, Lauf abgebrochen (neu kalibrieren)");
                weakSync = true; aborted = true; return false;
            }
            for (int i = 0; i < 10; i++) { Thread.Sleep(100); if (StopHeld()) { aborted = true; return false; } }
            double[] c = Caption();
            if (c != null && c[3] >= need) ok++; else ok = 0;
            if (ok >= 2)
            {
                Say("Sync erreicht nach " + w.Elapsed.TotalSeconds.ToString("0", CultureInfo.InvariantCulture) + " s");
                // Fuer den Autotest: Bilder erst ab hier (Datei aus MORITZ_SYNC_MARK).
                string mark = Environment.GetEnvironmentVariable("MORITZ_SYNC_MARK");
                if (!string.IsNullOrEmpty(mark)) try { File.WriteAllText(mark, DateTime.Now.ToString("o")); } catch { }
                return true;
            }
        }
        Say("Sync nicht erreicht (15 min), es geht trotzdem weiter");
        return false;
    }

    bool Play(string f, bool countdown)
    {
        playing = true;
        HashSet<string> held = new HashSet<string>();
        int heldButtons = 0;
        try
        {
            string[] all = File.ReadAllLines(f);
            List<double[]> reference = new List<double[]>();
            foreach (string line in all)
            {
                string[] p = line.Split(' ');
                if (p.Length >= 6 && p[1] == "F") reference.Add(new double[] { D(p[0]), D(p[2]), D(p[5]) });
            }
            if (countdown)
            {
                Say("abspielen: " + f + ". Klick ins Spiel, Start in 3 s ...");
                for (int i = 0; i < 30; i++) { Thread.Sleep(100); if (StopHeld()) { Say("abgebrochen"); return false; } }
            }
            else Say("abspielen: " + f);
            if (!GameInFront()) Say("Achtung: das Spiel hat nicht den Fokus, die Eingaben gehen woanders hin");
            playInfo = Path.GetFileName(f);
            DateTime startUtc = DateTime.UtcNow;
            measureFromUtc = DateTime.MinValue; measureFromRec = long.MinValue;
            // Aufnahmezeit jetzt = anchorRec + (total - anchorReplay); ein Sync-Punkt setzt den Anker.
            // Aeltere Aufnahmen ohne automatische Sync-Punkte: aus den 2-s-Proben ableiten
            // (dieselbe Erkennung, nur grober) und nach der Zeit einsortieren.
            bool hasP = false;
            foreach (string line in all) { string[] q = line.Split(' '); if (q.Length >= 2 && q[1] == "P") { hasP = true; break; } }
            if (!hasP && reference.Count > 1)
            {
                MoritzPhases derived = new MoritzPhases();
                for (int i = 0; i + 1 < reference.Count; i++)
                    for (long t = (long)reference[i][0]; t < (long)reference[i + 1][0]; t += 250)
                        derived.Update(t, new double[] { 0, 0, 0, reference[i][2] });
                List<string> merged = new List<string>(all);
                for (int i = 0; i < derived.Count; i++) { long[] x = derived.At(i); merged.Add(x[0] + " P " + x[1] + " " + x[2]); }
                List<string> head = new List<string>(), body = new List<string>();
                foreach (string line in merged) if (line.Length == 0 || line[0] == '#') head.Add(line); else body.Add(line);
                List<KeyValuePair<long, int>> order = new List<KeyValuePair<long, int>>();
                for (int i = 0; i < body.Count; i++) order.Add(new KeyValuePair<long, int>(long.Parse(body[i].Substring(0, body[i].IndexOf(' '))), i));
                order.Sort(delegate (KeyValuePair<long, int> a, KeyValuePair<long, int> b) { int c = a.Key.CompareTo(b.Key); return c != 0 ? c : a.Value.CompareTo(b.Value); });
                foreach (KeyValuePair<long, int> kv in order) head.Add(body[kv.Value]);
                all = head.ToArray();
                Say("aeltere Aufnahme: " + derived.Count + " Sync-Punkte aus den 2-s-Proben abgeleitet");
            }
            // Zu jedem automatischen Sync-Punkt der Abschnitt des naechsten.
            Dictionary<long, int> nextPhase = new Dictionary<long, int>();
            {
                long prevAt = -1;
                foreach (string line in all)
                {
                    string[] q = line.Split(' ');
                    if (q.Length >= 3 && q[1] == "P") { long t = long.Parse(q[0]); if (prevAt >= 0) nextPhase[prevAt] = int.Parse(q[2]); prevAt = t; }
                }
            }
            Stopwatch total = Stopwatch.StartNew();
            long anchorRec = 0, anchorReplay = 0;
            int usedPhase = -1;
            StartSampling(delegate { return anchorRec + total.ElapsedMilliseconds - anchorReplay; });
            StartPhases(delegate { return total.ElapsedMilliseconds; });
            bool aborted = false;
            foreach (string line in all)
            {
                if (line.Length == 0 || line[0] == '#') continue;
                string[] p = line.Split(' ');
                if (p[1] == "F") continue;
                long at = long.Parse(p[0], CultureInfo.InvariantCulture);
                while (anchorRec + total.ElapsedMilliseconds - anchorReplay < at)
                {
                    if (StopHeld()) { aborted = true; break; }
                    long left = at - (anchorRec + total.ElapsedMilliseconds - anchorReplay);
                    if (left > 2) Thread.Sleep(1); else Thread.SpinWait(200);
                }
                if (aborted) break;
                switch (p[1])
                {
                    case "S":
                        WaitSync(D(p[2]), ref aborted, p.Length >= 5 ? D(p[4]) : 0);
                        if (!aborted) { anchorRec = at; anchorReplay = total.ElapsedMilliseconds; }
                        break;
                    case "P":
                        {
                            // Warten, bis das Spiel denselben Wechsel hatte (z.B. "Cutscene beginnt"),
                            // und ab dessen Beginn weiterzaehlen, auch wenn er schon vorbei ist.
                            int want = int.Parse(p[2]);
                            waitInfo = "warte auf " + MoritzPhases.Name(want);
                            Say("Sync: warte auf den Wechsel in " + MoritzPhases.Name(want) + " ...");
                            Stopwatch w = Stopwatch.StartNew();
                            long[] hit = null;
                            bool skipped = false;
                            while (hit == null && w.Elapsed.TotalMinutes < 10)
                            {
                                for (int i = usedPhase + 1; i < phases.Count; i++)
                                {
                                    long[] x = phases.At(i);
                                    if (x[1] == want) { hit = x; usedPhase = i; break; }
                                    // Das Spiel ist schon beim naechsten Wechsel der Aufnahme: diesen
                                    // (kurzen) Abschnitt hat es diesmal nicht gezeigt.
                                    if (nextPhase.ContainsKey(at) && x[1] == nextPhase[at]) { skipped = true; break; }
                                }
                                if (hit != null || skipped) break;
                                if (StopHeld()) { aborted = true; break; }
                                Thread.Sleep(100);
                            }
                            waitInfo = "";
                            if (aborted) break;
                            if (skipped) Say("Sync: " + MoritzPhases.Name(want) + " kam diesmal nicht, uebersprungen");
                            else if (hit == null) { Say("Wechsel nicht gesehen (10 min), es geht trotzdem weiter"); anchorRec = at; anchorReplay = total.ElapsedMilliseconds; }
                            else
                            {
                                Say("Sync: " + MoritzPhases.Name(want) + " seit " + ((total.ElapsedMilliseconds - hit[0]) / 1000.0).ToString("0.0", CultureInfo.InvariantCulture) + " s (" + hit[2] + " draws)");
                                anchorRec = at; anchorReplay = hit[0];
                            }
                            break;
                        }
                    case "A":
                        {
                            // Open-World-Test: Kamera in Schritten drehen (dx je 50 ms, 10 Schritte), bis der
                            // Fenstertitel zweimal hintereinander >= draws zeigt; nach max_s Sekunden: Weg haengt.
                            // Unabhaengig davon, wohin die Kamera am Anfang schaut. Zeile: "<ms> A draws dx max_s".
                            double need = D(p[2]); int dx = p.Length >= 4 ? int.Parse(p[3]) : 30; double maxS = p.Length >= 5 ? D(p[4]) : 60;
                            Say("Weg: drehe, bis >= " + need.ToString("0", CultureInfo.InvariantCulture) + " draws/frame (hoechstens " + maxS + " s) ...");
                            Stopwatch w = Stopwatch.StartNew(); int ok = 0; bool done = false;
                            while (w.Elapsed.TotalSeconds < maxS)
                            {
                                for (int i = 0; i < 10; i++) { Thread.Sleep(100); if (StopHeld()) { aborted = true; break; } }
                                if (aborted) break;
                                double[] c = Caption();
                                if (c != null && c[3] >= need) ok++; else ok = 0;
                                if (ok >= 2) { done = true; break; }
                                if (ok == 0) for (int i = 0; i < 10; i++) { INPUT mv = new INPUT(); mv.type = 0; mv.mi.dx = dx; mv.mi.dy = 0; mv.mi.flags = 0x0001; Send(mv); Thread.Sleep(50); }
                            }
                            if (aborted) break;
                            if (!done)
                            {
                                double[] last = Caption();
                                Say("WEG HAENGT: nach " + maxS + " s Drehen nur " + (last == null ? "?" : last[3].ToString("0", CultureInfo.InvariantCulture)) + " draws/frame, Lauf abgebrochen");
                                weakSync = true; aborted = true; break;
                            }
                            Say("Weg: draussen nach " + w.Elapsed.TotalSeconds.ToString("0", CultureInfo.InvariantCulture) + " s");
                            anchorRec = at; anchorReplay = total.ElapsedMilliseconds;
                            break;
                        }
                    case "R":
                        measureFromUtc = DateTime.UtcNow; measureFromRec = at;
                        Say("Messung ab hier");
                        {
                            // Open-World-Test: Messfenster in UTC fuer playbench.py --window.
                            string mm = Environment.GetEnvironmentVariable("MORITZ_MEASURE_MARK");
                            if (!string.IsNullOrEmpty(mm)) try { File.WriteAllText(mm, measureFromUtc.ToString("yyyy-MM-ddTHH:mm:ss.fffZ", CultureInfo.InvariantCulture) + Environment.NewLine); } catch { }
                        }
                        break;
                    case "K":
                        {
                            ushort vk = ushort.Parse(p[2]), scan = ushort.Parse(p[3]); bool ext = p[4] == "1", down = p[5] == "1";
                            Key(vk, scan, ext, down);
                            string k = vk + " " + scan + " " + p[4];
                            if (down) held.Add(k); else held.Remove(k);
                            break;
                        }
                    case "M":
                        {
                            INPUT i = new INPUT(); i.type = 0; i.mi.dx = int.Parse(p[2]); i.mi.dy = int.Parse(p[3]); i.mi.flags = 0x0001; Send(i);
                            break;
                        }
                    case "B":
                        {
                            int b = int.Parse(p[2]); uint fl = 0; uint data = 0;
                            if ((b & 0x1) != 0) fl |= 0x0002; if ((b & 0x2) != 0) fl |= 0x0004;
                            if ((b & 0x4) != 0) fl |= 0x0008; if ((b & 0x8) != 0) fl |= 0x0010;
                            if ((b & 0x10) != 0) fl |= 0x0020; if ((b & 0x20) != 0) fl |= 0x0040;
                            if ((b & 0x40) != 0) { fl |= 0x0080; data = 1; } if ((b & 0x80) != 0) { fl |= 0x0100; data = 1; }
                            if ((b & 0x100) != 0) { fl |= 0x0080; data = 2; } if ((b & 0x200) != 0) { fl |= 0x0100; data = 2; }
                            heldButtons = (heldButtons | (b & 0x155)) & ~((b & 0x2AA) >> 1);
                            INPUT i = new INPUT(); i.type = 0; i.mi.flags = fl; i.mi.data = data; Send(i);
                            break;
                        }
                    case "W":
                        {
                            INPUT i = new INPUT(); i.type = 0; i.mi.flags = 0x0800; i.mi.data = (uint)int.Parse(p[2]); Send(i);
                            break;
                        }
                }
                if (aborted) break;
            }
            ReleaseAll(held, heldButtons);
            held.Clear(); heldButtons = 0;
            List<double[]> s = StopSampling();
            StopPhases();
            DateTime endUtc = DateTime.UtcNow;
            {
                string mm = Environment.GetEnvironmentVariable("MORITZ_MEASURE_MARK");
                if (!string.IsNullOrEmpty(mm) && (measureFromRec != long.MinValue || weakSync)) try { File.AppendAllText(mm, endUtc.ToString("yyyy-MM-ddTHH:mm:ss.fffZ", CultureInfo.InvariantCulture) + (aborted ? " abgebrochen" : "") + (weakSync ? " weg-haengt" : "") + Environment.NewLine); } catch { }
            }
            Console.Beep(800, 200);
            Say(aborted ? "abgebrochen nach " + (total.ElapsedMilliseconds / 1000) + " s" : "fertig abgespielt (" + (total.ElapsedMilliseconds / 1000) + " s)");
            string csv = Path.Combine(dir, "run-" + DateTime.Now.ToString("yyyyMMdd-HHmmss") + ".csv");
            List<string> rows = new List<string>();
            rows.Add("aufnahme_ms;fps;framegen_fps;ms_frame;draws;fps_bei_aufnahme;draws_bei_aufnahme");
            foreach (double[] x in s)
            {
                double refFps = double.NaN, refDraws = double.NaN, best = double.MaxValue;
                foreach (double[] r in reference) { double dd = Math.Abs(r[0] - x[0]); if (dd < best && dd <= 2000) { best = dd; refFps = r[1]; refDraws = r[2]; } }
                rows.Add(string.Format(CultureInfo.InvariantCulture, "{0};{1};{2};{3};{4};{5};{6}", (long)x[0], x[1], x[2], x[3], x[4], refFps, refDraws));
            }
            File.WriteAllLines(csv, rows);
            Say("2-s-Werte: " + csv);
            Summary("Abspielen", s);
            Say("warte 7 s auf die letzten Log-Zeilen ...");
            Thread.Sleep(7000);
            Evaluate(f, startUtc, endUtc, aborted, s, reference);
            return !aborted;
        }
        catch (Exception e) { Say("Fehler beim Abspielen: " + e.Message); return false; }
        finally { ReleaseAll(held, heldButtons); playing = false; }
    }

    static void ReleaseAll(HashSet<string> held, int buttons)
    {
        foreach (string k in held) { string[] p = k.Split(' '); Key(ushort.Parse(p[0]), ushort.Parse(p[1]), p[2] == "1", false); }
        uint fl = 0;
        if ((buttons & 0x1) != 0) fl |= 0x0004; if ((buttons & 0x4) != 0) fl |= 0x0010; if ((buttons & 0x10) != 0) fl |= 0x0040;
        if (fl != 0) { INPUT i = new INPUT(); i.type = 0; i.mi.flags = fl; Send(i); }
    }

    static double Pct(List<double> v, double q) { if (v.Count == 0) return double.NaN; List<double> s = new List<double>(v); s.Sort(); int i = (int)Math.Floor(q * (s.Count - 1)); return s[i]; }

    // Nur Spielszenen (>= 100 draws/frame): Lade- und Titelbilder zaehlen nicht.
    static List<double> Fps(List<double[]> s, int col)
    {
        List<double> v = new List<double>();
        foreach (double[] x in s) if (!double.IsNaN(x[col]) && x[4] >= 100) v.Add(x[col]);
        return v;
    }

    static void Summary(string what, List<double[]> s)
    {
        List<double> f = Fps(s, 1);
        if (f.Count == 0) { Say(what + ": keine 2-s-Werte mit Spielszene (Fenstertitel ohne FPS?)"); return; }
        int over30 = 0; foreach (double x in f) if (x >= 30) over30++;
        Say(string.Format(CultureInfo.InvariantCulture, "{0}: {1} Proben a 2 s, FPS Median {2:0.0}, 10% {3:0.0}, min {4:0.0}, max {5:0.0}, >= 30 fps: {6:0}%",
            what, f.Count, Pct(f, 0.5), Pct(f, 0.1), Pct(f, 0), Pct(f, 1), 100.0 * over30 / f.Count));
    }

    void Evaluate(string rec, DateTime from, DateTime to, bool aborted, List<double[]> s, List<double[]> reference)
    {
        if (measureFromRec != long.MinValue)
        {
            List<double[]> kept = new List<double[]>();
            foreach (double[] x in s) if (x[0] >= measureFromRec) kept.Add(x);
            s = kept;
            if (measureFromUtc > from) from = measureFromUtc.AddSeconds(-5);   // unten kommen 5 s dazu
        }
        List<double> f2 = Fps(s, 1), fg2 = Fps(s, 2);
        List<double> r2 = new List<double>(); foreach (double[] r in reference) if (r[2] >= 100) r2.Add(r[1]);
        int over30 = 0; foreach (double x in f2) if (x >= 30) over30++;

        string logs = Path.Combine(Environment.GetEnvironmentVariable("LOCALAPPDATA"), "victory\\logs");
        string[] files = Directory.Exists(logs) ? Directory.GetFiles(logs, "*.log") : new string[0];
        List<double> fps = new List<double>(), prep = new List<double>(), draws = new List<double>(), p95 = new List<double>(), p99 = new List<double>();
        double longest = 0;
        string newest = "";
        if (files.Length > 0)
        {
            newest = files[0];
            foreach (string x in files) if (File.GetLastWriteTimeUtc(x) > File.GetLastWriteTimeUtc(newest)) newest = x;
            Regex fpsRe = new Regex(@"^(\S+Z)\s+INFO victory_gpu::host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) preparing.*?(\d+) draws/frame");
            Regex ftRe = new Regex(@"^(\S+Z)\s+INFO victory_gpu::frame_times: frame times: (\d+) frames, median ([\d.]+) ms, p95 ([\d.]+), p99 ([\d.]+), longest ([\d.]+)");
            DateTime a = from.AddSeconds(5), b = to.AddSeconds(1);
            using (FileStream fs = new FileStream(newest, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
            using (StreamReader r = new StreamReader(fs, Encoding.UTF8))
            {
                string l;
                while ((l = r.ReadLine()) != null)
                {
                    Match m = fpsRe.Match(l);
                    if (m.Success) { DateTime t = DateTime.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal); if (t >= a && t <= b && D(m.Groups[5].Value) >= 100) { fps.Add(D(m.Groups[2].Value)); prep.Add(D(m.Groups[4].Value)); draws.Add(D(m.Groups[5].Value)); } continue; }
                    m = ftRe.Match(l);
                    if (m.Success) { DateTime t = DateTime.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture, DateTimeStyles.AdjustToUniversal); if (t >= a && t <= b) { p95.Add(D(m.Groups[4].Value)); p99.Add(D(m.Groups[5].Value)); longest = Math.Max(longest, D(m.Groups[6].Value)); } }
                }
            }
        }
        string res = string.Format(CultureInfo.InvariantCulture,
            "{0:yyyy-MM-dd HH:mm} | {1} | {2}{3} | 2-s: {4} Proben, FPS Median {5:0.0}, 10% {6:0.0}, min {7:0.0}, >=30 fps {8:0}%, Framegen-Median {9:0.0}, Aufnahme-Median {10:0.0} | Log 5-s: {11} Zeilen, FPS Median {12:0.0}, 10% {13:0.0}, min {14:0.0}, p95 {15:0.0} ms, p99 {16:0.0} ms, laengster {17:0.0} ms, preparing {18:0.0} ms, draws {19:0} | {20}",
            DateTime.Now, tag, Path.GetFileName(rec), aborted ? " (abgebrochen)" : "",
            f2.Count, Pct(f2, 0.5), Pct(f2, 0.1), Pct(f2, 0), f2.Count == 0 ? double.NaN : 100.0 * over30 / f2.Count, Pct(fg2, 0.5), Pct(r2, 0.5),
            fps.Count, Pct(fps, 0.5), Pct(fps, 0.1), Pct(fps, 0), Pct(p95, 0.5), Pct(p99, 0.5), longest, Pct(prep, 0.5), Pct(draws, 0.5),
            Path.GetFileName(newest));
        Say("ERGEBNIS: " + res);
        File.AppendAllText(Path.Combine(dir, "results.txt"), res + Environment.NewLine);
    }

    static double D(string s) { return double.Parse(s, CultureInfo.InvariantCulture); }
}
'@
Add-Type -TypeDefinition $src -ReferencedAssemblies System.Windows.Forms, System.Drawing -WarningAction SilentlyContinue
if ($CompileOnly) { 'kompiliert'; return }
if ($File) { $File = (Resolve-Path $File).Path }
$tool = New-Object MoritzInput($dir, (Get-Vk $RecordKey), (Get-Vk $PlayKey), (Get-Vk $StopKey), (Get-Vk $SyncKey), $(if ($File) { $File } else { '' }), [bool]$Auto, [bool]$Once, $SaveName, $Tag)
if ($PlayNow) { $tool.PlayAndExit((Resolve-Path $PlayNow).Path, [bool]$CloseGame) }
[System.Windows.Forms.Application]::Run()
