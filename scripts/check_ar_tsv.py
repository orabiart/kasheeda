import re, sys
p = "crates/ui-egui/src/i18n/ar.tsv"
seen, rows, bad = set(), 0, []
for n, line in enumerate(open(p, encoding="utf8").read().split("\n"), 1):
    if not line or line.startswith("#"):
        continue
    c = line.split("\t")
    if len(c) != 3:
        bad.append(f"{n}: expected 3 columns, got {len(c)}")
        continue
    ctx, src, tr = c
    if (ctx, src) in seen:
        bad.append(f"{n}: duplicate {src!r}")
    seen.add((ctx, src))
    if sorted(re.findall(r"\{\w+\}", src)) != sorted(re.findall(r"\{\w+\}", tr)) and ctx != "@plural":
        bad.append(f"{n}: placeholder mismatch in {src!r}")
    if not tr.strip():
        bad.append(f"{n}: empty translation")
    rows += 1
print(f"ar.tsv: {rows} rows, {len(bad)} problems")
for b in bad:
    print(b)
sys.exit(1 if bad else 0)
