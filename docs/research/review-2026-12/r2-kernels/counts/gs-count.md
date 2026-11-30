# Count: how much a block Gauss–Seidel PageRank could use fresh values

A count that does not depend on the machine's load (CLAUDE.md § 3, exploratory). Taken
on 2026-11-30 by the r2-kernels review, load average about 1.

**What it counts.** A deterministic block Gauss–Seidel sweep (fixed blocks of 2^s nodes
in storage order, Jacobi between blocks, in-order updates inside a block) can use a value
already updated in the same sweep only for an in-list entry u of v with u in v's block
and u < v. The count gives that share of all adjacency entries, for blocks of 2^12, 2^16
and 2^20 nodes, and for one sequential sweep over the whole graph (always 50% on a
symmetric graph). The share is an upper bound on how much of the Gauss–Seidel effect a
block form keeps (inference: iteration savings are not linear in it).

**Input and command.** The registry CSRs (symmetric, sorted, input order); one
sequential pass, one core, under a 4 GB limit:

```sh
gcc -O2 -o gs_count gs_count.c
for g in orkut lj twitter-sym friendster web-google roadnet-ca; do
  systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=0 \
    nice -n 10 ./gs_count /home/tux/graphlab/data/csr/$g
done
```

**Program** (`gs_count.c`):

```c
// For block Gauss-Seidel in storage order: the share of adjacency entries (v <- u) with
// u in the same block as v and u < v (a value already updated in this sweep), for
// several block widths. Symmetric CSR, so the in-list of v is its list.
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>
static void *map(const char *p, size_t *len){int fd=open(p,O_RDONLY); if(fd<0){perror(p);exit(1);} struct stat st; fstat(fd,&st); *len=st.st_size; void *a=mmap(0,*len,PROT_READ,MAP_PRIVATE,fd,0); if(a==MAP_FAILED){perror("mmap");exit(1);} madvise(a,*len,MADV_SEQUENTIAL); close(fd); return a;}
int main(int argc,char**argv){
  char p1[4096],p2[4096]; snprintf(p1,4096,"%s/offsets.u64",argv[1]); snprintf(p2,4096,"%s/targets.u32",argv[1]);
  size_t lo,lt; uint64_t *off=map(p1,&lo); uint32_t *t=map(p2,&lt); uint64_t n=lo/8-1, m=off[n];
  int sh[]={12,16,20,63}; int ns=4; uint64_t fwd[4]={0};
  for(uint64_t v=0;v<n;v++) for(uint64_t j=off[v];j<off[v+1];j++){ uint64_t u=t[j]; if(u<v) for(int s=0;s<ns;s++){ if(sh[s]==63 || (u>>sh[s])==(v>>sh[s])) fwd[s]++; } }
  printf("graph=%s n=%lu entries=%lu\n",argv[1],n,m);
  for(int s=0;s<ns;s++) printf("block=%s%d  earlier-in-block entries=%lu  share=%.4f\n", sh[s]==63?"whole graph (sequential GS), 2^":"2^", sh[s]==63?0:sh[s], fwd[s], (double)fwd[s]/m);
  return 0;}
```

**Output.**

```text
graph=/home/tux/graphlab/data/csr/orkut n=3072441 entries=234370166
block=2^12  earlier-in-block entries=8630114  share=0.0368
block=2^16  earlier-in-block entries=16759096  share=0.0715
block=2^20  earlier-in-block entries=70238740  share=0.2997
block=whole graph (sequential GS), 2^0  earlier-in-block entries=117185083  share=0.5000
graph=/home/tux/graphlab/data/csr/lj n=3997962 entries=69362378
block=2^12  earlier-in-block entries=5245463  share=0.0756
block=2^16  earlier-in-block entries=8226573  share=0.1186
block=2^20  earlier-in-block entries=22723129  share=0.3276
block=whole graph (sequential GS), 2^0  earlier-in-block entries=34681189  share=0.5000
graph=/home/tux/graphlab/data/csr/twitter-sym n=41652230 entries=2405026092
block=2^12  earlier-in-block entries=132563362  share=0.0551
block=2^16  earlier-in-block entries=247011422  share=0.1027
block=2^20  earlier-in-block entries=385484403  share=0.1603
block=whole graph (sequential GS), 2^0  earlier-in-block entries=1202513046  share=0.5000
graph=/home/tux/graphlab/data/csr/friendster n=65608366 entries=3612134270
block=2^12  earlier-in-block entries=2116092  share=0.0006
block=2^16  earlier-in-block entries=12643558  share=0.0035
block=2^20  earlier-in-block entries=124629450  share=0.0345
block=whole graph (sequential GS), 2^0  earlier-in-block entries=1806067135  share=0.5000
graph=/home/tux/graphlab/data/csr/web-google n=875713 entries=8644102
block=2^12  earlier-in-block entries=19918  share=0.0023
block=2^16  earlier-in-block entries=312443  share=0.0361
block=2^20  earlier-in-block entries=4322051  share=0.5000
block=whole graph (sequential GS), 2^0  earlier-in-block entries=4322051  share=0.5000
graph=/home/tux/graphlab/data/csr/roadnet-ca n=1965206 entries=5533214
block=2^12  earlier-in-block entries=2359724  share=0.4265
block=2^16  earlier-in-block entries=2655742  share=0.4800
block=2^20  earlier-in-block entries=2759896  share=0.4988
block=whole graph (sequential GS), 2^0  earlier-in-block entries=2766607  share=0.5000
```

**Reading.**
- In input order, blocks of 65,536 nodes keep almost none of the Gauss–Seidel effect on
  social graphs: 0.35% of entries on Friendster, 7–12% on orkut, lj and twitter-sym,
  against 50% for a sequential sweep.
- Road graphs keep almost all of it: roadnet-ca 48% at 2^16 (its ids follow geography).
- So a deterministic block Gauss–Seidel helps only after a locality order (Rabbit,
  community order, the m1-14 relabel) or on road-like graphs. GoGraph's reorder targets
  exactly this share (zhou-2024-gograph).
- Under fixed iteration counts (Graphalytics, our benchmarks) convergence speed does not
  matter; it matters only for tolerance-stopped runs.
