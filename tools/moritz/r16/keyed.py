import re,sys
p='crates/victory-gpu/src/shader_cache.rs'
s=open(p,encoding='utf-8').read()
m=re.search(r'<<<<<<< HEAD\nconst KEYED: \[&str; (\d+)\] = \[\n((?:    "[A-Z_0-9]+",\n)*)=======\nconst KEYED: \[&str; (\d+)\] = \[\n((?:    "[A-Z_0-9]+",\n)*)>>>>>>> [^\n]*\n',s)
assert m, 'kein KEYED-Konflikt'
add=int(sys.argv[1])
s=s[:m.start()]+'const KEYED: [&str; %d] = [\n'%(int(m.group(1))+add)+m.group(2)+m.group(4)+s[m.end():]
open(p,'w',encoding='utf-8',newline='').write(s)
print('KEYED ->',int(m.group(1))+add)
