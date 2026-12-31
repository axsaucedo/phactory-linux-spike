import json,os,glob,sqlite3,time,sys
from multiprocessing import Pool
R=os.path.expanduser('~/.claude/projects')
def txt(m):
    c=m.get('content')
    if isinstance(c,str): return c
    if isinstance(c,list): return ' '.join(b.get('text','') for b in c if isinstance(b,dict) and b.get('type')=='text')
    return ''
def one(p):
    sid=os.path.basename(p)[:-6]; title=None;cust=None;cwd=None;br=None;first=None;last=None;users=[];pr=None;edits=0;ep=None
    for l in open(p,'rb'):
        if b'"type":"user"' in l or b'ai-title' in l or b'custom-title' in l or (cwd is None and b'"cwd"' in l) or b'pr-link' in l:
            try:d=json.loads(l)
            except: continue
            t=d.get('type')
            if t=='ai-title': title=d.get('aiTitle')
            elif t=='custom-title': cust=d.get('customTitle') or d.get('title')
            elif t=='pr-link': pr=d.get('prUrl')
            elif t=='user' and not d.get('isMeta') and not d.get('isSidechain'):
                s=txt(d.get('message') or {})
                if s and not s.startswith('<'): users.append(s[:2000])
            if d.get('cwd') and not cwd: cwd=d['cwd']
            if d.get('gitBranch') and not br: br=d['gitBranch']
            if d.get('entrypoint') and not ep: ep=d['entrypoint']
            ts=d.get('timestamp')
            if ts:
                first=first or ts; last=ts
    st=os.stat(p)
    return (sid,cust or title or '',cwd or '',br or '',ep or '',first or '',last or '',pr or '',len(users),st.st_size,users[0][:300] if users else '',' \n'.join(users))
if __name__=='__main__':
    fs=glob.glob(R+'/*/*.jsonl'); t=time.time()
    with Pool(8) as pool: rows=pool.map(one,fs,chunksize=20)
    t1=time.time()
    if os.path.exists('idx.db'): os.remove('idx.db')
    db=sqlite3.connect('idx.db')
    db.execute('create table s(sid text,title,cwd,branch,entry,first_ts,last_ts,pr,n_user,bytes,first_prompt)')
    db.execute("create virtual table f using fts5(title,first_prompt,body,cwd,content='',tokenize='porter unicode61')")
    for i,r in enumerate(rows):
        db.execute('insert into s values(?,?,?,?,?,?,?,?,?,?,?)',r[:11])
        db.execute('insert into f(rowid,title,first_prompt,body,cwd) values(?,?,?,?,?)',(i+1,r[1],r[10],r[11],r[2]))
    db.commit()
    print('rows',len(rows),'extract s',round(t1-t,1),'insert s',round(time.time()-t1,1),'db MB',os.path.getsize('idx.db')/1e6)
