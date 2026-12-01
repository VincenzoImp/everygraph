import json,os,sys
for l in open(sys.argv[1]):
    r=json.loads(l); o=r.get('out')
    if not o: print(r['tag'], r['exit'], r.get('stderr','')[-300:]); continue
    c=o['cache']
    g=o['graph']; g = 'friendster' if g=='friendster' else g
    size=os.path.getsize(f"../stores/{g}/adjacency.data")
    print(f"{r['tag']:24} Q={o['modularity']:.5f} read={c['bytes_read']/size:6.2f} scan={c['scan_bytes']/size:5.2f} refine={c['refine_bytes']/size:6.2f} sweeps={o['stats'][0]['sweeps']} comm={o['communities']} t={o['seconds_all'][0]:.2f} rss={o.get('rss_peak',0)/2**30:.2f}G h={o['hash_levels']} load={r['load']:.0f}")
