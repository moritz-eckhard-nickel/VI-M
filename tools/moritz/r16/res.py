import re
# usage: res.py file choice1 choice2 ... ; choice: o | t | ot | to | @path (text from file)
import sys
p=sys.argv[1]; ch=sys.argv[2:]
L=open(p,encoding='utf-8').read().split('\n'); out=[]; i=0; k=0
while i<len(L):
    if re.match(r'<{7}( |$)',L[i]):
        o=[];b=[];t=[]; cur=o; i+=1
        while not re.match(r'>{7}( |$)',L[i]):
            if re.match(r'\|{7}( |$)',L[i]): cur=b
            elif L[i]=='=======' : cur=t
            else: cur.append(L[i])
            i+=1
        c=ch[k] if k<len(ch) else '?'; k+=1
        if c=='o': out+=o
        elif c=='t': out+=t
        elif c=='ot': out+=o+t
        elif c=='to': out+=t+o
        elif c.startswith('@'): out+=open(c[1:],encoding='utf-8').read().rstrip('\n').split('\n')
        else: raise SystemExit(f'no choice for hunk {k}')
    else: out.append(L[i])
    i+=1
assert k==len(ch),(k,len(ch))
open(p,'w',encoding='utf-8',newline='').write('\n'.join(out)); print(p,'resolved',k)
