# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Run: python3 -I fixtures.py .   (from this directory, with the zstd CLI 1.5.7)
#
# Writes the zstd fixtures of crates/everygraph-ingest/tests/all/text.rs: the same edge
# lists, each piece its own frame, at the CLI's levels 1, 3, 19 and 22 and strategies 1
# and 3 to 7 (2 writes what level 3 writes, 8 and 9 what 7 writes). Their blocks hold
# sequence tables of each mode: predefined, RLE and FSE-coded, in different modes for
# literal lengths and offsets.
import os, subprocess, sys

out = sys.argv[1]
SETTINGS = {
    "l1": ["-1"], "l3": ["-3"], "l19": ["-19"], "l22": ["--ultra", "-22"],
    **{f"s{s}": [f"--zstd=strategy={s}"] for s in (1, 3, 4, 5, 6, 7)},
}


def pieces():
    x = 12345

    def rnd(m):
        nonlocal x
        x = (x * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return (x >> 33) % m

    # Sequential sources, random targets.
    yield b"".join(b"%d %d\n" % (i, rnd(1 << 20)) for i in range(500))
    # One target repeated.
    yield b"".join(b"%d 777777\n" % (100000 + i) for i in range(6000))
    # Rows from a small set.
    rows = [b"%d %d\n" % (rnd(1000), rnd(1000)) for _ in range(64)]
    yield b"".join(rows[rnd(64)] for _ in range(1000))
    # Skewed small numbers.
    yield b"".join(b"%d %d\n" % (rnd(7) * rnd(9), rnd(3)) for _ in range(1000))
    # A period of 97 × 89 rows.
    yield b"".join(b"%d %d\n" % (i % 97, (i * 31) % 89) for i in range(1500))
    # Copies of a block with digits changed in place.
    block = bytearray(b"".join(b"%06d %06d\n" % (rnd(10**6), rnd(10**6)) for _ in range(200)))
    copies = bytearray()
    for _ in range(20):
        for _ in range(30):
            at = rnd(len(block))
            if block[at] not in b" \n":
                block[at] = ord("0") + rnd(10)
        copies += block
    yield bytes(copies)
    # A small frame.
    yield b"".join(b"%d %d\n" % (rnd(50), rnd(50)) for _ in range(200))


data = list(pieces())
for name, flags in SETTINGS.items():
    frames = b"".join(
        subprocess.run(["zstd", "-q", "-c", "--no-check", *flags], input=p,
                       capture_output=True, check=True).stdout for p in data)
    with open(os.path.join(out, f"{name}.txt.zst"), "wb") as f:
        f.write(frames)
