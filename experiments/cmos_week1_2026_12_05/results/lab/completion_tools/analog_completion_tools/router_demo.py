"""Reproducible abstract routing experiment; no PDK or LLM claim."""
import csv
import heapq
import json
from pathlib import Path
import time

SIZE = 21
START, GOAL = (2, 10, 0), (18, 10, 0)

def valid(p, blocked):
    x, y, layer = p
    return 0 <= x < SIZE and 0 <= y < SIZE and layer in (0, 1) and p not in blocked

def route(blocked):
    def h(p):
        return abs(p[0]-GOAL[0]) + abs(p[1]-GOAL[1]) + 4*(p[2] != GOAL[2])
    queue = [(h(START), 0, START)]
    distance, previous = {START: 0}, {}
    while queue:
        _, cost, p = heapq.heappop(queue)
        if cost != distance[p]:
            continue
        if p == GOAL:
            path = [p]
            while p in previous:
                p = previous[p]
                path.append(p)
            return path[::-1]
        x, y, layer = p
        for q in [(x+1,y,layer), (x-1,y,layer), (x,y+1,layer),
                  (x,y-1,layer), (x,y,1-layer)]:
            # A via requires both landing sites to be free.
            if not valid(q, blocked):
                continue
            new_cost = cost + (4 if q[2] != layer else 1)
            if new_cost < distance.get(q, float('inf')):
                distance[q], previous[q] = new_cost, p
                heapq.heappush(queue, (new_cost+h(q), new_cost, q))
    return None

def check(path, blocked):
    if path is None:
        return {'connected': False, 'valid': False, 'length_grid': None, 'vias': None}
    ok = path[0] == START and path[-1] == GOAL and all(valid(p,blocked) for p in path)
    length, vias = 0, 0
    for a,b in zip(path,path[1:]):
        planar = abs(a[0]-b[0])+abs(a[1]-b[1])
        if a[2] == b[2]:
            ok = ok and planar == 1
            length += planar
        else:
            ok = ok and planar == 0 and abs(a[2]-b[2]) == 1
            vias += 1
    return {'connected': True, 'valid': bool(ok), 'length_grid': length, 'vias': vias}

def render(path, blocked, target):
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="900" height="490" viewBox="0 0 900 490">',
             '<rect width="900" height="490" fill="#f7f8fa"/>']
    for layer in (0,1):
        offset = 20 + layer*450
        parts.append(f'<text x="{offset}" y="24" font-family="sans-serif">Abstract metal layer {layer+1}</text>')
        for x,y,z in blocked:
            if z == layer:
                parts.append(f'<rect x="{offset+x*20}" y="{40+y*20}" width="19" height="19" fill="#aab2bf"/>')
        if path:
            for a,b in zip(path,path[1:]):
                if a[2] == b[2] == layer:
                    parts.append(f'<path d="M {offset+a[0]*20+10} {50+a[1]*20} L {offset+b[0]*20+10} {50+b[1]*20}" stroke="#1868b7" stroke-width="4"/>')
                elif a[2] != b[2]:
                    parts.append(f'<circle cx="{offset+a[0]*20+10}" cy="{50+a[1]*20}" r="6" fill="#d98119"/>')
        for label,p in [('S',START),('T',GOAL)]:
            if p[2] == layer:
                parts.append(f'<text x="{offset+p[0]*20+5}" y="{55+p[1]*20}" fill="#a92323" font-family="sans-serif">{label}</text>')
    target.write_text(''.join(parts)+'</svg>')

def main():
    output = Path(__file__).parent/'routing_results'
    output.mkdir(exist_ok=True)
    cases = {
        'open': set(),
        'detour': {(10,y,z) for y in range(4,17) for z in (0,1)},
        'via_required': {(10,y,0) for y in range(SIZE)},
        'blocked': {(10,y,z) for y in range(SIZE) for z in (0,1)},
    }
    rows=[]
    for name,blocked in cases.items():
        direct=[(x,10,0) for x in range(2,19)]
        for method in ('fixed_straight_reference','astar'):
            t=time.perf_counter()
            path=direct if method == 'fixed_straight_reference' else route(blocked)
            elapsed=time.perf_counter()-t
            result=check(path,blocked)
            row={'case':name,'method':method,**result,'elapsed_s':elapsed}
            rows.append(row)
            if method == 'astar':
                expected=name!='blocked'
                assert result['connected'] == expected
                assert not expected or result['valid']
                if name=='via_required':
                    assert result['vias'] == 2
                render(path,blocked,output/(name+'.svg'))
            (output/(name+'_'+method+'.json')).write_text(json.dumps(
                {'scope':'abstract_grid_only_not_PDK_or_LLM', 'metrics':row,
                 'start':START,'goal':GOAL,'grid_size':SIZE,'via_cost':4,
                 'blocked':sorted(blocked),'path':path},indent=2))
    with (output/'metrics.csv').open('w',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=list(rows[0]))
        writer.writeheader(); writer.writerows(rows)
    print(json.dumps(rows,indent=2))
    print('Validated 4 cases; results:',output)

if __name__=='__main__':
    main()
