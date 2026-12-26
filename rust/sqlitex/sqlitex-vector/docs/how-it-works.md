# How sqlitex-vector works

## Graph

HNSW (Malkov & Yashunin). Each node gets a random top level; upper layers keep
`m` neighbours, layer 0 keeps `2 * m`. Insert descends greedily to the node's
level, then runs a beam search of width `ef_construction` per layer and keeps
neighbours chosen by the diversity heuristic; reverse links are added and
trimmed by the same heuristic when a list overflows. Search descends greedily
and runs one beam of width `max(ef_search, k)` on layer 0.

Equal vectors would break that heuristic: they are each other's nearest
neighbours, so they fill the lists, and trimming a list then keeps one of them
and drops every link out of the group. So only the first node with a vector is
linked in the graph. An insert that finds an equal vector among its layer-0
candidates adds the new node as a copy: no links, level 0, and hung off the
first node in a chain (`first -> newest copy -> ... -> oldest copy`). Building
the graph ignores copies; a search that visits a vector also walks its chain.
Equal means the graph walk cannot tell them apart: the same `i8` codes, or
`f32` vectors within `1e-6` cosine distance (rounding noise).

## Vectors

Distance is `1 - dot` on normalized vectors (cosine); `search` returns
`1 - distance`, the cosine similarity. With `Quant::I8` each vector is stored
as `i8` components plus one `f32` scale (`max |x| / 127`); the query stays
`f32`, so the dot product is `f32 x i8` with one multiply by the scale.
`Quant::I8Rerank` also keeps the `f32` vector: the walk uses `i8`, and the best
`k * rerank` candidates are rescored with `f32` before the top `k` is returned.

## Concurrency

Nodes live in an append-only arena of doubling buckets, so reading a node
never locks. Every adjacency list has its own `parking_lot::RwLock`; an insert
write-locks only the lists it rewrites and the entry point only when the new
node is higher. `insert` and `search` can run from any number of threads. A node
is published with its own links already set. Inserts of equal vectors run one
after the other (a lock picked by the vector's hash), so the second one finds
the first. Every insert holds a shared lock that `save` takes exclusively:
pages are written only when no insert is half done.

## Persistence

One SQLite file in WAL mode with three tables: `vdb_meta` (dimension, `m`,
`ef_construction`, quantization, entry point, node count), `vdb_page` (1024
nodes per BLOB) and `vdb_tomb` (deleted nodes). In a page every node has its
id, a level byte (bit 7 set: the index of the next copy follows), the vector,
and one link list per level. Inserts mark pages dirty; `save` rewrites only dirty pages in one
transaction. Deleted nodes are tombstones: a flag per node, rows in
`vdb_tomb`, skipped by search, removed by `compact` (a rebuild from the live
vectors). `open` reads the pages through SQLite's mmap I/O and parses them
straight into the arena, in one read transaction. It checks that no page is
missing, that the node count matches, and that every link, copy, tombstone and
the entry point names an existing node, so a damaged file is an error from
`open` and not a panic in a later search. The SQLite binding is a small FFI
layer over `libsqlite3-sys` (`src/sqlite.rs`). Only it and the optional SIMD
kernels (`src/simd.rs`) contain `unsafe`.
