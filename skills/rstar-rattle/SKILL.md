---
name: rstar-rattle
description: "Use rstar-rattle, a proved R*-tree of 2D points for Rattle, as the `RTree` of the Rust crate `rstar`: `insert` with the R* heuristics, `locate_in_envelope` for the points in a box, `nearest_neighbor`, `contains` and `size`, each with a proved contract over the list of points. Use when Rattle code (.rt files) needs a spatial index of points, a search of a map window or a bounding box, the nearest point to a place, when porting Rust code that uses `rstar::RTree` with `[i32; 2]` points, or when a proof has to say which points a box search gives."
license: GPL-3.0-only
---

# rstar-rattle

An `RTree` holds points `[i32; 2]` in an R*-tree, as the crate `rstar` does: nodes of up to six children, each with
the box of all below it, split and partly reinserted by the R* heuristics when they overflow. The contracts are
proved, and they speak of the list of points, so your own proofs can build on them.

Only points of two `i32`s, and only `new`, `insert`, `remove`, `size`, `locate_in_envelope`, `contains` and
`nearest_neighbor`. `bulk_load`, the other nearest searches and the iterators are missing. The proofs are of partial correctness: a call that ends gives
what its contract says, and the crate's internal panics are kept, not proved unreachable.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `rstar-rattle`. If there is none, clone `https://github.com/jiayaoqijia/rstar-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "rstar_rattle")
   local_path_override(module_name = "rstar_rattle", path = "../rstar-rattle")
   ```

3. Add `"@rstar_rattle//rstar"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract that is proved with this library's contracts. Copy from
it, since every build of the library checks it.

## Call it

```rattle
use rstar::{RTree, AABB};

let mut tree = RTree::new();
tree.insert([3, 4]);
tree.insert([10, 2]);
let window = AABB::from_corners([0, 0], [5, 5]);   // any two opposite corners
let seen: Vec<[i32; 2]> = tree.locate_in_envelope(window);   // [[3, 4]], edges included
let there = tree.contains(&[10, 2]);              // true
let near = tree.nearest_neighbor([9, 9]);         // Some([10, 2]), or None for an empty tree
let gone = tree.remove(&[3, 4]);                  // Some([3, 4]); a second time, None
let count = tree.size();                          // 1
```

`AABB` also has `from_point`, `lower`, `upper`, `contains_point` and `intersects`. `locate_in_envelope` takes the box
by value, as the crate 0.14 does, and gives a `Vec` where the crate gives an iterator.

## Prove with it

A contract sees a tree as `List (List ℤ)`, the list of its points, each a list of its two coordinates. Its order
depends on how the tree was built, so say what the points are up to order. A box is a record with `lx`, `ly`, `ux`
and `uy`. The words are in `Rattle.rstar.specs`:

| Word | Meaning |
|:--|:--|
| `inside e p` | Whether the box `e` holds the point `p`, edges included, as a `Bool` |
| `keep test points` | The points that pass `test`, in their order: what `locate_in_envelope` gives, with `inside window` as the test |
| `found test points` | Whether some point passes `test`: what `contains` gives, with `inside (spot p)` |
| `spot p` | The box of the one point `p` |
| `box lx ly ux uy` | A box from its edges |
| `corners p q` | The box that `AABB::from_corners(p, q)` gives: of the lesser and the greater coordinates |
| `distance_2 q p` | The squared distance between two points, exactly, as a natural number |

`insert` promises `Perm self.new (self.old ++ t ∷ [])`, and `size` gives `length self.now`. `remove(&t)` promises,
by its clause `removed`, that a result `Some p` has `p ≡ t.now` and `Perm self.old (p ∷ self.new)`, and by its clause
`missing`, that `None` leaves `self.new ≡ self.old` with `found (inside (spot t.now)) self.old ≡ false`. `nearest_neighbor q`
promises, by its clause `nearest`, that a result `Some p` has `Mem p tree.now` and `distance_2 q p ≤ distance_2 q x`
for every `x` of the tree, and by its clause `empty`, that `None` comes only from an empty tree. After
`let seen = tree.locate_in_envelope(window)`, the fact `known.locate_in_envelope.ensures.value` is
`seen ≡ keep (inside window) tree.now`.

This function in [`example`](../../example) is proved without one line of proof:

```rattle
pub fn shown(shops: &RTree, window: AABB) -> usize
    ensures { result ≡ length (keep (inside window) shops.now) }
{
    shops.locate_in_envelope(window).len()
}
```

It needs `ghost { from Rattle.rstar.specs use inside, keep };` at the top of the file.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes a while.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
