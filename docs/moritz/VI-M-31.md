# VI-M 31 (10.12.2026 abends, Nachtschleife)

Basis VI-M 30. Gesichtet: larp main bis fa410e3f4 (#5614) und PRs #5574 bis #5632. Per cherry-pick -x:

- #3345 `diag(crash)`: bei einem Absturz stehen auch der Befehl und der Speicher um die Register im
  Log (nur Logging). Bringt `readable()` mit, das #5548 braucht.
- #5548 `fix(loader/crash)`: der Absturz-Melder liest Speicher nur noch, wenn er lesbar ist, und
  stuerzt so nicht selbst ab (in VI-M 30 ausgelassen, weil `readable()` fehlte).
- #5567 Replay-Grenzen, #5576 Twin-Kopie auf die Textur begrenzt, #5584 Agility-PE-Grenzen,
  #5591 wcheap-Schreibsperren ausgeglichen, #5594 Paketgroesse ohne Verzeichnis-Links,
  #5614 F10 zeigt aktive Umgebungs-/Kommandozeilen-Werte, #5632 Neustart-Argumente mit Anfuehrungszeichen.

Nicht genommen:
- #5602 (Fence-Warten 1 ms -> 25 ms): verlaesst sich darauf, dass jeder Fence-Schreiber weckt. In
  VI-M liegt der Fence-Wert an einer Adresse, die die Grafikkarte direkt schreiben kann
  (`gpu_address`); ohne Wecken waeren das bis zu 25 ms Haenger. Hoechstens als Exp.
- #5559 (insertq nativ beim ersten Fehler) und #5616 (sein Absturz-Fix): Konflikte mit VI-Ms
  `console_insn`; VI-M schreibt 17 der 19 insertq-Stellen schon beim Laden um
  (`console_insn_rewrite`), im Testlauf wurde nur eine Stelle emuliert. Wenig Gewinn, Risiko.
- #5575 (abc.rs): die Datei kam mit larp #3135 (Symbole folgen dem zuletzt benutzten Geraet), das
  VI-M nie uebernommen hat (eigene Symbole mit Q/E). #5577 (XMA-Reste nicht endlich): VI-Ms
  XMA-Reste sind Ganzzahlen (i16), Compile-Fehler.
- #5617 / #5629 (FSR-FG-Version, FG-Takt): er nutzt keine Frame-Generation. #5601, #5603, #5604,
  #5590 (Shader): Shader-Neubau. #5618 (Regen, opt-in Feature), Doku/i18n/Tests.

Tests: larp-gpu 665, larp-hle 363, larp-loader 48, larp-formats 74, larp 102 gruen. Clippy beide Wege:
kein Fund auf neuen Zeilen.

Testlaeufe (exe EDFFCA9D..., LARP_QE_STICKS=1): 17,1 / 17,0 fps (p99 63,9 / 63,0, schlechtestes
Fenster 14,0 / 13,9), kein Absturz; wie VI-M 30 (16,9 / 16,8). Screenshots: alle angesehen, keine
Bildfehler (weisses Bild bei 10 s in v31-1 = frisch geoeffnetes Fenster vor dem ersten Bild).
