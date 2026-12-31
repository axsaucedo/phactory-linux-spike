# Counts the arrow heads that a source asks for and those that were drawn: python3 -I count-heads.py CRATE_FOLDER REPORT_OF_draw
import re,glob,sys
C,rep=sys.argv[1:]; got={}
for m in re.finditer(r"== (\S+): .*?boxes (\d+), lines (\d+), heads (\d+)",open(rep).read()): got[m[1]]=tuple(map(int,m.groups()[1:]))
bad=0
for n,(b,l,h) in got.items():
    s=open(f"{C}/samples/fresh/{n}.mmd").read()
    s=re.sub(r"%%\{.*?\}%%","",s,flags=re.S); s=re.sub(r'"[^"]*"','"q"',s) if "sequence" not in s else s
    L=[x.strip() for x in s.split("\n") if x.strip() and not x.strip().startswith("%%")]
    if "sequenceDiagram" in s:
        a=sum(1 for x in L if re.match(r"[^:]*?-?-(>>|\))",x) and not x.lower().startswith(("note","participant")))
        op=sum(1 for x in L if re.match(r"[^:>]*?-\)",x)); exp=a-op
    else:
        exp=0; 
        for x in L:
            x=re.sub(r"\|[^|]*\|","",x)
            parts=re.split(r"<?(?:-{2,}>|={2,}>|-\.->|---+(?!>))",re.sub(r"-- ?[^->|]+? ?-->","-->",x)); ar=re.findall(r"<?(?:-{2,}>|={2,}>|-\.->|---+(?!>))",re.sub(r"-- ?[^->|]+? ?-->","-->",x))
            for i,t in enumerate(ar):
                if t.endswith(">"): exp+=len(re.sub(r'\[.*?\]',"",parts[i]).split("&"))*len(re.sub(r'\[.*?\]',"",parts[i+1]).split("&"))
    if exp!=h: bad+=1; print(n,"source",exp,"drawn heads",h)
print(len(got),"compared,",bad,"differ")
