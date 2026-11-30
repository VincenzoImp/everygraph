# Count: partition-node pairs (the PCPM/GPOP "PNG") on four graphs

A count that does not depend on the machine's load (CLAUDE.md § 3, exploratory). Taken
on 2026-11-30 by the r2-kernels review, load average 2–3.5.

**What it counts.** For a partition width of 2^s nodes (nodes `[i·2^s, (i+1)·2^s)` form
part i), the number of distinct pairs (source u, part of a neighbour of u). This is the
number of PNG entries of PCPM and GPOP: in partition-centric mode, one value is written
and read per pair, against one per adjacency entry in propagation blocking. `png/entries`
is GPOP's r_p; `entries/png` is PCPM's compression ratio r.

**Input.** The registry CSRs under `/home/tux/graphlab/data/csr/` (symmetric, sorted,
input order). Graph sizes are in `lab/m3-12-reference-runs/README.md`.

**Command.** One sequential pass, one core, under a 4 GB limit:

```sh
gcc -O2 -o png_count png_count.c
for g in orkut lj twitter-sym friendster; do
  systemd-run --user --scope --quiet -p MemoryMax=4G -p MemorySwapMax=0 \
    nice -n 10 ./png_count /home/tux/graphlab/data/csr/$g
done
```

**Program** (`png_count.c`, written for this count):

```c
// Count PCPM/GPOP "PNG" entries: distinct (source, destination partition) pairs,
// for several partition widths, in one sequential pass over a sorted CSR.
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
  int shifts[]={12,14,16,18,20}; int ns=5; uint64_t cnt[5]={0};
  for(uint64_t u=0;u<n;u++){ uint32_t prev[5]; for(int s=0;s<ns;s++) prev[s]=0xffffffffu;
    for(uint64_t j=off[u];j<off[u+1];j++){ uint32_t v=t[j]; for(int s=0;s<ns;s++){ uint32_t b=v>>shifts[s]; if(b!=prev[s]){cnt[s]++; prev[s]=b;} } } }
  printf("graph=%s n=%lu entries=%lu\n",argv[1],n,m);
  for(int s=0;s<ns;s++) printf("width=2^%d nodes  partitions=%lu  png=%lu  entries/png=%.3f  png/entries=%.3f\n",shifts[s],(n>>shifts[s])+1,cnt[s],(double)m/cnt[s],(double)cnt[s]/m);
  return 0;}
```

**Output.**

```text
graph=/home/tux/graphlab/data/csr/orkut n=3072441 entries=234370166
width=2^12 nodes  partitions=751  png=128190598  entries/png=1.828  png/entries=0.547
width=2^14 nodes  partitions=188  png=93828029  entries/png=2.498  png/entries=0.400
width=2^16 nodes  partitions=47  png=54892373  entries/png=4.270  png/entries=0.234
width=2^18 nodes  partitions=12  png=24387685  entries/png=9.610  png/entries=0.104
width=2^20 nodes  partitions=3  png=8277267  entries/png=28.315  png/entries=0.035
graph=/home/tux/graphlab/data/csr/lj n=3997962 entries=69362378
width=2^12 nodes  partitions=977  png=36212993  entries/png=1.915  png/entries=0.522
width=2^14 nodes  partitions=245  png=30969619  entries/png=2.240  png/entries=0.446
width=2^16 nodes  partitions=62  png=24388417  entries/png=2.844  png/entries=0.352
width=2^18 nodes  partitions=16  png=16110101  entries/png=4.306  png/entries=0.232
width=2^20 nodes  partitions=4  png=8654183  entries/png=8.015  png/entries=0.125
graph=/home/tux/graphlab/data/csr/twitter-sym n=41652230 entries=2405026092
width=2^12 nodes  partitions=10170  png=959853702  entries/png=2.506  png/entries=0.399
width=2^14 nodes  partitions=2543  png=821508244  entries/png=2.928  png/entries=0.342
width=2^16 nodes  partitions=636  png=680120676  entries/png=3.536  png/entries=0.283
width=2^18 nodes  partitions=159  png=520956270  entries/png=4.617  png/entries=0.217
width=2^20 nodes  partitions=40  png=362146175  entries/png=6.641  png/entries=0.151
graph=/home/tux/graphlab/data/csr/friendster n=65608366 entries=3612134270
width=2^12 nodes  partitions=16018  png=3480639608  entries/png=1.038  png/entries=0.964
width=2^14 nodes  partitions=4005  png=3235703640  entries/png=1.116  png/entries=0.896
width=2^16 nodes  partitions=1002  png=2674014446  entries/png=1.351  png/entries=0.740
width=2^18 nodes  partitions=251  png=1808756845  entries/png=1.997  png/entries=0.501
width=2^20 nodes  partitions=63  png=956910147  entries/png=3.775  png/entries=0.265
```

**Reading.**
- Friendster in its input order aggregates poorly: at 65,536-node parts (GPOP's default
  for f32, 256 KB) 74% of the entries remain as pairs; at 262,144 nodes (1 MB of f32, the
  L2 of one Zen 4 core) 50%; at 1,048,576 nodes (4 MB) 26.5%.
- twitter-sym aggregates better (28% at 65,536) and orkut much better (23%).
- For comparison, PCPM's Table 6 gives r = 2.03 (pairs/entries 0.49) for the directed
  twitter crawl at 65,536-node parts.
- With f32 values and u32 ids, partition-centric traffic per adjacency entry is about
  `12·(pairs/entries) + 4` bytes per iteration (scatter reads the pair's source id and
  writes a value; gather reads the value and the destination id). For Friendster this is
  12.9 B at 2^16 and 10.0 B at 2^18 (arithmetic, not measured). A pull that misses the
  cache once per entry moves about 64 B per entry; Beamer et al. measured 0.91 lines per
  edge for GAP's pull on Friendster (Table III of beamer-2017-propagation).
