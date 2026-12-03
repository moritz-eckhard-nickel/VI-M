import sys
p=sys.argv[1]; s=open(p,encoding='utf-8-sig').read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:60]); s=s.replace(a,b)
rep("    [int]$SceneDraws = 1000,        # ab 60 % davon gilt die Szene als geladen (Menue < 100, Ladebild <= 5)\n",
"    [int]$SceneDraws = 1000,        # ab 60 % davon gilt die Szene als geladen (Menue < 100, Ladebild <= 5)\n    [int]$Settle = 25,              # s nach dem Laden ohne Eingabe und ohne Messung (Einblenden, Streaming, kurze Szene)\n")
rep("inputsench-<szene>.txt", "inputs\\bench-<szene>.txt")
rep("function New-Moves([long]$t0, [int]$seconds) {", "function New-Moves([long]$t0, [int]$seconds, [int]$settle) {")
rep("""    $t = $t0 + 3000                       # 3 s ankommen lassen
    $end = $t0 + 3000 + $seconds * 1000""", """    $t = $t0 + $settle * 1000             # erst ankommen lassen
    $end = $t + $seconds * 1000
    $out.Add(('{0} R' -f $t))             # Messung erst ab hier (moritz-input: Zeile R)""")
rep("foreach ($l in (New-Moves $syncAt $Seconds))", "foreach ($l in (New-Moves $syncAt $Seconds $Settle))")
rep("$args1.ForSeconds = $Seconds + 3 }", "$args1.ForSeconds = $Settle + $Seconds }")
rep("# ab 60 % davon gilt", "# ab 60 % davon gilt")
open(p,'w',encoding='utf-8-sig',newline='').write(s); print('ok')
