# usage: region.py composed.txt pane.txt x0 y0  -> differing cells of pane inside composed
import sys
c=[l.split('\t') for l in open(sys.argv[1]).read().split('\n')[1:]]
p=[l.split('\t') for l in open(sys.argv[2]).read().split('\n')[1:]]
x0,y0=int(sys.argv[3]),int(sys.argv[4]); d=0; text=0; ex=[]
for y,row in enumerate(p):
    for x,cell in enumerate(row):
        if not cell: continue
        cc=c[y+y0][x+x0] if y+y0<len(c) and x+x0<len(c[y+y0]) else '<none>'
        n=lambda s: (' ' if s.split('|')[0]=='' else s.split('|')[0])+'|'+'|'.join(s.split('|')[1:])
        if n(cc)!=n(cell):
            d+=1
            if cc.split('|')[0]!=cell.split('|')[0]: text+=1
            if len(ex)<4: ex.append((y,x,cell[:40],cc[:40]))
print('differing cells',d,'text differs',text, ex)
