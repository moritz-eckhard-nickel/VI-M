# VI-M 49: Spiel auf Deutsch (Menüs, Ladetipps, Untertitel)

Stand 2026-12-12. Nur gelesen, nichts gebaut, nichts gestartet, nichts in Spielordnern geändert.

## Kurz

- Das Spiel hat eine eigene Spracheinstellung. Sie steht im Profil-Spielstand.
- In seinem Profil steht dort **Englisch**. Dieser Wert hat Vorrang vor dem Locale.
- Deshalb bringt `LARP_GAME_LANGUAGE=de-DE` nichts, obwohl der Titel `de-DE` bekommt.
- Lösung: im Spiel **Einstellungen → Oberfläche → Sprache → Deutsch** wählen (englisch: Settings → Interface → Language).
  Laut Bericht greift das sofort, ohne Neustart.
- VI-M muss dafür nichts bauen. Optional: kleine Verbesserungen, siehe unten.

## 1. Woher der Titel seine Sprache nimmt

Belege:

- larp-Issue **#2720** (geschlossen 2026-12-10), Kommentar von RonyNjr vom 2026-12-09 19:15:
  - Die Sprache steht im Profil-Spielstand `saves/…/SettingsProfileSettings~…` (JSON, Schlüssel als joaat-Hash).
  - Schlüssel `$0x4b62d3b2` = joaat("language").
  - Wert `0x08659ed8` = joaat("en"). Nach dem Umschalten im Menü auf pt stand dort `0xbcc4f740` = joaat("pt").
  - Ist dieser Wert ungleich 0, gewinnt er. Nur ohne gespeicherten Wert nimmt der Titel `GetUserDefaultLocaleName`
    (erst der volle Name, z. B. `de-DE`, dann der Teil vor `-`, also `de`).
  - "Game Locale" (US/EU/JP/…) ist nur ein Regions-Flag. Laut Bericht trennt es nur Japan vom Rest. Für den Text egal.
- Gleiches Issue, Kommentar sebastiennogales-wq 2026-12-08: Französisch kam unter Proton, sobald Wine `fr-FR` meldete.
  Das passt: sein Profil hatte wohl noch keine Sprache gespeichert, oder `fr` war dort schon drin (Vermutung).
- Eigene Prüfung (nur gelesen):
  `E:\gta6\VI-M-spiel\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a\SettingsProfileSettings~0b4e25fca06268d0\v10\0`,
  Zeile 303-304:
  ```
  "$0x4b62d3b2": {
      "$data": "0x08659ed8"
  ```
  Also: language = "en". Datei vom 2026-12-09 16:38. Die Testkopie unter
  `E:\gta6\moritz-local\vim-test\data\7952987A\…` hat denselben Inhalt.
- Selbst nachgerechnet (joaat): language = 0x4b62d3b2, en = 0x08659ed8, **de = 0x64cb58da**, pt = 0xbcc4f740, fr = 0xaa176149.
- larp-PR **#2539** (offen, "Follow the game language in LARP Settings", Commit 808f370df,
  `refs/pull/2539/head:crates/larp-hle/src/settings/language.rs`): ruft das Native `GET_CURRENT_LANGUAGE`
  des Titels auf (Adresse und Prüf-Bytes stehen im PR, hier bewusst nicht). Es liefert den aktuellen
  Sprach-Hash (z. B. 0x08659ed8 für en). Das bestätigt: die Sprache ist ein Hash eines kurzen Codes.

Andere Kandidaten, geprüft:

- XPackage-Slot 0x58 (XPackageGetUserLocale): in VI-M `missing::<11>`
  (`crates/larp-hle/src/modules/xpackage.rs:292`). Im Log steht kein "runtime: method not implemented".
  Der Titel ruft ihn also (in diesem Lauf) nicht. Nicht die Ursache.
- XSystem/XUser: der Titel importiert keine Sprach-Funktion dieser Art. Im Exe gefunden nur
  `GetUserDefaultLocaleName`, `LocaleNameToLCID`, `GetUserDefaultGeoName` und `XSystemGetConsoleId`.
  (`GetUserDefaultGeoName` gibt laut #2720 nur die Region. VI-M reicht es an Windows durch.)
- Kommandozeile: kein Hinweis auf ein Sprach-Argument (Vermutung, nicht tief gesucht).
- Sprach-Chunks: keine. Siehe Abschnitt 3.

## 2. Hat larp oder ein Fork das gelöst?

- **larp upstream**: Issue #2720 ist mit der Menü-Lösung geschlossen. Es gibt keinen Code, der die Titelsprache
  setzt. PR #2539 liest die Titelsprache nur aus, damit das F10-Menü ihr folgt.
- **vodka** (`E:\gta6\vodka-git`, v0.5.5, Commit 8c65543): `LARP_GAME_LANGUAGE` antwortet auf
  `GetUserDefaultLocaleName` (kernel.rs) **und** auf XPackage-Slot 0x58 (`user_locale`, xpackage.rs:271-286,
  Signatur `fn(This, usize size, *mut c_char out) -> HRESULT`, schreibt den Namen per `put_string`).
  Der Launcher bietet 13 Titelsprachen an, darunter `de-DE`.
  Das hilft aber auch dort nur bei einem Profil ohne gespeicherte Sprache (Folgerung aus #2720).
- **kestrel-next**: `zh-CN` im Launcher (`scripts/start-kestrel-next.ps1:25`) ist nur die Sprache seiner eigenen
  Oberfläche (kn_core::i18n). Es erreicht den Titel nicht.
- darlinglucia, delusion, revive, larpneo, victory-rx580: nichts zur Titelsprache gefunden
  (darlinglucia hat nur ein QWERTZ-Tastaturlayout).
- VI-Ms eigenes `language=de` in `settings.ini` (Log Zeile 30) ist auch nur die Sprache des F10-Menüs.

## 3. Gibt es deutschen Text im Dump?

- Es gibt **keine Sprach-Chunks**. `layout_3202719e-…_xs.xml` listet Chunks 1000-1014 und 3000-3009.
  Alle Inhalte liegen in denselben .rpf-Dateien. Nichts ist pro Sprache aufgeteilt.
- `MicrosoftGame.Config` und `appxmanifest.xml` nennen 39 Ressourcen-Sprachen, darunter de-DE, de-AT, de-CH.
- Die .rpf haben das Format "9FPR" (RPF9). Das Verzeichnis ist gehasht/verschlüsselt. Deutschen Text direkt
  nachweisen konnte ich nicht.
- Das Exe enthält den Text "american.txt" und "%s%s/config/chunklist.txt", aber kein "german".
  Die Sprachen laufen also wohl über Hashes, nicht über Namen.
- Indizien: unter larp kamen Französisch (#2720, Proton) und Brasilianisch-Portugiesisch (#2720, im Menü
  umgeschaltet) sofort. Der Dump hat also andere Sprachen. **Vermutung:** Deutsch ist ebenso drin.
  Sicher wird es erst, wenn er im Menü umschaltet.
- Sprachausgabe bleibt vermutlich Englisch (bei GTA üblich, Vermutung).

## 4. Was VI-M ändern muss

Pflicht: **nichts**. Er stellt die Sprache einmal im Spielmenü um. Der Wert wird im Profil gespeichert und bleibt.
VI-M schreibt nicht in seinen Spielstand (Regel: Finger weg von seinen Einstellungen).

Optional, klein und harmlos:

1. **Log-Hinweis** (empfohlen). Nach dem Laden das Native `GET_CURRENT_LANGUAGE` wie in PR #2539 abfragen
   (Adresse und Prüfung siehe PR, nur lokal).
   Ist `LARP_GAME_LANGUAGE` gesetzt und der Hash passt nicht zu joaat(Kurzcode), eine Zeile loggen:
   "Das Spielprofil hat Sprache X gespeichert; im Spiel Einstellungen → Oberfläche → Sprache umstellen."
   Alternativ ohne Native: beim Start die Datei `SettingsProfileSettings~*/v*/0` nur lesen und `$0x4b62d3b2` prüfen.
2. **XPackage-Slot 0x58** füllen wie vodka: `extern "system" fn user_locale(_: This, size: usize, out: *mut c_char) -> HRESULT`,
   gibt den Namen aus `locale::game_language()` (sonst Host-`GetUserDefaultLocaleName`, sonst "en-US") per `put_string` zurück.
   Bringt für dieses Problem nichts, weil der Titel den Slot nicht ruft. Nur Vollständigkeit.
3. Doku in `locale.rs` korrigieren: Der Override wirkt nur, solange im Profil keine Sprache gespeichert ist.

Nicht empfohlen: den gespeicherten Wert im Speicher oder in der Datei überschreiben, oder ein
"SET_LANGUAGE"-Native suchen und aufrufen. Das greift in seinen Spielstand ein und ist unnötig, weil das Menü es kann.

## 5. Was er im Spiel selbst tun muss

1. Spiel starten, Pausenmenü öffnen.
2. Settings → Interface → Language → **Deutsch**.
3. Prüfen: Menüs sofort deutsch? Ladetipps beim nächsten Laden deutsch? Untertitel deutsch?
4. Danach steht im Profil `$0x4b62d3b2` = `0x64cb58da` (joaat "de"). Erwartung, nicht geprüft.

Gibt es "Deutsch" in der Liste nicht, fehlt der Text im Dump. Dann hilft kein VI-M-Code.
