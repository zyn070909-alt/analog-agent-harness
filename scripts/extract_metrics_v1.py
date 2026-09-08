import subprocess
import re
import math
import json
from pathlib import Path

PSF_DIR = Path("psf")
OUTPUT_JSON = Path("metrics.json")

def run_psf(psf_file):
    result = subprocess.run(["psf", "-i", str(psf_file)], capture_output=True, text=True, check=True)
    return result.stdout

def parse_design_variables():
    file_path = PSF_DIR / "designParamVals.info"
    lines = [line.strip() for line in file_path.read_text().splitlines()]
    type_start = value_start = None
    for i, line in enumerate(lines):
        if line == "TYPE": type_start = i
        if line == "VALUE": value_start = i; break
    if type_start is None or value_start is None:
        raise RuntimeError("无法在 designParamVals.info 中找到 TYPE / VALUE")
    variable_names=[]
    pattern=re.compile(r'^"([^"]+)"\s+FLOAT\s+DOUBLE')
    for line in lines[type_start+1:value_start]:
        m=pattern.match(line)
        if m: variable_names.append(m.group(1))
    values=[]
    number_pattern=re.compile(r'^[Ee0-9+\-.]+$')
    for line in lines[value_start+1:]:
        if number_pattern.match(line): values.append(float(line))
    if len(values) < len(variable_names):
        raise RuntimeError("designParamVals.info 中变量数量与数值数量不匹配")
    all_variables=dict(zip(variable_names, values))
    required=["Ib","Cc","Rz"]
    return {k:all_variables[k] for k in required}

def parse_ac():
    text=run_psf(PSF_DIR/"ac.ac")
    freq=None; data=[]
    fp=re.compile(r'^"freq"\s+([Ee0-9+\-.]+)')
    vp=re.compile(r'^"Vout"\s+\(\s*([Ee0-9+\-.]+)\s+([Ee0-9+\-.]+)\s*\)')
    for line in text.splitlines():
        line=line.strip(); m=fp.match(line)
        if m: freq=float(m.group(1)); continue
        m=vp.match(line)
        if m and freq is not None:
            real=float(m.group(1)); imag=float(m.group(2))
            mag=math.hypot(real, imag)
            data.append({"freq":freq,"gain_db":20*math.log10(mag),"phase_deg":math.degrees(math.atan2(imag,real))})
    return data

def parse_noise():
    text=run_psf(PSF_DIR/"noise.noise")
    freq=None; data=[]
    fp=re.compile(r'^"freq"\s+([Ee0-9+\-.]+)')
    npat=re.compile(r'^"in"\s+([Ee0-9+\-.]+)')
    for line in text.splitlines():
        line=line.strip(); m=fp.match(line)
        if m: freq=float(m.group(1)); continue
        m=npat.match(line)
        if m and freq is not None: data.append({"freq":freq,"irn":float(m.group(1))})
    return data

def interpolate_crossing(x1,y1,x2,y2,target_y):
    ratio=(target_y-y1)/(y2-y1)
    return x1+ratio*(x2-x1)

def interpolate_at_frequency(x1,y1,x2,y2,target_x):
    lx1,lx2,lxt=map(math.log10,[x1,x2,target_x])
    ratio=(lxt-lx1)/(lx2-lx1)
    return y1+ratio*(y2-y1)

def extract_metrics():
    ac=parse_ac(); noise=parse_noise()
    gain_db_1hz=min(ac,key=lambda p:abs(p["freq"]-1.0))["gain_db"]
    ugf=phase_at_ugf=None
    for p1,p2 in zip(ac[:-1],ac[1:]):
        g1,g2=p1["gain_db"],p2["gain_db"]
        if g1>=0 and g2<=0:
            ugf=interpolate_crossing(p1["freq"],g1,p2["freq"],g2,0.0)
            phase_at_ugf=interpolate_at_frequency(p1["freq"],p1["phase_deg"],p2["freq"],p2["phase_deg"],ugf)
            break
    if ugf is None: raise RuntimeError("没有找到 0 dB crossing")
    irn=min(noise,key=lambda p:abs(p["freq"]-10.0))["irn"]
    return {"gain_db_1hz":gain_db_1hz,"ugf_hz":ugf,"phase_at_ugf_deg":phase_at_ugf,"pm_deg":180+phase_at_ugf,"irn_10hz_v_sqrt_hz":irn}

if __name__ == "__main__":
    result={"circuit":"TC2_stage","design_variables":parse_design_variables(),"metrics":extract_metrics()}
    OUTPUT_JSON.write_text(json.dumps(result,indent=2))
    print(json.dumps(result,indent=2))
    print(f"Saved to: {OUTPUT_JSON}")
