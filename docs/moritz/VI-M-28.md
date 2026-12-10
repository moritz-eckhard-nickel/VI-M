# VI-M 28 (10.12.2026)

Basis VI-M 27 (Q/E-Steuerung und #5405 fest drin, 6 Record-Worker Standard). Neu:

- larp #5466 (88ad5463c, cherry-pick -x) `fix(gpu/wcheap)`: Entsperren eines Lese-Locks laesst einen
  aktiven Schreib-Lock in Ruhe.
- larp #5461 (19154a488) `fix(hle/dstorage)`, von Hand portiert: eine gelesene Datei behaelt eine
  Referenz, bis ihr Lesevorgang gelaufen ist (`QueuedRequest`). Gibt das Spiel sein `IDStorageFile`
  gleich nach dem Einreihen frei, wird die Datei nicht mehr unter dem laufenden Lesen geloescht.
  Die Referenz geht im Worker vor der Scheduler-Sperre, beim Schliessen einer Queue ohne Sperre.
  VI-M-Dstorage ist eigener Aufbau (`take_commands`, `Lanes::closed`), darum kein cherry-pick;
  der neue Upstream-Test braucht Test-Helfer, die VI-M nicht hat, und ist nicht dabei.

Nicht genommen (larp-PRs #5406 bis #5466 und larp main bis be4c52ed1 gesichtet):
- larp main 8f49177b1 (#4499): Commit-Waechter auch fuer gezeichnete Pipelines. Gibt Pipelines bei
  knappem Speicher eher frei; das heisst eher Nachbau beim naechsten Zeichnen (Ruckler). Kein Gewinn.
- #5464 (RT: PERFORM_UPDATE pruefen, UAV-Barrieren in einem Batch): zwei grosse Konflikte mit der
  VI-M-Batch-Vorbereitung in rt.rs (`prep_job`). Eigener Versuch spaeter.
- #5449 (Mesh-Shader als eine 32er-Welle): laut Autor 0,3 ms auf einer RTX 4080, Shader-Cache-Neubau
  (~1 h). Die CPU ist die Wand; spaeter evtl. als Exp.
- #5459 (64-Lane-Hosts), #5414 (Wine), #5444 (Nintendo-Symbole), #5406/#5407/#5417/#5418/#5426/
  #5437/#5443/#5446/#5450 (Mess-Tools, Bauprofil, Doku, Linux).

Tests: larp-gpu 637, larp-hle 355 (neu: a_queued_read_holds_its_file_until_it_is_done), larp-game 72
gruen. Clippy beide Wege: kein Fund auf neuen Zeilen (wcheap.rs 675/1434 sind alt, 85b5b41a9).

Testlaeufe (Strasse mit dichtem Gruen, exe E479E54E..., LARP_QE_STICKS=1): 17,1 / 16,8 fps (Median
58,6 / 59,6, p99 63,1 / 64,0), kein Absturz, keine Hitches; VI-M 27 16,9 / 16,8. Screenshots sauber.
