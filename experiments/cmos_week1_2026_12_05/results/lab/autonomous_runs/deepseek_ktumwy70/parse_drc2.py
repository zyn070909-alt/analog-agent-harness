import re, sys

path = sys.argv[1]
lines = open(path, errors='replace').read().split('\n')

blocks = []
for i, l in enumerate(lines):
    m = re.match(r'^(\d+)\s+\d+\s+2\s+\w{3}\s+\d+\s+\d+:\d+:\d+\s+\d{4}', l.strip())
    if m:
        name = lines[i - 1].strip()
        blocks.append((name, i, int(m.group(1))))

for name, i, cnt in blocks:
    print('#####', name, 'count=', cnt)
    print(lines[i].strip())
    print('\n'.join(lines[i + 1:i + 120]))
    print('-----')
