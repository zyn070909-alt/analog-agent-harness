import sys,struct,json

def r8(b):
    v=struct.unpack('>Q',b)[0]
    s=-1.0 if v>>63 else 1.0
    m=v&0x00ffffffffffffff
    return s*m*(16.0**(((v>>56)&0x7f)-64))/(2.0**56)

def dcv(dt,b):
    if dt==2: return struct.unpack('>h',b)[0]
    if dt==3: return struct.unpack('>i',b)[0]
    return None
def parse(p):
    d=open(p,'rb').read()
    st={};cur=None;nm=None;sh=None;u=1e-6;i=0
    while i+4<=len(d):
        ln=struct.unpack('>H',d[i:i+2])[0]
        if ln<4: break
        rt=d[i+2];dt=d[i+3];b=d[i+4:i+ln];i+=ln
        if rt==3: u=r8(b[8:16])
        elif rt==5: cur=[];nm=None;sh=None
        elif rt==6 and cur is not None and nm is None:
            nm=b.decode('ascii','replace').strip()
        elif rt==7:
            if nm: st[nm]=cur
            cur=None;nm=None;sh=None
        elif rt in (8,9) and cur is not None:
            sh={'kind':'B' if rt==8 else 'P'};cur.append(sh)
        elif rt==17: sh=None
        elif sh is not None:
            if rt==13: sh['layer']=dcv(dt,b)
            elif rt==14: sh['dt']=dcv(dt,b)
            elif rt==15: sh['w']=abs(dcv(dt,b))
            elif rt==16: sh['xy']=struct.unpack('>%di'%(len(b)//4),b)
    return st,u
st,u=parse(sys.argv[1])
top=sys.argv[2];lay=int(sys.argv[3]);um=u*1e6
out={'gds':sys.argv[1],'top':top,'dbu_um':um,'cells':sorted(st),'shapes':[]}
for s in st.get(top,[]):
    if s.get('layer')!=lay or s.get('dt')!=0: continue
    xy=s['xy']
    pts=[[round(xy[j]*um,4),round(xy[j+1]*um,4)] for j in range(0,len(xy),2)]
    e={'kind':s['kind'],'xy':pts}
    if s['kind']=='P': e['width_um']=round(s.get('w',0)*um,4)
    out['shapes'].append(e)
print(json.dumps(out,indent=1))
