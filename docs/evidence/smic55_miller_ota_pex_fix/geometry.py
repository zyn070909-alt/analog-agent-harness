import json
import math
from pathlib import Path

root = Path(__file__).resolve().parent

def receipt(file):
    result = json.loads((root/file).read_text())['detail']['receipt']['result']
    assert result['ok'], result
    return result

def save(file,value):
    (root/file).write_text(json.dumps(value,indent=2)+'\n')

ox, oy, pitch = -7, -5, .5

def grid(x,y):
    ix,iy = (x-ox)/pitch, (y-oy)/pitch
    assert ix == round(ix) and iy == round(iy)
    return int(ix), int(iy)

# Read connectivity from the CDL and associate the real OA pin geometry by name.
connections = {}
for line in (root/'source.cdl').read_text().splitlines():
    tokens = line.split()
    if tokens and tokens[0].startswith('M'):
        connections[tokens[0]] = dict(zip('DGSB',tokens[1:5]))
    if tokens and tokens[0] == 'XCC':
        connections['CC'] = dict(zip(('PLUS','MINUS'), tokens[1:3]))

instances = {i['name']:i for i in receipt('pins.json')['instances']}
assert instances.keys() == connections.keys()
terminals = []
for name, mapping in connections.items():
    instance = instances[name]
    pin_names = {pin['terminal'] for pin in instance['pins']}
    assert pin_names <= mapping.keys()
    for terminal,net in mapping.items():
        if terminal == 'B' and instance['cell'] == 'n12ll':
            assert terminal not in pin_names and net == 'vss'
            continue
        shapes = [{key:pin[key] for key in ('layer','bbox_um')} for pin in instance['pins'] if pin['terminal'] == terminal]
        assert shapes, (name,terminal)
        if name == 'CC':
            # The PCell exposes M1 pins in OA, with continuous via-connected M2
            # bars of the same footprint. Reserve the M2 bars for those nets.
            shapes += [dict(shape,layer='M2') for shape in shapes]
        terminals.append(dict(instance=name,terminal=terminal,net=net,shapes=shapes))

ports = []
for net,(x,y,direction) in {
    'vinn':(-4.5,10,'input'), 'vinp':(4.5,10,'input'),
    'vdd':(0,48,'input_output'), 'vss':(0,-2,'input_output'),
    'ibias':(4,-2.5,'input'), 'vout':(61,25,'output')}.items():
    gx,gy = grid(x,y)
    ports.append(dict(net=net,pin=dict(x=gx,y=gy,layer=1),direction=direction))

# Keep both routing metals out of the capacitor fingers. The two outer
# M1 terminal bars remain available through the normal pin-access router.
x1,y1,x2,y2 = instances['CC']['bbox_um']
assert x1 < x2 and y1 < y2
obstacles = [dict(layer=layer, x1=math.ceil((x1+.25-ox)/pitch),
                  x2=math.floor((x2-.25-ox)/pitch), y1=math.floor((y1-oy)/pitch),
                  y2=math.ceil((y2-oy)/pitch)) for layer in (0,1)]

hints = receipt('gnn.json')['router_hints']
args = dict(**hints, mode='analog_aware',emit_skill=True,origin_x_um=ox,origin_y_um=oy,
            grid_width=145,grid_height=144,pitch_um=pitch,width_um=.20,
            via_cost=1.1,crosstalk_penalty=1.,symmetry_penalty=2.5,
            symmetry_axis_x=grid(0,0)[0], layer_weights=[0,0], obstacles=obstacles,
            nets=[dict(name=net) for net in hints['net_weights']],
            smic55=dict(terminals=terminals,ports=ports,taps=[
                dict(net='vdd',at_um=[0,37.0],nwell_bbox_um=[-1.4,36.4,1.4,37.4]),
                dict(net='vdd',at_um=[8,-.7],nwell_bbox_um=[7.5,-1.0,8.5,-.2]),
                dict(net='vss',at_um=[0,-1.0]),dict(net='vss',at_um=[57,17.15]),
            ]))
save('route-input.json',args)
save('route-tool-input.json',dict(input_file='miller_ota_2stage_pex_fix/route-input.json'))
