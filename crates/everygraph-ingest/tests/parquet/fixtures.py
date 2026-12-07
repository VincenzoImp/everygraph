# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Run: uv run --no-project --with pyarrow==21.0.0 --with duckdb==1.4.1 --with polars==1.34.0 \
#   python3 -I fixtures.py .   (from this directory)
#
# Writes the Parquet fixtures of crates/everygraph-ingest/tests/all/parquet.rs with three
# production writers. Each file holds rows i = 0..N-1:
#   src = (i * 7919) % 1000, dst = (i * 104729 + 3) % 1000      (int64)
#   w   = i / 2, null when i % 97 == 0                          (double)
#   t   = 1_600_000_000_000_000 + i * 1000 microseconds         (timestamp, UTC)
#   name = "n" + str(i % 37)                                    (string)
import sys, datetime
import pyarrow as pa, pyarrow.parquet as pq, duckdb, polars as pl
out = sys.argv[1]
N = 3000
src = [(i * 7919) % 1000 for i in range(N)]
dst = [(i * 104729 + 3) % 1000 for i in range(N)]
w = [None if i % 97 == 0 else i / 2 for i in range(N)]
t = [1_600_000_000_000_000 + i * 1000 for i in range(N)]
name = ["n" + str(i % 37) for i in range(N)]
table = pa.table({
    "src": pa.array(src, pa.int64()), "dst": pa.array(dst, pa.int64()),
    "w": pa.array(w, pa.float64()), "t": pa.array(t, pa.timestamp("us", tz="UTC")),
    "name": pa.array(name, pa.string()),
})
pq.write_table(table, f"{out}/pyarrow-zstd-v2.parquet", compression="zstd",
               data_page_version="2.0", row_group_size=1000, data_page_size=2048)
pq.write_table(table, f"{out}/pyarrow-snappy-v1.parquet", compression="snappy",
               data_page_version="1.0", row_group_size=700, use_dictionary=["name", "src"])
pq.write_table(table, f"{out}/pyarrow-gzip-plain.parquet", compression="gzip",
               use_dictionary=False, row_group_size=3000,
               column_encoding={"src": "DELTA_BINARY_PACKED", "dst": "PLAIN",
                                "name": "DELTA_BYTE_ARRAY", "w": "BYTE_STREAM_SPLIT", "t": "PLAIN"})
con = duckdb.connect()
con.register("t0", table)
con.execute(f"COPY (SELECT * FROM t0) TO '{out}/duckdb-zstd.parquet' (FORMAT parquet, COMPRESSION zstd, ROW_GROUP_SIZE 2048)")
con.execute(f"COPY (SELECT 'u' || src::VARCHAR AS src, 'u' || dst::VARCHAR AS dst, w, t, name FROM t0) TO '{out}/duckdb-strings-v2.parquet' (FORMAT parquet, COMPRESSION snappy, PARQUET_VERSION v2)")
pl.from_arrow(table).write_parquet(f"{out}/polars-zstd.parquet", compression="zstd", row_group_size=1500)
print("ok")
