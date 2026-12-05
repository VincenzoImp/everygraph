import json,statistics as st,sys
for g in sys.argv[2:]:
    rounds=[];cur=None
    for l in open(f"{sys.argv[1]}/ab-{g}.jsonl"):
        r=json.loads(l)
        if "load" in r: cur={"load":r["load"]}; rounds.append(cur); continue
        if r.get("tool")=="gap": cur["gap"]=r["seconds"]
        else: cur[r["build"]+"-"+r["arm"]]=r["seconds"]; cur[r["build"]+"-"+r["arm"]+"-e"]=r["entries"]
    print(g)
    for c in rounds: print("  load",c["load"],{k:round(v*1e3,1) for k,v in c.items() if k not in("load",) and not k.endswith("-e")})
    def ratio(a,b):
        rs=sorted(c[a]/c[b] for c in rounds if a in c and b in c)
        return round(st.median(rs),3), [round(x,3) for x in rs]
    for a,b in [("new-found","base-found"),("new-hops","base-hops"),("new-found","new-hops"),("new-found","gap"),("base-found","gap"),("new-hops","gap")]:
        print("   ",a,"/",b,ratio(a,b))
    c=rounds[0]; print("    entries base-found",c.get("base-found-e"),"new-found",c.get("new-found-e"))
