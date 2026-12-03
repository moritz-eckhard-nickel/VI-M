# Handtest R23 (Moritz, 2026-12-01 ab 17:51, Profil performance = R22-Schalter + THIN_THREADS=8)

| Beobachtung | Vermutung / Spur |
|---|---|
| „Todessterne der PS5" im Bild | Rückfrage offen, was genau gemeint ist |
| Innenraum des Hauses: Licht und Schatten pulsieren, wie ein Tag-Nacht-Wechsel in 20 s (leicht) | Belichtung bzw. Ambient (vgl. Memory black-fade-in-ambient-suspect) |
| Boden: leichte, sich bewegende Vierecke | evtl. Staubpartikel ohne Textur |
| Blick auf den Boden: 16–17 fps | weniger Szene → schneller; stützt: Last hängt an Szene/Draws/GPU |
| Spiegelungen kaputt (z. B. an Autos) | Log: 962 Ray-Tracing-Durchgänge pro Bild absichtlich weggelassen („without the structure builder") |
| Minimum nie unter ~8 fps | gut |
| Handy im Auto: Hände 1,5 s weiß | Texturschlange hängt ~20 Bilder hinterher (≈1,7 s bei 12 fps); MIP_SKIP sollte helfen |
| Handy in Ego-Sicht: manchmal 2 s bis der Bildschirm da ist | gleiche Spur (Textur/Render-Target nachladen) |
| 18:05 / 18:11: neongrüne Bäume in der Ferne wieder da | LOD/Impostor-Texturen; alter Bekannter |

Wunsch: als Nächstes Lauf mit Frame Generation 2x und Limit 10 echte fps → moritz-start-fg10.ps1.

## FG-Lauf (Framegen 2x, Limit 10 echte fps, ab 18:14)
| Zeit | Beobachtung | Vermutung / Spur |
|---|---|---|
| 18:33–34 | Whirlpool komplett kaputt | Wasser-/Refraktions-Shader; Screenshot fehlt |
| 18:45 | Gebüsch und Gras weiß (vorher kaum) | FG braucht 1,5–2 GB VRAM → mehr Verdrängung |
| Fahren | einmal schwarze Flecken im Boden | Texturen fehlen bzw. überlagern sich |
| Fahren, schnell | Ferntexturen, Autos mit ~10 Polygonen; 1–2 s bis sie nach und nach scharf werden | Streaming kommt nicht hinterher (LOD + Texturen); MIP_SKIP / mehr VRAM |
| zufällig | weiße Straßenteile | dieselbe Spur |
| 18:38 | Bäume und Büsche 3–4 s lang weiß | Verdrängung/Nachladen; Log-Minute prüfen |
| FG, Screenshot | Alle Pflanzen (Hecke, Palmen, Büsche) weiß, Zaun-Planen schwarz, Gebäude/Auto/Straße ok; FPS-Anzeige 9,9 | nur Pflanzen: Alpha-getestete Blatt-Texturen (per Index gewählt) warten in der Schlange, solange steht der Platzhalter da; Bild: shots/handtest-r23-fg-weisse-pflanzen.webp |
| 18:48, Screenshot | Zickzack/Rauten-Linien auf Wasser und Boden, auch in vielen Schattierungen und Spiegelungen | eher falsch zugeordnete Textur bzw. Ansicht (Format, Swizzle oder Adressierung einer Detail-/Normalen-Textur) oder Kachelraster einer Licht-/Schattenpass, kein Geometriefehler; Pass per Capture finden; Bild: shots/handtest-r23-fg-zickzack.webp |

## R23c (MIP_SKIP=1, ab ~19:10)
- Moritz: kein sichtbarer Unterschied, spürbar bessere Framerate.
- Im Spiel DLSS von 540p auf 720p umgestellt: +1,2 fps (!). Stützt Hypothese 1/4 aus denkarbeit-r25: Die GPU ist nicht pixelgebunden. Möglicher Grund für den Gewinn: weniger negativer LOD-Bias bei 720p (DLSS verschiebt die Mips je nach Skalierung). Menü-Einstellung wird gespeichert (VICTORY_MENU_DLSS) und schlägt --dlss: vor dem nächsten Autotest prüfen.
