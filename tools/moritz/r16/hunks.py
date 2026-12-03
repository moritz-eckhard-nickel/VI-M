import sys,re
for p in sys.argv[1:]:
    L=open(p,encoding='utf-8').read().split('\n'); i=0; k=0
    while i<len(L):
        if re.match(r'<{7}( |$)',L[i]):
            k+=1; j=i
            while not re.match(r'>{7}( |$)',L[j]): j+=1
            blk=L[i:j+1]
            print(f'=== {p} #{k} line {i+1} ({len(blk)} lines)')
            if len(blk)>70: blk=blk[:35]+['   ...']+blk[-30:]
            print('\n'.join(blk)); i=j
        i+=1
