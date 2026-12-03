import subprocess, sys, collections
base = subprocess.run(['git','merge-base','HEAD','MERGE_HEAD'],capture_output=True,text=True).stdout.strip()
def show(rev, path):
    r = subprocess.run(['git','show',f'{rev}:{path}'],capture_output=True)
    return r.stdout.decode('utf-8','replace').split('\n') if r.returncode==0 else None
def changed(a,b):
    out = subprocess.run(['git','diff','--name-only',a,b,'--','*.rs'],capture_output=True,text=True).stdout.split()
    return set(out)
both = changed(base,'HEAD') & changed(base,'MERGE_HEAD')
trivial = lambda l: len(l.strip()) < 12
rows=[]
for p in sorted(both):
    b = show(base,p); o=show('HEAD',p); t=show('MERGE_HEAD',p)
    try: m = open(p,encoding='utf-8').read().split('\n')
    except FileNotFoundError: continue
    if b is None or o is None or t is None: continue
    bc=collections.Counter(b); mc=collections.Counter(m)
    up_added=[l for l in (collections.Counter(t)-bc).elements() if not trivial(l)]
    our_added=[l for l in (collections.Counter(o)-bc).elements() if not trivial(l)]
    lost_up=[l for l in set(up_added) if mc[l]==0]
    lost_our=[l for l in set(our_added) if mc[l]==0]
    rows.append((len(lost_up),len(set(up_added)),len(lost_our),len(set(our_added)),p))
for r in sorted(rows,reverse=True):
    if r[0] or r[2]: print('up lost %4d/%5d  ours lost %4d/%5d  %s'%r)
