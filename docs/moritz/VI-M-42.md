# VI-M 42 (11.12.2026, Nachtschleife)

Basis VI-M 41. Gesichtet: larp main eff554d78..3e9fdb0dd (27 Commits), neue larp-PRs #5845
bis #5870. vodka: main unveraendert (8c65543), neue PRs #292 bis #314.

## Genommen (cherry-pick -x)

Aus larp main (16 Commits sauber, 2 mit kleinem Konflikt):

- CPU: **#3004** (copystat ohne Zwischen-Allokationen), **#3010** (kurze UTF-16-Marker
  auf dem Stack), **#3756** (FSR-Dispatch-Slots auf dem Stack).
- Frame-Generation: **#4409** (slfg: verdraengte Eingaben werden freigegeben).
- **#3431**: die zwei fehlenden statischen Sampler des Spiels stehen jetzt in der Liste.
  Pipelines mit ihnen werden nicht mehr bei jedem Start neu kompiliert (weniger Ruckler
  beim ersten Auftauchen). Die Liste wird nur hinten verlaengert, alte Shader-Blobs
  bleiben gueltig. larps Warm-Manifest (manifest.rs) ist nicht in VI-M und blieb draussen.
- **#1998**: gecachte Through-Layouts werden gegen die aktuelle Ressource geprueft
  (Konflikt mit VI-Ms Kopier-Barrieren, beide behalten).
- **#2004**: Raytracing: Meshlet-Indizes grenzgeprueft, NaN/Inf-Ecken vor dem BLAS-Bau
  bereinigt (auf der Grafikkarte, in den vorhandenen Durchgaengen).
- Robustheit: #3323, #3335, #3517, #2209, #4096, #3702, #3639, #2087; F9 zeigt den
  Arbeitsspeicher (#3165); Doku #1988, #3177, #3360.

Aus neuen larp-PRs (Einlesen der `LARP_*`-Schalter): **#5847**, **#5852**, **#5856**,
**#5861**, **#5862**, **#5863**.

## Nicht genommen

- **#2258**: war schon mit dem Release-Merge in VI-M 40 drin.
- **#4974** (Speicherseiten hinter dem Verzeichnis): trifft VI-Ms schnelle
  `fill_directory_span`; zu riskant fuer die Nacht.
- **#3845/#4123** (Tiefen-Slabs von 3D-Texturen): VI-M rechnet diese Stelle schon anders,
  10 Konflikte.
- #1262 (Log), #4486 (Audio-Warnzaehler), #2702 (Testskripte), #3309 (nvprofile-Status),
  #3562 (Cursor bei Controller, er spielt Maus/Tastatur).
- larp-PRs #5848, #5851, #5853, #5854 (Konflikte, nur Schalter-Einlesen), #5850, #5858
  (mehrere Commits), #5865/#5869 (Steuerprofile, seine controls.ini bleibt unberuehrt),
  #5855 (nur Test), #5845/#5870 (Werkzeuge), #5857/#5864/#5866 (Doku, Uebersetzung, RR-Agentenzweig).
- vodka **#292** (haelt die Objekt-Detailweite, die das Spiel nach ~1 min zuruecksetzt):
  kann fps kosten, Kandidat fuer einen eigenen Exp-Build. **#303**, **#312** (Shader:
  Reflexionen, Schatten, Blattwerk): brauchen ~1 h Shader-Neubau, nur nach Ankuendigung.
  **#302** (Shadow::copy), **#304** (Warm-Manifest), **#306**, **#314** (Ultrawide/5K),
  **#297** (DLSS-FG 5x/6x nur RTX 50), **#294**, **#298**, **#313** (Sprachen).

## Tests

larp-gpu 756, larp-hle 468, larp-core 58, larp-loader 68, larp-shader 94, larp 134 gruen.
Clippy beide Wege: keine Funde auf neuen Zeilen.

## Testlaeufe

VI-M 42 (exe 484C6D12..., LARP_QE_STICKS=1): Lauf 1 blieb in der Kontoauswahl haengen
(erster Lauf mit neuer exe; das Eingabeskript lief, bevor das Spiel bereit war, Log ohne
Fehler, 30 fps im Menue). Ersatzlauf 3. Laeufe 2 und 3: 16,9 / 16,8 fps (p99 63,5 / 63,0,
schlechtestes Fenster 13,7 / 13,9), kein Absturz, keine Haenger, keine Bildfehler
(sheets33/v42-2, v42-3; geduckt laufen in Lauf 3 ist Spielverhalten). Wie VI-M 41
(17,2 / 16,9), im Rahmen des Rauschens.
