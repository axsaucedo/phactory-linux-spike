import sys
for i,l in enumerate(sys.stdin.read().split('\n')):
    if i==0: print(l); continue
    print(''.join((c.split('|')[0] or ' ') for c in l.split('\t') if c).rstrip())
