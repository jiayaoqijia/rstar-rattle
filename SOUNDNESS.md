# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The tree holds the points that were put in, and no others.** A contract sees an `RTree` as the list of its points,
in the order of the tree, which depends on how it was built. `new` gives the empty list, and `insert` gives a list
that is a permutation of the old one with the new point after it, however the R* heuristics split and reinsert.
`size` gives the length of that list. `remove(&t)` gives `Some(p)` with `p ≡ t` and a tree whose list, with `p` in
front, is a permutation of the old one: one point equal to `t` is gone and nothing else. Or it gives `None`, leaves the
tree as it was, and no point of the tree has the coordinates of `t`; the proof of that also shows that the children
whose box doesn't hold `t`, which `remove` doesn't enter, have no such point.

**The searches give exactly the right points.** `locate_in_envelope` gives the points of the tree inside the box,
edges included, as `keep (inside envelope)` picks them from the list, with each point as often as it was put in.
`contains` says whether some point of the tree has the coordinates of `p`. Both skip the children whose box misses
the query, so the proofs also show that a skipped child has no point that counts. `nearest_neighbor` gives a point
of the tree whose squared distance to the query is no greater than that of any other point, and gives nothing only
for an empty tree. The distances are exact: they are computed in `u128`, and the contracts see them as natural
numbers.

**The heap of the nearest search is in the right order.** Its entries are ordered by distance alone, the least
first, by a hand-written `Ord` whose laws (a total order, and `==` and `partial_cmp` that agree with it) are proved.
The proof of the search keeps, for each entry on the heap, that no point below its node is nearer than its distance,
and that every point of the tree is below some entry; so the first leaf to come off is the nearest.

**The tree is sound after every call.** Every box covers each point below it, and the size field counts the points.
The searches rely on the first, and `size` on the second.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the tree needs its own build, and gets its own proof.

## What is only tested

| Part | Test |
|:--|:--|
| That it gives the same answers as the Rust crate 0.14.0 | The vector test, with the cases in [README.md](README.md#tests). The contracts say nothing of the crate |
| That a call ends, and that `insert` doesn't panic | The proofs are of partial correctness: they say what a call gives if it ends without a panic. The crate's `panic!` and `unreachable!` for a leaf where a parent should be, and for a reinsertion during a reinsertion, are kept, and are not proved unreachable. The tests reach none of them |
| The benchmark program | It is built and proved like the others, and its times are measured |

## What is missing

| Part of the crate | Why |
|:--|:--|
| `nearest_neighbor_iter`, `nearest_neighbors`, `locate_within_distance` and the other searches by distance | Not ported |
| The crate's min-max pruning in `nearest_neighbor` | Left out. It only skips nodes that can't hold the nearest point, and needs a proof of the min-max distance |
| `bulk_load`, `remove_at_point`, `pop_nearest_neighbor`, `drain` | Not ported |
| `iter`, `locate_in_envelope_intersecting`, the selection functions, the iterators that give `&T` | Not ported. `locate_in_envelope` gives a `Vec` of the points, not an iterator |
| Objects other than points of two `i32`s, other dimensions, custom `RTreeParams` | Not ported. The tree holds `[i32; 2]`, with the default parameters |

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the tree balanced, and is a search fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. The proofs say that the boxes are right, not that they are small |
| Do the heuristics pick what the crate's pick? | The code follows the crate's, and the tests compare the answers, which don't depend on them |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

The heuristics compute areas, perimeters and distances in `i32` and wrap, which can make the tree slower, but never
wrong: the proofs don't use them. The distances of `nearest_neighbor` don't wrap: they are exact.

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
