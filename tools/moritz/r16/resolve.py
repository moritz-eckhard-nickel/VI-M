"""resolve.py FILE ours|theirs[,ours|theirs...]: Konflikt-Hunks einzeln aufloesen (diff3-Stil wird beachtet)."""
import sys
path, picks = sys.argv[1], sys.argv[2].split(',')
lines = open(path, encoding='utf-8', newline='').read().split('\n')
out, i, n = [], 0, 0
while i < len(lines):
    l = lines[i]
    if l.startswith('<<<<<<< '):
        ours, base, theirs, cur = [], [], [], 'o'
        i += 1
        while not lines[i].startswith('>>>>>>> '):
            s = lines[i]
            if s.startswith('||||||| '): cur = 'b'
            elif s.startswith('=======') and cur in 'ob': cur = 't'
            else: {'o': ours, 'b': base, 't': theirs}[cur].append(s)
            i += 1
        pick = picks[min(n, len(picks) - 1)]
        out += ours if pick == 'ours' else theirs if pick == 'theirs' else ours + theirs
        n += 1
    else:
        out.append(l)
    i += 1
open(path, 'w', encoding='utf-8', newline='').write('\n'.join(out))
print(path, n, 'hunks')
