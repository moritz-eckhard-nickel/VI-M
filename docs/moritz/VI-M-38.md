# VI-M 38 (11.12.2026 nachts, Nachtschleife)

Basis VI-M 37. Gesichtet: larp main cc87ef841..ed8d2d657 (3 Commits: Doku, ein Test), neue
larp-PRs #5797, #5804, #5806. vodka: main unveraendert (901ec6c), neue PRs #242, #252.
Dazu ein offener Kandidat aus VI-M 35, von Hand eingebaut.

## Genommen

- **larp #3364** (jeder Tasten- und Maus-Druck kommt auch durch Ruckler an), von Hand:
  - Vorher hielt ein kurzer Druck nur 100 ms und nur einen pro Taste. Bei ~17 fps und Rucklern
    gingen so Tipper, ein zweiter Druck vor der naechsten Abfrage, die meisten Mausrad-Rasten
    und Klicks, deren Ab- und Auf-Nachricht im selben Schwung kamen, verloren.
  - Jetzt zaehlt `taps.rs` die ungelesenen Drucke jeder Taste (hoechstens 8) und gibt sie dem
    Spiel einzeln (ab, auf, ab), jeder wartet bis zu 1 s. Ein Mausknopf, der seit der letzten
    Abfrage gedrueckt wurde, zeigt sich ihr einmal (Druck-Bit in `MOUSE_BUTTONS`). Jede
    Mausrad-Raste ist ein eigener Druck (hoechstens 8 warten).
  - Konflikte (7 in `mouse.rs`): VI-Ms `button_down` behaelt seinen Zeitstempel fuer den
    Schutz gegen haengende Knoepfe (`release_buttons_let_go`, Auf-Nachricht verpasst) und
    setzt jetzt das Druck-Bit; dieser Schutz sieht nur die gehaltenen Bits an und laeuft vor
    der Abfrage. larps `owns_capture` (mehrere Fenster) gibt es in VI-M nicht und bleibt weg.
    Die Tests des PRs, die larps Fenster-Attrappen brauchen, bleiben weg; seine Druck-, Klick-
    und Mausrad-Tests sind drin und teilen eine Testsperre (`MOUSE_TEST_LOCK`) mit VI-Ms Tests,
    die den Mauszustand anfassen (sonst stoerte `discard_motion` den Wettlauf-Test).
- **#5722** (Test: angebotene Laufzeit-Schnittstellen loesen sich auf), **#3608** (Doku).

## Nicht genommen

- **#4219** (`State::clear` bei unberuehrten wiederverwendeten Listen sparen): pro Liste nur
  ein Leerlauf-`clear` gespart; bei VI-Ms verschobener Aufnahme (Record-Worker, Queue) muesste
  jeder Weg, der den Zustand aendert, `mark_used` setzen, sonst bleibt alter Zustand stehen
  (Bildfehler). Risiko groesser als Gewinn.
- **#4809** (Doku Steuerung): Konflikt mit VI-Ms eigener Steuerungs-Doku.
- larp-PRs **#5797**, **#5804**, **#5806**: Sammel-Merges (Linux-Zweig, Release 1.3.1, Linux-
  Tests) mit Diagnose-Schaltern; nichts fuer ihn, das sich einzeln sauber nehmen liesse.
- vodka **#242** (DLSS-RR), **#252** (RecompLauncher): nicht fuer ihn.

## Tests

larp-hle 400 (40 Durchlaeufe ohne Maus-Fehler; einmal wackelte ein xasync-Zeittest, nicht
beruehrt), larp-gpu 708 (der bekannte held_pix-Test wackelt unter Last, einzeln 5/5 gruen).
Clippy beide Wege: keine Funde auf neuen Zeilen (zwei im uebernommenen Test behoben).

## Testlaeufe

VI-M 38 (exe 43E1EB82..., LARP_QE_STICKS=1): 16,9 / 16,9 fps (p99 65,3 / 64,0, schlechtestes
Fenster 13,2 / 13,9), kein Absturz, keine Haenger, keine Bildfehler (sheets33/v38-1, v38-2);
wie VI-M 37 (16,9 / 16,8). Im ersten Lauf fuhr `tasten-test.ps1` Tastatur und Maus per
SendInput (W halten, Maus allein, Q/E + Maus, Q tippen): Figur lief, Kamera drehte.
