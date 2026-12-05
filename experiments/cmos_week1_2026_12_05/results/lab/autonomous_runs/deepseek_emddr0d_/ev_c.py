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
