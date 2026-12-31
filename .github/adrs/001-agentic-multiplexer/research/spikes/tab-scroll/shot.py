import sys,os
sys.path.insert(0,'tools'); os.environ['PH_SHADER_SOCK']='~/.ph-ts-shot'
import shadercheck as S
from PIL import Image
S.PH=sys.argv[1]; S.ROWS=12; S.COLS=int(sys.argv[2]); N=int(sys.argv[3]); out=sys.argv[4]
names="garden lantern sea factory phactory phactory phactory auto phactory phactory notes phactory lantern deploy phactory factory phactory phactory harbour phactory phactory phactory phactory phactory phactory".split()[:N]
d=S.Daemon(); ims=[]
try:
    c=S.Client(d); sh=S.Shader()
    for i,n in enumerate(names): d.agent("newtab",f"a{i}",n)
    import re
    f0=c.feed
    def feed(b):
        n58=len(re.findall(rb'58[;:]2',b))
        if n58: print('underline colours',n58)
        f0(re.sub(rb'\x1b\[58;2;\d+;\d+;\d+m',b'',b))
    c.feed=feed
    d.do("kill",pane="p1"); c.run(.5)
    wheel=lambda b,n:c.type(f"\x1b[<{b};20;1M".encode()*n)
    def shot(tag):
        c.run(1.2); r="".join(ch.data[:1] if ch.data[:1]!=S.PLACE else ("@" if ch.data[2:]!="\u030d" else "") for ch in (c.screen.buffer[0][x] for x in range(S.COLS)))
        print(tag.ljust(10),r); bad=[(x,c.screen.buffer[0][x].fg) for x in range(S.COLS) if c.screen.buffer[0][x].data[:1]==S.PLACE and c.screen.buffer[0][x].fg not in c.logos]; print('BAD',bad) if bad else None; ims.append(sh.run(c.image(),c.pal).crop((0,0,S.COLS*16,36)))
    d.do("focus",pane="a0"); shot("rest")
    d.say(f"a{N-1}","ask"); shot("ask last")
    d.say("a1","ask"); wheel(67,300); shot("end")
    d.do("focus",pane=f"a{N-1}"); shot("front last"); c.type(b"\x01"); shot("prefix"); c.type(b"\x1b"); 
    wheel(66,300); shot("start")
    d.do("focus",pane="a0"); shot("front 1")
finally: d.close()
if S.COLS>110: ims=[(lambda o,i:(o.paste(i.crop((0,0,900,36)),(0,0)),o.paste(i.crop((i.width-900,0,i.width,36)),(910,0)),o)[2])(Image.new("RGB",(1810,36),(90,90,90)),i) for i in ims]
o=Image.new("RGB",(ims[0].width,46*len(ims)),(60,60,60))
for k,i in enumerate(ims): o.paste(i,(0,46*k))
o.save(out)
