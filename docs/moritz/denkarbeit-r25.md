# Denkarbeit: Warum noch 12 fps? (Stand 2026-12-01, nach R23-Basis)

Grundlage: R23-Autotest-Log `victory-nvidia-play-20261201-115432-3740.log` (Intervall 12:00:42),
Profil `profile-top.txt` (R22-Diag), Systemabfrage. Umsetzung erst nach R23/R24.

## Das Bild in Zahlen (ein Bild ~72 ms)

| Wo | ms/Bild | Notiz |
|---|---|---|
| Submit-Thread „preparing" | 62,5 | seriell |
| ├ Refreshes in den Listen-Schritten | 19,0 | 5524 Refreshes, **4776 kopieren nichts** |
| ├ andere Listen-Schritte | ~13,6 | ohne Namen im Log |
| ├ Write-Watch fragen | 8,6 | |
| ├ Kopien im Kartenspeicher | 8,4 | |
| ├ Bytes unter Flights-Schreibzugriffe | 4,3 | |
| └ Kopien/Fills | 4,5 | |
| Karte (GPU) | ~63 | „87 % belegt", nur 9 ms Leerlauf |
| Relay-Thread (zurückkopieren) | 39 | daneben, nicht im kritischen Pfad |
| Deskriptor-Spiegel | 12,4 | auf den Listen-Threads |

**Kern:** CPU (62 ms) und GPU (63 ms) sind beide am Anschlag. Für 20 fps müssen **beide** unter 50 ms.
Die CPU allein zu beschleunigen bringt höchstens ~16 fps, weil dann die Karte bremst.

## Hypothesen, nach Wahrscheinlichkeit

### 1. Die GPU wartet auf den PCIe-Bus und rechnet kaum (stärkste Spur)
- Die Szene läuft in **540p** (Series S + DLSS Performance). Eine 2080 SUPER braucht dafür keine 63 ms
  Rechenzeit. „87 % belegt" heißt nur: Es liegt Arbeit an. Es heißt nicht, dass die Karte rechnet.
- Der Wechsel von x4 auf x16 brachte **+33 %** (9 → 12 fps). Ein reiner Rechen-Engpass hätte darauf nicht reagiert.
- Im **PC-Speicher**, den die Karte über den Bus liest, liegen 4852 MB. Davon sind
  **2891 MB „Fenster" auf Titelspeicher** und 1028 MB Uploads. Shader, die dort lesen, laufen mit
  Bus-Tempo (~13 GB/s) statt VRAM-Tempo (~496 GB/s).
- Turing kann kein Resizable BAR. Darum liegen CPU-sichtbare Puffer zwangsläufig im PC-Speicher.
- **Test ohne Code:** `nvidia-smi dmon -s pucvt` neben dem Autotest laufen lassen; gibt rxpci/txpci MB/s,
  Leistung und SM-Takt aus. Bei rxpci ≥ 8 GB/s und einer Leistung deutlich unter 250 W ist der Bus bewiesen.

### 2. Zu wenig VRAM für die Fenster: Texturen belegen 2944 MB, obwohl nur 540p gerendert wird
- Belegt sind 6285 von 6994 MB. Für die Fenster ist kein Platz, deshalb liegen sie im PC-Speicher (Punkt 1).
- In 540p wird Mip 0 großer Texturen (2K/4K) praktisch nie gesampelt.
- **Eigenbau „MIP_SKIP":** Texturen ab 1024² erst ab Level 1 hochladen; die Ansicht über das vorhandene
  `from_base()` (descriptor/host.rs:7928) verschieben. Ein Level weniger spart ~75 % des Speichers dieser Textur.
- Geschätzt werden 1,5–2 GB frei. Dann `CARD_WINDOWS_PERCENT` hoch, damit die Fenster in den VRAM wandern.
- Das hilft **beiden Zielen**: Pro Minute werden 6000–7000 Texturen verdrängt, und ihr Neu-Hochladen erzeugt
  wieder Busverkehr und weiße oder graue Texturen.

### 3. Shader nie gemessen
- Der Code hat einen GPU-Zeitmesser pro Pipeline (`VICTORY_CARD_METER_PIPELINES=1`). Er lief laut allen
  Logs **noch nie**.
- Eine ältere Messung pro Listenart (29.11.) ergab: ~145 ms in den Listen des Titels, nur ~9 ms in unseren.
  Die GPU-Zeit steckt also im übersetzten Rendering selbst.
- **Test:** ein Lauf mit `CARD_METER=1` + `CARD_METER_PIPELINES=1` (verfälscht die fps, liefert aber die Top-48-Tabelle).
- Danach gezielt die 5 teuersten Shader ansehen:
  - Waterfall-Schleifen bei nicht-uniformem Deskriptor-Index
  - 64-Bit-Emulation
  - fehlende Wave-Ops
  - zu breite UAV-Barrieren
- Wenn Punkt 1 stimmt, sind die teuersten Shader die, die aus Fenstern lesen.

### 4. Kontrolltest Auflösung
- `--dlss ultra_performance` gegen `performance`.
- Bleiben die fps gleich, ist die GPU nicht pixel-gebunden; das stützt Punkt 1 und 3 (Bus bzw. Overhead).
  Steigen sie, ist Rechenlast im Spiel.

### 5. ExecuteIndirect-Flut
- 4800 Indirect-Ausführungen pro Bild, keine davon zusammengelegt; 3290 folgen auf einen Bindungswechsel.
- Auf NVIDIA kostet jede solche Ausführung Command-Processor-Zeit, die als „belegt" zählt.
- Der Pipeline-Messer (Punkt 3) zeigt die Lücken dazwischen.

### 6. CPU: RAM läuft nur mit 2133 MHz (Systemfund)
- Verbaut sind gemischte Kits: 2× Corsair CMK16GX4M2D3600C18 und 2× G.Skill F4-2666C19.
  **Alle vier Module laufen mit 2133 MHz.**
- Der i5-10400F kann offiziell DDR4-2666. Das sind **+25 % Speicherbandbreite** für genau unsere Arbeit:
  Hashen, Vergleichen, memcpy, Write-Watch, Deskriptor-Spiegel.
- **Für Moritz (BIOS):**
  - XMP bzw. DOCP **nicht** auf 3600 stellen: Das G.Skill-Kit schafft das nicht.
  - Stattdessen manuell DDR4-2666 einstellen, mit den Timings des langsameren Kits: CL19-19-19-43, 1,2 V.
  - Danach einmal den Autotest laufen lassen.
- Ich ändere daran nichts selbst.

### 7. CPU: Leer-Refreshes
- 86 % der Refreshes kopieren nichts und kosten trotzdem Zeit (19 ms, inklusive der 748 echten).
- `FLUSH_FAST_NOOP` brachte nichts. Also kostet nicht das Erkennen der Leer-Refreshes, sondern das Drumherum.
- Nächster Schritt: Zeit pro Leer- und Voll-Refresh getrennt zählen (Leer-Refresh-Zähler, steht schon auf der Liste).

### 8. Ziel 2 (weiße Texturen): Warteschlange 20 Bilder hinterher
- 4384 Slots sind fällig, der älteste wurde vor 20 Bildern geschrieben; 25 967 warten.
- Die Slots 113–115 werden alle 1–13 Bilder neu hochgeladen („changed after upload", animierte Texturen?).
- Punkt 2 (MIP_SKIP) verkleinert jeden Upload und verkürzt damit die Schlange.

## Vorgeschlagene Reihenfolge nach R23/R24
1. **Messen, ohne Code** (je ein Lauf):
   - `nvidia-smi dmon` neben dem Basislauf;
   - DLSS ultra_performance;
   - `CARD_METER_PIPELINES=1`.
2. Moritz: RAM auf 2666 (BIOS), danach ein Basislauf.
3. Je nach Ergebnis:
   - Bus bewiesen → MIP_SKIP bauen, dann `CARD_WINDOWS_PERCENT` 85/90 einzeln testen;
   - Shader dominieren → die Top-5-Pipelines im Übersetzer angehen.
4. CPU-Seite: Leer-Refresh-Zähler und Descriptor-Spiegel inkrementell.
