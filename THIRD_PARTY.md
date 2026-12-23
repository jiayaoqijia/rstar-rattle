# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `rstar`

By Stefan Altmayer and the contributors that its [repository](https://github.com/georust/rstar) lists, under the
[MIT license](licenses/rstar/LICENSE-MIT) or the [Apache License 2.0](licenses/rstar/LICENSE-APACHE), at your choice.
[licenses/rstar](licenses/rstar/README.md) says where these texts come from. This is an altered version of its design,
and not the original.

| Files | Follow |
|:--|:--|
| `rstar/src/lib.rt` | Version 0.14.0 of its `RTree` (`src/rtree.rs`), for points of two `i32`s: the names, the signatures and what `new`, `size`, `insert`, `locate_in_envelope` and `contains` do. Its R*-tree insertion (`src/algorithm/rstar.rs`): `recursive_insert`, `forced_insertion`, `choose_subtree` with the least growth of overlap and then of area, `resolve_overflow` with reinsertion once per level, `get_nodes_for_reinsertion` by the distance of the centres, `get_split_axis` by the least perimeter, and `split` by the least overlap and then area, with 6 and 3 as the largest and least number of children, and 2 children to reinsert. Its `AABB` (`src/aabb.rs`) and the search of a box (`src/algorithm/iterators.rs`, `src/algorithm/selection_functions.rs`). Its `nearest_neighbor_with_distance_2` (`src/algorithm/nearest_neighbor.rs`): `extend_heap` and the best-first search over a heap of nodes ordered by `RTreeNodeDistanceWrapper`, without the min-max pruning. Its `remove` and `remove_first_recursive` (`src/algorithm/removal.rs`), with `SelectEqualsFunction` (`src/algorithm/selection_functions.rs`) for the test of a box and of a point |

The code is written anew, and has no `unsafe`. `tests/oracle` and `bench/rust` depend on the crate, and `cargo`
downloads it. No copy of it is in this repository.

## Lemmas from other ports

`checked` in [`rstar/proofs/Inserting.antt`](rstar/proofs/Inserting.antt) is from im-rattle's `proofs/Mapping.antt`,
which took it from bit-vec-rattle. Both are by the same author and under the same license, GPL-3.0-only.

The example, the benchmark and the vector test follow those of im-rattle, ringbuf-rattle and priority-queue-rattle,
by the same author. The `Ord` of the heap and its laws in [`rstar/proofs/Impls.antt`](rstar/proofs/Impls.antt)
follow Rattle's test `tests/dialect/earliest`, under the Apache License 2.0.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the
[Apache License 2.0](licenses/rattle/LICENSE). They aren't part of this repository, but a program that you build
contains parts of them.
