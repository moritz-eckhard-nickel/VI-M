# Probes every open upstream PR against HEAD of the worktree (read only):
# already in, clean, or conflicting. Writes the scan in pr-scan-voll.txt's
# format, so merge-clean.ps1 can take it.
import json, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

WT = 'E:/gta6/try-wt'
OUT = 'E:/gta6/moritz-local/pr-scan-voll.txt'
d = json.load(open('E:/gta6/moritz-local/open-prs.json', encoding='utf-8-sig'))
head = subprocess.run(['git', '-C', WT, 'rev-parse', 'HEAD'], capture_output=True, text=True).stdout.strip()


def git(*a):
    return subprocess.run(['git', '-C', WT, *a], capture_output=True, text=True, encoding='utf-8', errors='replace')


def probe(x):
    n = x['n']
    ref = f'refs/pr/{n}'
    if git('rev-parse', '-q', '--verify', ref).returncode != 0:
        return n, x, 'FEHLT', 0
    if git('merge-base', '--is-ancestor', ref, head).returncode == 0:
        return n, x, 'schon drin', 0
    if x.get('draft'):
        return n, x, 'Entwurf', 0
    mb = git('merge-base', head, ref).stdout.strip()
    files = len(git('diff', '--name-only', mb, ref).stdout.split()) if mb else 0
    r = git('merge-tree', '--write-tree', '--name-only', head, ref)
    if r.returncode == 0:
        return n, x, 'sauber', files
    conf = [l for l in r.stdout.split('\n')[1:] if l and not l.startswith(('Auto-merging', 'CONFLICT'))]
    return n, x, 'KONFLIKT ' + ' '.join(conf[:12]), files


with ThreadPoolExecutor(6) as ex:
    rows = list(ex.map(probe, d))
lines = []
for n, x, st, files in sorted(rows, key=lambda r: r[0]):
    title = x['title'].replace('\n', ' ')
    lines.append(f"#{n} [{x['user']}] {title} | Dateien {files} | {st}")
open(OUT, 'w', encoding='utf-8').write('\n'.join(lines) + '\n')
from collections import Counter
c = Counter(r[2].split()[0] for r in rows)
print(dict(c))
