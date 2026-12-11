# VI-M 43 (11.12.2026, Nachtschleife)

Basis VI-M 42. Gesichtet: larp main 3e9fdb0dd..ce8bda101 (18 Commits), neue larp-PRs #5872
bis #5878. vodka: main unveraendert (8c65543), neue PRs #324 bis #340.

## Genommen (cherry-pick -x)

- **#5409** (ce8bda101): die Bereichspruefungen der Tabellen-Konstanten beim Schliessen
  einer Liste gebuendelt. VI-M hatte schon eine fruehere Fassung davon; larps Fassung ist
  dieselbe Logik mit `source_bounds` und Test (Konflikt: larps Seite genommen).
- **#2783** (0a9370286): das Bildfenster wird schwarz geloescht statt mit dem Pinsel der
  Spielfensterklasse (kein weisses Fenster beim Start). Aus den Exporten nur, was VI-M hat
  (`erase_background`); `rays_off` bleibt.
- **#4215**: der Standard-Hinweis unter F10 > Steuerung nennt die Taste des aktiven Profils.
- larp-PRs **#5876** (gepolsterte Opt-in-Schalter), **#5872** (Empfehlung: ausdrueckliches 4K
  bleibt).

## Nicht genommen

- **#3189** (Cursor-Clip zurueck): schon in VI-M (8dac5986f).
- **#2756** (Kartenmaus: Ring unter dem Zeiger, Windows-Pfeil ueber der Karte versteckt,
  Hook auf jede UI-Float-Bindung): aendert das Kartengefuehl mit der Maus, das der
  Autotest nicht prueft. Kandidat fuer einen Exp-Build, wenn er zurueck ist.
- **#3946** (Spielstaende: freier Platz vor dem Kopieren) und **#5129** (Platzabfragen):
  brauchen larps `disk_free -> Option<u64>`, das VI-M nicht hat; Spielstandpfad nicht
  ohne Not anfassen.
- **#3944**, **#5853**, **#5821**, **#1812**, **#2149**: Konflikte, nur Robustheit, Tests
  oder Log.
- Schon drin oder Werkzeuge: #5863, #5847, #5840, #5844, #5837, #5842.
- larp-PRs #5875, #5877 (nur Tests), #5878 (Uebersetzungen).
- vodka **#327** (NVAPI-CVV): nur fuer Karten ohne GPU_UPLOAD; seine 3060 hat GPU_UPLOAD
  (Log: `way="GPU_UPLOAD"`), also ohne Wirkung. **#330**, **#331** (Raytracing-Shader):
  Shader-Neubau, nur nach Ankuendigung. **#340** (Letterbox weg), **#324** (Russisch).

## Tests

larp-core 59, larp-gpu 758, larp-hle 471 gruen. Clippy beide Wege: keine Funde auf neuen
Zeilen (alle Funde stehen in unveraenderten Zeilen).

## Testlaeufe

VI-M 43 (exe 3B1A45D9..., LARP_QE_STICKS=1): 16,7 / 16,8 fps (p99 64,7 / 64,8, schlechtestes
Fenster 13,5 / 13,7), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v43-1, v43-2).
Lauf 1 zeigt beim Start ein schwarzes statt weisses Fenster (#2783). Wie VI-M 42
(16,9 / 16,8), im Rahmen des Rauschens.
