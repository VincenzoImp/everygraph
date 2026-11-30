#!/bin/bash
# The remaining runs of G1 (questions 3-5), r3 E1 and r6 E-r6-1, one after another.
cd /home/tux/graphlab/scratch/g1
(cd q3 && ./run.sh raw 3 cases.txt); echo "q3 done $(date -u +%FT%TZ)"
(cd q4 && ./run.sh raw 3 cases.txt); echo "q4 done $(date -u +%FT%TZ)"
(cd q5 && ./run.sh); echo "q5 done $(date -u +%FT%TZ)"
(cd e1 && ./run.sh raw plan.txt); echo "e1 done $(date -u +%FT%TZ)"
(cd p3 && ./run.sh raw plan.txt); echo "p3 done $(date -u +%FT%TZ)"
echo alldone
