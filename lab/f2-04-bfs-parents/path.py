import array, os, sys
k=int(sys.argv[1]); n=1<<k; d=f"path-{k}"; os.makedirs(d, exist_ok=True)
off=array.array("Q", [0, 1]); off.extend(range(3, 2*n-2, 2)); off.append(2*n-2)
assert len(off)==n+1
t=array.array("I",[1])
for i in range(1, n-1):
    t.append(i-1); t.append(i+1)
t.append(n-2)
assert len(t)==2*n-2
off.tofile(open(d+"/offsets.u64","wb")); t.tofile(open(d+"/targets.u32","wb"))
open(d+"/sources.txt","w").write("0\n")
