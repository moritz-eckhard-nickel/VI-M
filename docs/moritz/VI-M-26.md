# VI-M 26 (10.12.2026)

Basis VI-M 25 (6 Record-Worker Standard). Neu, per cherry-pick -x:

- larp #5409 (b7e68ff63) `perf(gpu)`: fillclose gebuendelt, hudless-Cache ohne globale Sperre
  (atomar, Sperre nur beim Eintragen). Die pieces.rs- und poolheap.rs-Teile von #5409 hatte VI-M schon
  (poolheap bei VI-M zusaetzlich mit Residency-Prioritaet HIGH fuer den Alias-Pool, bleibt).

Nicht genommen:
- #5408 list.rs: entfernt die Sperren der Befehlslisten unter der Annahme, dass nur ein Thread aufnimmt.
  Mit 6 Record-Workern (LARP_DEFER_RECORD=worker) stimmt das nicht.
- #5408 sparse.rs: hat VI-M schon (66b6d4b29, gleicher Stand). Der Versuch auf try26 (bfc99a03e) hat
  nur ein zweites Testmodul angelegt und den Testbau gebrochen; zurueckgenommen (822ec35a3).
- #5408 barriers.rs: hat VI-M als `coalesce_globals`.

Tests: larp-gpu 635, larp-hle 348 gruen. Clippy beide Wege: kein Fund in den geaenderten Dateien.

Testlaeufe (Strasse mit dichtem Gruen, exe 0BE5371E...): 16,4 / 16,5 fps (Median 61,2 / 60,8, p99 67,1 /
66,3), kein Absturz, keine Hitches; VI-M 25 16,7 / 16,7. Im Rahmen der Streuung, kein Einbruch.
Screenshots (shots\v26-1, v26-2) ohne Bildfehler.
