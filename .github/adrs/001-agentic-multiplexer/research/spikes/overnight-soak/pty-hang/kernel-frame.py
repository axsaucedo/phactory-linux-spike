# name the sleep at a return address: disassemble before it, resolve adrp+add strings
import subprocess,sys,re,struct
K='/System/Library/Kernels/kernel.release.t6000'; B=0xfffffe0007308000
data=open(K,'rb').read()
segs=[]
ncmds=struct.unpack_from('<I',data,16)[0]; o=32
for _ in range(ncmds):
    c,s=struct.unpack_from('<II',data,o)
    if c==0x19:
        va,vs,fo,fs=struct.unpack_from('<QQQQ',data,o+24); segs.append((va,vs,fo))
    o+=s
def rd(a,n=60):
    for va,vs,fo in segs:
        if va<=a<va+vs: return data[fo+a-va:fo+a-va+n]
def s(a):
    b=rd(a); 
    if not b: return None
    b=b.split(b'\0')[0]
    return b.decode() if len(b)>2 and all(32<=x<127 for x in b) else None
for off in map(int,sys.argv[2:]):
    a=B+off; n=int(sys.argv[1])
    out=subprocess.run(['xcrun','objdump','-d','--no-show-raw-insn',f'--start-address={a-4*n:#x}',f'--stop-address={a+16:#x}',K],capture_output=True,text=True).stdout
    reg={}; print('=====',off,hex(a))
    for l in out.split('\n'):
        m=re.match(r'\s*([0-9a-f]+):\s+(\S+)\s*(.*)',l)
        if not m: continue
        ad,op,ar=int(m[1],16),m[2],m[3]; note=''
        m2=re.match(r'(x\d+), (?:0x)?([0-9a-f]+)',ar) if op=='adrp' else None
        if op=='adrp' and m2:
            w=struct.unpack('<I',rd(ad,4))[0]; imm=((w>>5&0x7ffff)<<2|(w>>29&3)); imm=imm-(1<<21) if imm>>20 else imm
            reg[m2[1]]=(ad&~0xfff)+(imm<<12)
        m3=re.match(r'(x\d+), (x\d+), #(0x[0-9a-f]+|\d+)',ar)
        if op=='add' and m3 and m3[2] in reg:
            v=reg[m3[2]]+int(m3[3],0); reg[m3[1]]=v; t=s(v); note=f'   ; "{t}"' if t else ''
        print(f"{ad-B:>8} {op} {ar}{note}"+('   <== return' if ad==a else ''))
