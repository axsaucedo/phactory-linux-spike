# Splits a copy of src/ in tmp/split/ into core.rs and five child files, by
# moving whole items. Run from the repository root after copying src/ there.

import re,os
p='tmp/split/src/core.rs'; L=open(p).read().split('\n')
head=[l for l in L[8:27]]
def block(start):  # item starting at line idx (with docs/attrs) to its end
    s=start
    while re.match(r'\s*(///|#\[)',L[s-1]): s-=1
    ind=re.match(r'\s*',L[start]).group()
    e=start
    if not (L[start].rstrip().endswith(';') ):
        while L[e]!=ind+'}': e+=1
    return s,e
def find(rx):
    k=[i for i,l in enumerate(L) if re.match(rx,l)]; assert len(k)==1,(rx,k); return k[0]
M=lambda n: find(r'    (pub )?fn '+n+r'\b')
F=lambda n: find(r'(pub )?fn '+n+r'\b')
T=lambda n: find(r'(pub )?(struct|enum|type|const|impl) '+n+r'\b')
plan={
 'pane':dict(top=['MAX_PENDING_INPUT','PTY_CREDIT','READY_WAIT','Seen'],fn=['status_names'],raw=['struct Fx','impl vt::Effects','struct InputQ','impl InputQ','struct Credit|pub struct Credit','impl Credit','pub struct Pane','impl Pane','impl Drop for Pane'],m=['start_pane','fg_info','fg_job','fg_agent','apply_facts','learn'],free=['agent_kind','hex','palette'],const=['LEARN_AFTER']),
 'keys':dict(raw=['enum Drag'],m=['input_events','type_key','detach_from','log_key','root_binding','root_binding_do','repeated','here','binding','mouse','drag_to','drag_end'],free=['is_vim','resize_dir','mouse_bytes','paste'],const=['RESIZE_STEP','REPEAT_TIME','CLICK_TIME','WHEEL_ROWS']),
 'render':dict(raw=['struct Client'],m=['render','compose','shown'],free=['folder_name','cursor_shape'],const=['CLIENT_BEHIND']),
 'requests':dict(raw=['type Wait'],m=['wait','end_waits','request','snapshot'],free=[],const=[]),
 'saved':dict(raw=['struct Saved ','struct SavedPane'],m=['saved','save','kill_orphans','restore'],free=['is_shell','resume_argv'],const=[]),
}
taken=[None]*len(L); files={}
for f,d in plan.items():
    tops=[];ms=[]
    idx=[T(x) for x in d.get('top',[])]+[F(x) for x in d.get('fn',[])]+[find(r'('+x+r')') for x in d['raw']]+[T(x) for x in d['const']]+[F(x) for x in d['free']]
    for i in idx:
        s,e=block(i); tops.append((s,e))
    for n in d['m']:
        s,e=block(M(n)); ms.append((s,e))
    for s,e in tops+ms:
        for k in range(s,e+1): assert taken[k] is None,(f,k,taken[k]); taken[k]=f
    def pub(ls):
        out=[]
        for l in ls:
            out.append(re.sub(r'^(    )?(fn|struct|enum|type|const) ',lambda m:(m.group(1) or '')+'pub(super) '+m.group(2)+' ',l) if True else l)
        return out
    body=[]
    for s,e in sorted(tops):
        ls=L[s:e+1]
        hdr=next(l for l in ls if not re.match(r'\s*(///|#\[)',l))
        is_impl=hdr.startswith('impl')
        if 'Effects' in hdr or 'Drop' in hdr: pass
        else: ls=pub(ls)
        if 'struct' in hdr: ls=[re.sub(r'^    (\w+): ',r'    pub(super) \1: ',l) for l in ls]
        body+=ls+['']
    if ms:
        body+=['impl Core {']
        for s,e in sorted(ms): body+=pub(L[s:e+1])+['']
        body[-1:]=['}','']
    files[f]=body
rest=[l for k,l in enumerate(L) if taken[k] is None]
txt='\n'.join(rest); txt=re.sub(r'\n{3,}','\n\n',txt)
i=txt.index('/// How long a closed')
mods=''.join(f'mod {f};\n' for f in sorted(files))
txt=txt.replace('use crate::input::{',mods+'\nuse crate::input::{',1)
uses='\n'.join(sorted(['use keys::*;','use pane::*;','use render::*;','use requests::*;','use saved::*;']))
txt=txt.replace('use std::cell::RefCell;',uses+'\nuse std::cell::RefCell;',1)
open(p,'w').write(txt)
os.makedirs('tmp/split/src/core',exist_ok=True)
for f,b in files.items(): open(f'tmp/split/src/core/{f}.rs','w').write('use super::*;\n\n'+'\n'.join(b).rstrip()+'\n')
