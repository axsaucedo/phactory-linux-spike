"""The row in the middle of a glide, off screen, and how many pictures one is. From the top of the repository, with the
packages of make shader-check: python glide.py PICTURE TABS"""
import sys,os,time
sys.path.insert(0,'tools'); os.environ['PH_SHADER_SOCK']='~/.ph-ts-glide'
import shadercheck as S
from PIL import Image
S.ROWS=12; S.COLS=169; N=int(sys.argv[2]); out=sys.argv[1]
names="garden lantern sea factory phactory phactory phactory auto phactory phactory notes phactory lantern deploy phactory factory phactory phactory harbour phactory".split()[:N]
d=S.Daemon(); ims=[]
def row(im): 
    im=im.crop((0,0,S.COLS*16,38)); return im
try:
    c=S.Client(d); c.type(b"\x1b[I"); sh=S.Shader()
    import re; f0=c.feed; c.n=0
    def feed(b): c.n+=1; f0(re.sub(rb'\x1b\[58;2;\d+;\d+;\d+m',b'',b))
    c.feed=feed
    for i,n in enumerate(names): d.agent("newtab",f"a{i}",n)
    d.do("kill",pane="p1"); d.do("focus",pane="a1"); d.look("colours=off"); d.say("a13","ask"); c.run(7)
    def ages(what):
        st=c.pal[16+16]>>8
        for a in (0,16,32,56,90,140,230):
            p=list(c.pal); p[17]=(st*4+a)&0xffffff; ims.append(row(sh.run(c.image(),p)))
        ims.append(Image.new("RGB",(S.COLS*16,10),(200,0,0)))
    ims.append(row(sh.run(c.image(),c.pal)))
    def count(what,b,secs=1.0):
        c.n=0; c.type(b); c.run(secs); print(what,c.n,"pictures")
    w=lambda b,n:f"\x1b[<{b};20;1M".encode()*n
    c.type(w(67,6)); c.run(.06); ages("one on"); c.run(1)
    c.type(w(66,6)); c.run(.06); ages("back"); c.run(1)
    c.type(b"\x1b[<0;168;1M\x1b[<0;168;1m"); c.run(.06); print(hex(c.pal[32]),c.pal[36]); ages("page"); c.run(1)
    c.type(b"\x1b[<0;6;1M\x1b[<0;6;1m"); c.run(1)
    count("one tab",w(67,6)); count("one back",w(66,6))
    c.n=0
    t=time.time()
    for i in range(24): c.type(w(67,1)); c.run(max(0,t+(i+1)*.4/24-time.time()))
    c.run(1); print("swipe of 24 in 0.4 s",c.n)
    c.n=0; c.run(3); print("rest 3 s",c.n)
    d.look("motion=off"); c.run(.5); count("motion=off one tab",w(66,6))
    d.look("motion=on")
finally: d.close()
import shutil; shutil.rmtree("tmp/shader-check",ignore_errors=True)
h=sum(i.height+3 for i in ims); o=Image.new("RGB",(ims[0].width,h),(90,90,90)); y=0
for i in ims: o.paste(i,(0,y)); y+=i.height+3
o.save(out)
