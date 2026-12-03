import sys
p=sys.argv[1]; s=open(p,encoding='utf-8-sig').read()
def rep(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a[:60]); s=s.replace(a,b)
rep('    volatile string waitInfo = "";',
'''    volatile string waitInfo = "";
    // Messfenster ab einer "R"-Zeile (Benchmark: erst messen, wenn die Szene steht und gelaufen wird).
    DateTime measureFromUtc = DateTime.MinValue;
    long measureFromRec = long.MinValue;''')
rep('''                    case "K":
                        {
                            ushort vk''','''                    case "R":
                        measureFromUtc = DateTime.UtcNow; measureFromRec = at;
                        Say("Messung ab hier");
                        break;
                    case "K":
                        {
                            ushort vk''')
rep('''            DateTime startUtc = DateTime.UtcNow;''','''            DateTime startUtc = DateTime.UtcNow;
            measureFromUtc = DateTime.MinValue; measureFromRec = long.MinValue;''')
rep('''        List<double> f2 = Fps(s, 1), fg2 = Fps(s, 2);''','''        if (measureFromRec != long.MinValue)
        {
            List<double[]> kept = new List<double[]>();
            foreach (double[] x in s) if (x[0] >= measureFromRec) kept.Add(x);
            s = kept;
            if (measureFromUtc > from) from = measureFromUtc.AddSeconds(-5);   // unten kommen 5 s dazu
        }
        List<double> f2 = Fps(s, 1), fg2 = Fps(s, 2);''')
open(p,'w',encoding='utf-8-sig',newline='').write(s); print('ok')
