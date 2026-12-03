
### Runde 17: upstream/main und offene PRs (2026-11-30)

Grafikkarte laeuft jetzt mit PCIe Gen3 x16 (vorher x4): alle FPS-Zahlen davor sind nicht vergleichbar.

Upstream `main` (84bd61e2c, 386 Commits) gemergt (bb3e54185), 49 Konfliktdateien von Hand. Wo beide Seiten
dieselbe Stelle geaendert hatten, gilt Upstreams neuere Form; unsere Fork-Features obendrauf, wo sie noch passen:
- `host/send.rs` ganz von Upstream; mit ihm weg: unsere direkten Sends, pack_scatter, Spare-Low-Water, #3881.
- Upstreams Ruecknahme von #2580 (Compile-Hurry) gilt: damit malte ein erster Start mit leerem Shader-Cache
  alle Schattenflaechen schwarz, bis zum Neustart. Unser Hurry/Compile-Grace-Code darauf ist entfernt.
- Refresh/Sift-Pfad von Upstream; `VICTORY_REFRESH_INLINE` und `VICTORY_REFRESH_GRAIN` obendrauf.
- Card-Compare: Upstreams Capture und vorbereitete Ranges; unser optionaler Batch und die Hash-Slices bleiben.
- xmem Port 1: ungesetzt aus (Upstream: an 2,6-3,3 fps, aus 18,5-18,9).
- Nur noch mimalloc als globaler Allokator (unser Heap-Allokator raus).
- Raus: #3798 (BCPack AVX-512; passt nicht mehr zu Upstreams Lane-Fix, i5-10400F hat kein AVX-512).
- Unsere frueheren Ruecknahmen #1581, #2623, #3871 bleiben.

Danach 87 offene Upstream-PRs, die sauber auf den Stand passten (`merge-clean.ps1`, Scan `pr-scan-voll.txt`):
von 767 offenen waren 221 schon drin, 107 sauber, 415 mit Konflikten, 24 Entwuerfe. Ausgelassen: Linux/Proton/Wine
und AMD/FSR (17), #4203 (Label-Bot). Nach frueheren Merges im Konflikt: #2500, #4255.

Clippy `-D warnings` gruen mit und ohne `--all-features` (die 23 alten Fork-CI-Befunde mit behoben).

Tests nach dem Merge (Release, Workspace): 8 rot, alle Testfehler, nicht Spielcode. #4210 schreibt ein echtes
NUL-Byte in `inplace.rs` (Policy); `tools/keymap-overlay` (.cs, .manifest) fehlte in der Policy-Liste (schon vor
dem Merge); #2504 bringt einen 0x403-Metadatentest mit, der schon auf seinem Zweig scheitert; drei Upstream-Tests
der RemapQueue pruefen Upstreams Kompaktierung, der Fork hat selebates Index-Variante; Upstreams Reihenfolge-Test
erwartet Rechecks vor kalten frischen Slots, im Fork kommen sie zuletzt; `bindings_record_no_work` fehlen
BEGIN_QUERY/END_QUERY (auch in Upstream rot); die Kontrolle von #2993 greift nicht, weil der Fork-Retry 7dacdef3e
(packed scalar words) das Programm schon nimmt. Die Anpassungen liegen als eigener Commit vor, sobald sie
gelaufen sind.

Erster Start von r17: Der Shader-Cache-Key ist neu (FORMAT), damit ist auch die Liste der benutzten Pipelines weg.
Der automatische Preload uebersetzt dann alle Shader, waermt aber keine Pipeline (Liste leer), und das Spiel baut
jede live (im Schnitt ~1 s, Haenger bis 3 s, 2.300 in 8 min). Danach waermt der Preload nur die zuletzt benutzten
(~2.000 von 74.725 bekannten). Abhilfe: `moritz-start-performance.cmd --preload-all` (alle bekannten Pipelines;
sie landen im Shader-Cache des Treibers, dessen Groesse in der NVIDIA-Systemsteuerung 10 GB oder unbegrenzt sein
sollte). Frame Generation 2x lief (MFG Unlocker, 10 echte -> 20 gezeigte Bilder/s), verdoppelte aber das
Verdraengen sichtbarer Texturen (Texturplatz 80 statt 86 %, Karte 6,4 von 7,0 GB): mehr Platzhalter-Texturen.
