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
