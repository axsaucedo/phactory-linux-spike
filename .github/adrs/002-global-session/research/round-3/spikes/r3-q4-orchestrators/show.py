"""Prints a stream-json record of claude -p as a short timeline: show.py FILE [WIDTH]"""
import json, sys
w = int(sys.argv[2]) if len(sys.argv) > 2 else 260
for line in open(sys.argv[1]):
    try: e = json.loads(line)
    except ValueError: continue
    who = 'worker' if e.get('parent_tool_use_id') else 'LEAD'
    t = e.get('type')
    if t in ('assistant', 'user'):
        c = e['message']['content']
        for b in ([{'type': 'text', 'text': c}] if isinstance(c, str) else c):
            s = b.get('text') or b.get('input') or b.get('content') or ''
            print(who, t, b['type'], b.get('name', ''), json.dumps(s, ensure_ascii=False)[:w])
    elif t == 'system':
        print('--', e.get('subtype'), json.dumps({k: v for k, v in e.items() if k not in ('type','subtype','uuid','session_id','tools','slash_commands','skills','agents','plugins','mcp_servers')}, ensure_ascii=False)[:w])
    elif t == 'result':
        print('RESULT turns', e.get('num_turns'), 'usd', e.get('total_cost_usd'), json.dumps({m: {k: v for k, v in u.items() if 'okens' in k} for m, u in e.get('modelUsage', {}).items()})[:500], '\n   ', (e.get('result') or '')[:w*3])
