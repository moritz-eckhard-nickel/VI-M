# VI-M 33exp1 (10.12.2026 abends)

Basis VI-M 33 (Code-Stand c76b4b1d0), Zweig `exp33` im Worktree `E:\gta6\VI-M-exp`, Tag `vim-33exp1`,
Starter `VI-M-33exp1-starten.cmd` (exe-Kopie `bin\larp.exe.vim33exp1`).

Ein Stueck aus vodka (skuza-oss/vodka 2d1dc51 / 9ac7af7, skuza-oss), von Hand portiert:

- `State::view_entry` behaelt den Slot, den es fuer eine Pufferansicht gemacht hat, und gibt ihn
  wieder, wenn dieselbe Ansicht (gleicher Record) in derselben Liste bei gleichem `stage::seq`
  noch einmal gebunden wird. Slots und gehaltene Ressourcen leben bis `tables_done`, so lange wie der
  Cache.
- Sicherer als bei vodka: `readable()` laeuft auch beim Treffer (es notiert Nutzungen unter einer
  offenen Schreibsperre), und Texturansichten werden nie wiederverwendet.
- Aus mit `LARP_BYTE_VIEWS_REUSE=0` (das Log sagt beim ersten Draw "buffer views reused within a
  list: on/off").

Warum Exp: eine veraltete Ansicht gaebe falsche oder flackernde Flaechen. Im Autotest keine.

Testlaeufe (exe 15749E8F..., LARP_QE_STICKS=1): 16,7 / 16,8 fps (VI-M 33: 16,7 / 16,6), p99 65,4 /
64,0, kein Absturz, keine Haenger, 2 x 73 Screenshots ohne Bildfehler.
