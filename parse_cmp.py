import re
lines = [l.split('Z ', 1)[-1] for l in open('/tmp/log_cmp.txt', errors='replace')]
cur = None
mode = None
data = {}
for l in lines:
    m = re.match(r'== round (\d), (\w+)', l)
    if m:
        cur = (m.group(1), m.group(2))
        mode = None
        continue
    if l.startswith('-- mean of 3 runs'):
        mode = 'mean'
        data.setdefault(cur, {})
        continue
    if l.startswith('-- run'):
        mode = None
        continue
    if mode == 'mean' and cur:
        mm = re.match(r'\s*(.+?)\s{2,}([\d.]+) ms', l)
        if mm:
            data[cur][mm.group(1).strip()] = float(mm.group(2))
keys = ['create 10 000 objects', 'the call, params reused (10 000)', '10 000 calls that only read',
        'save .ka (10k objects)', 'export .pdf (10k objects)', 'export .svg (10k objects)',
        'open .ka (10k objects)', 'path.moveAnchor ×1000']
cols = [('1', 'old'), ('1', 'new'), ('1', 'mid'), ('2', 'old'), ('2', 'new'), ('2', 'mid')]
print(f"{'metric':36} " + " ".join(f"{p:>9}" for p in ['r1old', 'r1new', 'r1mid', 'r2old', 'r2new', 'r2mid']))
for k in keys:
    row = []
    for c in cols:
        v = data.get(c, {}).get(k)
        row.append(f"{v:9.1f}" if v else f"{'-':>9}")
    print(f"{k[:36]:36} " + " ".join(row))
