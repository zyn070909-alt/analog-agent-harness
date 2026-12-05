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
