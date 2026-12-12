# VI-M 49: Abstürze im NVIDIA-Treiber

Stand 12.12.2026. Nur gelesen, nichts gebaut, nichts gestartet. Grundlage: Logs, Windows-Ereignisse,
Quelltext (Zweig up49), larp-Git, Forks, GitHub-Issues und der Maschinencode von `nvwgf2umx.dll`
(32.0.16.2147, NVIDIA 621.47) an den Absturzstellen.

Markierung: **[sicher]** = nachgesehen, **[wahrscheinlich]** = gute Hinweise, **[Vermutung]** = geraten.

## Kurzfassung

1. Die eigentliche Ursache ist **nicht bewiesen**. Es gibt keinen fertigen Fix zum Portieren.
2. [sicher] Die Abstürze gibt es erst seit VI-M 46. Davor, mit demselben Treiber: 43 Stunden, 0 Abstürze.
3. [wahrscheinlich] Beide Abstürze haben dieselbe Quelle: den Speicher des Treibers für Shader-Varianten.
   Es ist kein Problem der Present-Sperre und kein Speichermangel.
4. larps Fix für Absturz A (#5673) ist schon in VI-M, und A kam trotzdem.
5. Bester erster Schritt: Lauf mit `LARP_D3D12_BACKGROUND=off` (gibt es schon, kein Neubau).
   Danach `6ba21c8a9` für NVIDIA zurücknehmen und testen.

## 1. Was die Daten sagen

### Seit wann

Nur Läufe ab 8.12. 17:43. Der Treiber 621.47 wurde am 8.12. um 16:39 installiert.

| Versionen | Spielzeit | Treiber-Abstürze |
|---|---|---|
| bis VI-M 45 | ~2600 min | 0 |
| ab VI-M 46 | ~440 min | 4 |

- Zufall ist sehr unwahrscheinlich (grob 1 zu 2000).
- Der Sprung 45 -> 46 ist der Merge von larp main (`4cca83756` -> `de4ae5b48`, 663 Commits).
- Dinge, die es vorher schon gab, reichen allein nicht als Erklärung: Treiber, FSR-FG 2x,
  Record-Worker, gebremste Treiber-Threads. Sie können aber mitwirken.

### Die vier Abstürze

| Zeit (11.12.) | Version | Stelle | nach |
|---|---|---|---|
| 20:29 | 46.1 | A, `+0xb1722c`, Present | 33 min Spiel |
| 22:54 | 48 | A, `+0xb1722c`, Present | ~3 min Spiel |
| 23:14 | 48, RT aus | B, `+0x460b97`, SetPipelineState | ~9 min Spiel |
| 23:37 | 48, RT aus | `+0xfd8ab9`, 0xc0000409 | ~3 min Spiel |

- In den Logs finde ich A zweimal, nicht dreimal.
- Der 0xc0000409 war ein eigener Lauf, keine Folge von B. Der Treiber beendet sich dort selbst (`abort`).

### Was nicht stimmt oder nichts beweist

- **Heap-Schaden (c0000374):** kein Hinweis auf diese Abstürze. Der Eintrag gehört zu einer larp.exe vom
  8.12. 19:23. Windows meldet ihn nur immer wieder neu, zusammen mit alten dwm- und victory-Einträgen.
- **Speichermangel:** letzter Messwert vor den Abstürzen 42 bis 47 GB von 62 GB Commit, Karte 5,8 bis
  7,9 von 11,3 GB. Keine Out-of-Memory-Meldung. Der Messwert kann bis zu einer Minute alt sein.
- **Bisect in VI-M-48.md:** 20 Minuten ohne Absturz sagen fast nichts. Bei dieser Rate bleibt ein kaputter
  Stand in 83 % der Fälle 20 Minuten lang heil. Für 95 % Sicherheit braucht es etwa 5,5 Stunden je Stand.
- **Bauen nebenbei:** passt eher zu CPU-Last (verschiebt die Zeiten der Threads) als zu Speichermangel.
  [Vermutung]

## 2. Was im Treiber passiert

**Absturz B** (im `SetPipelineState`):
- [sicher] Der Treiber holt sich von der neuen Pipeline den übersetzten Shader. Dessen Zeiger auf den Code
  ist null. Er liest dann null + 0x444.
- [sicher] Die Pipeline-Objekte selbst sehen im Speicherabzug heil aus. Es sieht nicht nach einer zu früh
  freigegebenen Pipeline von uns aus.
- [sicher] Ein zweiter Worker stürzte mit einer anderen Liste an **derselben** Pipeline ab. Der Fehler
  steckt also in der Pipeline, nicht in der Befehlsliste.

**Absturz A** (im `Present`):
- [sicher] Der Treiber geht beim Present eine Liste alter Einträge durch und räumt sie weg. Bei einem Eintrag
  ist der Zeiger auf den Besitzer null. Er liest null + 0x168 + 0x40 = 0x1a8.
- [wahrscheinlich] Der Besitzer ist dieselbe Objektart wie in B: gleiche Sperre bei +0x168, gleiche Tabelle
  bei +0x18. Die Funktion, die Varianten übersetzt (`0x4f59b0`), benutzt denselben Speicher (+0x2180).

**Schluss** [wahrscheinlich]: Ein Wettlauf im Varianten-Speicher des Treibers. Beteiligt sind vermutlich die
Hintergrund-Compiler ("D3D Background Thread"), das Aufräumen beim Present und die Worker, die Pipelines
setzen. Das erklärt, warum die Present-Sperre nicht hilft. Dass die Hintergrund-Threads beteiligt sind,
ist eine **Vermutung**.

## 3. Was in VI-M 46 neu ist und passen könnte

Alles Verdacht, nichts bewiesen:

1. `6ba21c8a9` (#5497, Vezlin1): zwei Root-SRVs sind jetzt `DATA_STATIC_WHILE_SET_AT_EXECUTE`
   (`pipeline/host.rs`, `root_descriptor_flags`). Das gilt auch für NVIDIA, gedacht war es vor allem für AMD.
   So ein Versprechen erlaubt dem Treiber eigene Varianten. [Vermutung]
2. `eba0bf25c` (#5460, xinsys): neue Übersetzung der Mesh-Shader. B war ein Mesh-Draw. Zurück geht nur mit
   Shader-Neubau. [Vermutung]
3. `bgtame.rs` (VI-M, seit 7.12.): bremst die Hintergrund-Threads auf niedrigste Priorität und zwei CPUs. Nicht
   neu in 46, kann aber ein Zeitfenster verlängern, besonders wenn nebenbei gebaut wird. [Vermutung]

Unverändert zwischen 45 und 46 und damit kaum schuld: `allocators.rs` (#5573, #5104).

**larp hat Absturz A auch:** #4785 und #2568, gleiche Adresse, gleicher Treiber 621.47, RTX 5090 mit DLSS-FG 3x.
Das war v1.3.1-rc.1/rc.2, also **ohne** die Punkte 1 und 2. Sie können bei uns höchstens die Häufigkeit
erhöhen. #5673 wurde nie mit einem echten Vorher/Nachher-Test belegt, das steht im PR selbst.
`0x460b97` kennt im Tracker niemand.

## 4. Prüfung unseres Codes

### In Ordnung

- **Pipeline-Verdrängung:** `Pending::made` ist ein `OnceLock` (`make.rs:49`) und wird nie geleert. Der
  Commit-Guard (`make.rs:552`) entscheidet nur, ob eine fertige Pipeline behalten wird. Freigegeben wird nur,
  was kein Draw verlangt hat, unter der Queue-Sperre (`release_if_unasked`).
- **Record-Worker:** `Kept` (`list.rs:269`) hält Pipelines und Heaps bis zum Reset. Reset leert erst die
  Warteschlange (`list.rs:1386`). `keep_two` (`host.rs:14857`) hält PSO und Root-Signatur für die Karte.
- **Present gegen ExecuteCommandLists:** alle Sends auf die Grafik-Queue laufen durch `with_queue`
  (`host.rs:12087`).

### Echte Lücken (passen aber nicht zum Muster der vier Abstürze)

1. `dlssfg.rs:1994` `wait()` gibt nach 2 s still auf. Danach wird trotzdem freigegeben:
   FG aus (`:2567`), VRAM-Neubau der FG (`:2726`), Größenwechsel (`:3057`, dann `ResizeBuffers` in
   `host.rs:19510`). Braucht einen Hänger über 2 s.
2. `host.rs:12101` `run_own`: scheitert `Signal` nach dem Ausführen, gilt die Liste als nicht gelaufen. Ihr
   Allocator kann dann zu früh zurückgesetzt werden.
3. `list.rs:1380` `reset(.., pipeline)`: die mitgegebene Start-Pipeline kommt nicht in `Kept`. Gibt das Spiel sie
   frei, bevor der Worker zeichnet, ist sie weg. Gleiches beim Anlegen der Liste.
4. Ohne Grafik-Sperre: `ResizeBuffers`, Uhr-Abfragen (`host.rs:11540`), PIX-Marker (`:11554`, normal aus).

## 5. Vorschläge, nach Rang

### Sofort, ohne Neubau (nur Umgebungsvariablen, Testordner)

1. **`LARP_D3D12_BACKGROUND=off`** (`host.rs:4148`). Schaltet die Hintergrund-Compiler ab. Braucht den
   Entwicklermodus, der ist auf dem PC an. Kostet laut VI-M-17.md etwa 3 ms im Median.
   Beste Prüfung der Vermutung und, falls sie stimmt, der Schutz für VI-M 49. Vertrauen: mittel.
2. **`LARP_D3D_BG=free`**. Lässt die Threads laufen, aber ungebremst. Vorsicht: VI-M 17.1 fuhr damit nur
   13-15 fps. Vertrauen: niedrig bis mittel.
3. Gegenprobe: FG aus, oder `VIM_DEFER_RECORD=0`.

Je Einstellung etwa 5,5 Stunden ohne Absturz, sonst zählt es nicht. Läufe nur, wenn Moritz nicht spielt.

### Für VI-M 49 im Code

4. **`6ba21c8a9` nur auf AMD lassen**: in `root_descriptor_flags` für NVIDIA wieder `DATA_VOLATILE`.
   Wenige Zeilen. Die Pipelines werden einmal neu gemacht, weil die Root-Signatur in ihrem Namen steckt.
   Die Shader-Übersetzung bleibt. Muss angekündigt werden. Vertrauen: niedrig bis mittel.
5. **larp PR #2438** (RedactedMule, `0c1d50992`, `7cb5592e6`, `5b3ee894b`, `2a54a9e7f`): FG-Wartezeit und
   gescheitertes Signal. Schließt Lücken 1 und 2. Kein Shader-Neubau.
6. **Lücke 3**: in `reset` nach `release_all` `keep(this, &[pipeline])`, ebenso beim Anlegen der Liste.
7. **larp PR #5124** (liam-mcelhaney122, `894e57ed3`, `fc3a294f2`, `5c2bfb675`): bei Speichermangel freigeben und
   neu versuchen. Gute Absicherung, aber die Messwerte sprechen gegen diese Ursache.
8. **larp PR #4335** (Naitan, `92aab2f57`, `02ad9ca95`): hält HUD-lose Bilder bis zum Present. Überschneidet sich
   mit #2438, nur eines als Basis nehmen.
9. **larp PR #4998** (s3lverd, `e15b2ce7c`): Fence-Wert läuft nicht rückwärts. Klein und sicher.

Keiner der Punkte braucht Spielbytes. 5 bis 9 machen VI-M robuster, beheben diese Abstürze aber vermutlich nicht.

### Damit der nächste Absturz mehr verrät

10. Beim Absturz ein Minidump mit allen Threads schreiben. Im Quelltext gibt es das nicht, und Windows hat nur
    `Report.wer` ohne Dump. Damit sähe man, was die Hintergrund-Threads gerade tun.
11. Beim Absturz den Namen der zuletzt gesetzten Pipeline loggen. Trifft es immer dieselbe, ist es eher deren
    Blob oder Shader als ein Wettlauf.

### Wenn nichts hilft

12. Anderen NVIDIA-Treiber testen (macht Moritz selbst). Shader-Neubau nötig.
13. VI-M 45 gegen 46 lange laufen lassen und dann den Merge halbieren.

## 6. Forks

- **vodka** `9ce1d88` (skuza-oss): nennt als einziger einen `nvwgf2umx`-Absturz auf Hintergrund-Threads. Hält COM-Objekte
  in verzögerten Listen fest. VI-M hat das mit `Kept` schon, anderer Code-Weg. Port nicht nötig.
- **delusion, larpneo:** keine Treffer. **kestrel:** nur Ports, die VI-M schon hat. **revive, darlinglucia:** nichts
  Passendes für A oder B.
- Nicht nehmen: larp #5697 (Present ohne Presenting-Sperre, älter als #5673).

## 7. Nebenfund (kein Absturz)

larp #6026 (verworfene Render-Targets leeren) wirkt bei VI-M nicht, solange `LARP_DEFER_RECORD=worker` an ist.
`title_groups_read` (`barriers.rs:1330`) setzt `direct` nicht, darum bleibt `zeroed` leer (`:1016`), und
`title_groups_record` (`:1341`) fragt `zeroed` auch nicht ab. Der Test "48 ohne #6026" hat deshalb nichts verglichen.
