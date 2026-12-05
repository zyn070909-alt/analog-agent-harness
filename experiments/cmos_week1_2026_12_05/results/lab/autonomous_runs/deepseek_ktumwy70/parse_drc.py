import re, sys

path = sys.argv[1]
lines = open(path, errors='replace').read().split('\n')
idx = [i for i, l in enumerate(lines) if re.match(r'^[A-Z]+[0-9]*_[0-9]+[a-z]?$', l.strip())]
for k, i in enumerate(idx):
    name = lines[i].strip()
    end = idx[k + 1] if k + 1 < len(idx) else len(lines)
    body = '\n'.join(lines[i + 1:end])
    if 'TOTAL Result Count = 0' in body:
        continue
    print('#####', name)
    print(body[:1500])
    print('-----')
