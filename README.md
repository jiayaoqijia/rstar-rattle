<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">rstar-rattle</h1>

<p align="center">
  <strong>An R*-tree of points whose searches are proved to give exactly the right points</strong>
  <br />
  The <code>RTree</code> of the Rust crate <a href="https://github.com/georust/rstar"><code>rstar</code></a>, with its R* insertion, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20rstar%200.14.0-49%2C198%20cases-blue" alt="tested against rstar 0.14.0: 49,198 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/georust/rstar"><img src="https://img.shields.io/badge/port%20of-rstar-dea584?logo=rust&amp;logoColor=white" alt="port of: rstar" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **The crate's `RTree` of 2D points, with `new`, `insert`, `remove`, `size`, `locate_in_envelope`, `contains` and
> `nearest_neighbor`, and nothing else of it yet:** `bulk_load`, the other nearest searches, the iterators and
> objects other than points of two `i32`s are **missing**, and so are [other methods](#what-is-missing).
> **Proved:** that `insert` keeps every point and adds the new one, however the R* heuristics split and reinsert;
> that `remove` takes out one point equal to the one asked for, or leaves the tree as it is if there is none;
> that every box covers the points below it; that `locate_in_envelope` gives exactly the points inside the box,
> `contains` whether a point is there, and `nearest_neighbor` a point of the tree with the least distance; and that
> `size` counts the points. **Tested, but not proved:** that it gives the same answers as the Rust crate, and that
> a call ends without a panic. The proofs are of partial correctness, and the crate's internal panics for states
> that shouldn't happen are kept, not proved unreachable. **Limits:** the heuristics compute areas and distances in
> `i32` and wrap, which can make the tree slower, but not wrong. `nearest_neighbor` computes distances exactly, in
> `u128`, and skips no node by the crate's min-max distance. `locate_in_envelope` gives a `Vec`, where the crate
> gives an iterator.

`rstar` keeps points in an R*-tree: nodes of up to six children, each with the smallest box around all below it, so
that a search can skip every child whose box misses the query. This is its `RTree` in Rattle, with the crate's R*
insertion: a new point goes down a child whose box already holds it, or else the one whose box grows least in overlap,
then in area; the first node with seven children gives two back to be inserted again, and any node that overflows
after that is split along the axis with the least perimeter, at the place with the least overlap. `remove` goes down
the children whose box holds the point, takes the first equal one off, and drops a node that is left empty.
`nearest_neighbor` takes nodes from a heap by the distance to their box, and the first point that comes off it is
the nearest. The proofs show that, whatever the heuristics choose, the tree holds
the points that were put in, and that its searches find them.

```rust
use rstar::{RTree, AABB};

let mut shops = RTree::new();
for place in [[3, 4], [10, 2], [-5, 7], [8, 8], [0, 0]] {
    shops.insert(place);
}
let window = AABB::from_corners([0, 0], [10, 10]);
let seen = shops.locate_in_envelope(window);      // the four places in the window, edges included
assert!(seen.len() == 4 && shops.size() == 5);
assert!(shops.contains(&[10, 2]) && !shops.contains(&[10, 3]));
assert!(shops.nearest_neighbor([9, 9]) == Some([8, 8]));
assert!(shops.remove(&[8, 8]) == Some([8, 8]) && shops.remove(&[8, 8]) == None && shops.size() == 4);
```

| Claim | Basis |
|:--|:--|
| `insert` gives a tree whose points are the old ones and the new one, and `remove` one without a point equal to the one asked for, or else the same tree. `locate_in_envelope` gives the points inside the box, each as often as it was put in, `contains` whether one has the coordinates, and `nearest_neighbor` a point with the least squared distance, or nothing only if the tree is empty. `size` counts the points. Nothing reads or writes memory that it shouldn't | **Proved**, for every input, of every call that ends without a panic |
| The box of every node covers each point below it | **Proved** |
| It gives the same answers as the Rust crate on 49,198 cases | **Tested** |
| A call ends, and the crate's panics for a broken tree never happen | **Tested** |
| How long a call takes, how deep the tree grows, and what its timing gives away | **No claim** |

## Features

- **Exact searches, proved**: the points of the box and no others, and a nearest point that no other point beats, not
  only for tested inputs.
- **The crate's R* insertion**: `choose_subtree`, reinsertion of the two children farthest from the centre, and the
  split by perimeter, overlap and area, with the crate's default sizes.
- **Pruning, proved**: a search skips a child whose box misses the query, and the proofs show that it has no point
  that counts. The nearest search's heap is proved to give the point whose distance no waiting box can beat.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then, beside the `rattle` folder:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it: check every proof, run the example
git clone https://github.com/jiayaoqijia/rstar-rattle.git
cd rstar-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate (Rust 1.85 or later), and compare them with the proved program
cargo run --release --manifest-path tests/oracle/Cargo.toml
bazel run //tests/vector_test -- $PWD/tests/vectors/rstar.txt
```

The first build also checks the proofs of Rattle's standard library, which takes a while. This library's own proofs
take a few minutes more on 8 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "rstar_rattle")
local_path_override(module_name = "rstar_rattle", path = "../rstar-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@rstar_rattle//rstar",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an `RTree` as
the list of its points, in the order of the tree, which depends on how it was built, and each point as the list of its
two coordinates. [`specs/Tree.antt`](rstar/specs/Tree.antt) defines the words. These are the contracts of the public
methods:

```rust
pub fn insert(&mut self, t: [i32; 2])
    ensures { Perm self.new (self.old ++ t ∷ []) }

pub fn locate_in_envelope(&self, envelope: AABB) -> Vec<[i32; 2]>
    ensures { result ≡ specs.keep (specs.inside envelope) self.now }

pub fn contains(&self, p: &[i32; 2]) -> bool
    ensures { result ≡ specs.found (specs.inside (specs.spot p.now)) self.now }

pub fn nearest_neighbor(&self, query_point: [i32; 2]) -> Option<[i32; 2]>
    ensures empty { result ≡ None → self.now ≡ [] }
    ensures nearest {
        (p : List ℤ) → result ≡ Some p
          → Mem p self.now × ((q : List ℤ) → Mem q self.now → specs.distance_2 query_point p ≤ specs.distance_2 query_point q)
    }

pub fn size(&self) -> usize
    ensures { result ≡ length self.now }
```

`inside e p` says whether the box holds the point, its edges included. `keep` picks the points that pass, in the
order of the list, and `found` says whether one does. `distance_2` is the squared distance, exactly, as a natural
number. Inside, the proofs show that the tree is always sound: the box
of each node covers every point below it, and the size field counts the points. A search goes down a child only if its
box meets the query, and the proofs show that a child whose box misses has no point inside the query. The nearest
search keeps, for each node on its heap, that no point below it is nearer than its box, so the first point to come
off the heap is no farther than any point that still waits.

```mermaid
flowchart LR
    src["<b>rstar/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>rstar/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>rstar/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `RTree::new` | An empty tree |
| `insert` | The old points and the new one, in some order. It panics if the tree would hold 2^64 points |
| `remove` | `Some(p)`, with `p` equal to the point asked for, and the old points are `p` and the new ones; or `None`, the tree is as it was, and no point of it has those coordinates |
| `size` | The number of points |
| `locate_in_envelope` | The points inside the box, edges included, each as often as it was put in |
| `contains` | Whether a point has these coordinates |
| `nearest_neighbor` | A point of the tree that no other point is nearer than, by the squared distance; `None` only for an empty tree |
| `AABB::from_point`, `from_corners` | The box of one point, and the smallest box of two corners, by their lesser and greater coordinates |
| `lower`, `upper` | The corners of a box |
| `contains_point`, `intersects` | The tests that the searches use |
| The heap's order | A total order, by distance, the least first, as the crate's `RTreeNodeDistanceWrapper` |

Every call that ends keeps the tree sound, and nothing reads outside its memory. The proofs are of partial
correctness: they don't show that a call ends, nor that the crate's panics for a leaf where a parent should be, or for
a reinsertion during a reinsertion, never happen. The tests reach none of them.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: [`lib.rt`](rstar/src/lib.rt) and [`specs/Tree.antt`](rstar/specs/Tree.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how deep the tree grows, how much memory it uses or what can be
learnt from its timing. A program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones, of `rstar`:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 616 | 238 | 1,521 |

Most of the proof is about insertion: that each step of the R* algorithm moves points between nodes without losing
or adding one, as a permutation of the list of points, and that each box it makes or grows still covers its points.
Splitting and reinsertion take children off a node, sort them and hand them up; the proofs follow the points through
each of these. The box searches take less: a lemma that a box which misses the query covers no point inside it. The nearest search
takes about a quarter: for each entry of the heap, that no point below its node is nearer than its distance, and that
every point of the tree is below some entry; the order of the heap then makes the first point that comes off the
nearest. Its arithmetic, a lower bound of the distance to a box by clamping each axis, is short. The
heuristics need no proof beyond their bounds, since nothing that the contracts say depends on what they choose. A
`remove` takes about a fifth: that `swap_remove`, which puts the last child in place of the one taken off, keeps
the other points, that a box which doesn't hold the point has none equal to it below, and that the boxes computed
again on the way back still cover what is left. A
reader can skip the proofs, since the build checks them. The contracts and the specification have to be read.

## Design

A tree has a root, a node with a box and a `Vec` of children, and the number of its points. A child is a leaf, which
is one point, or a node. As in the crate:

- **`insert`** goes down from the root by `choose_subtree`, growing each box on the way. It picks the smallest child
  whose box already holds the point; if none does, the child whose overlap with its siblings grows least (on the level
  just above the leaves only), then whose area grows least, then the smallest.
- **A node with seven children** is resolved by `resolve_overflow`: the first time in an insertion, the two children
  whose centres are farthest from the node's are taken out and inserted again from the top by `forced_insertion`;
  after that, a node that overflows is split.
- **A split** sorts the children along the axis whose best split has the least perimeter, and cuts them where the two
  halves overlap least, then have the least area. A split of the root makes a new root above it.
- **A search** goes down every child whose box meets the query box, and keeps the leaves inside it.
- **`nearest_neighbor`** puts the children of the root on a heap, each with the squared distance from the query to
  its box, or to its point. It takes the nearest off; a node's children go on the heap, and the first point to come
  off is the answer. The nodes are kept in a `Vec` of references, which the heap's entries name by their place.

```mermaid
flowchart TD
    root["<b>root</b><br/>box (-5, -9) to (12, 8)"] --> a["node<br/>box (-5, -9) to (3, 7)"]
    root --> b["node<br/>box (4, -3) to (12, 8)"]
    a --> p1["(-5, 7)"]
    a --> p2["(0, 0)"]
    a --> p3["(-1, -9)"]
    a --> p4["(3, 4)"]
    b --> p5["(10, 2)"]
    b --> p6["(8, 8)"]
    b --> p7["(12, -3)"]
    b --> p8["(4, 4)"]
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef leaf fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class root,a,b part
    class p1,p2,p3,p4,p5,p6,p7,p8 leaf
```

The drawing shows one way that a tree of the example's eight points can be split. The crate is generic over the object
and the dimension; this port holds points `[i32; 2]` and keeps the crate's default parameters: at most six children
and at least three, and two to reinsert. The depth counter of `recursive_insert` wraps.

## API

| Part | `RTree` | `AABB` |
|:--|:--|:--|
| Create | `new` | `from_point`, `from_corners` |
| Change | `insert`, `remove` | |
| Look | `size`, `locate_in_envelope`, `contains`, `nearest_neighbor` | `lower`, `upper`, `contains_point`, `intersects` |

### What is missing

- **Of the tree**: `nearest_neighbor_iter`, `nearest_neighbor_with_distance_2`, `nearest_neighbors`,
  `pop_nearest_neighbor`, `locate_within_distance`,
  `locate_at_point`, `locate_in_envelope_intersecting`, `remove_at_point`, `drain`, `bulk_load`, `iter`,
  `iter_mut`, the selection functions, and serde.
- **Other objects**: the crate's `RTreeObject` trait, lines, rectangles, other dimensions and floating-point
  coordinates. This port holds points of two `i32`s.
- **`RTreeParams`**: the sizes are the crate's defaults, and can't be changed.

## Use it with an AI model

[`skills/rstar-rattle`](skills/rstar-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/rstar-rattle
/plugin install rstar-rattle@rstar-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/rstar-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the places of a city's shops in an R*-tree, and prove that the map shows exactly the shops inside its window,
> and that the shop it says is nearest has no nearer one.

## Layout

| Path | What it holds |
|:--|:--|
| [`rstar/src`](rstar/src) | The code, with its contracts |
| [`rstar/specs`](rstar/specs) | The definitions that the contracts use |
| [`rstar/proofs`](rstar/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that compares with it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program goes through 49,198 cases and compares each answer with that of the Rust crate 0.14.0. A search
gives its points in the order of the tree, which depends on how it was built, so each line shows how many points a
search found and two sums over them that don't depend on their order. A nearest search shows the squared distance of
the point it found, since of points at the same distance either may come. There are 60 trees of up to 120 points in a
small square, so that many points are equal or close; 4 trees of up to 3,000 points from a wide range; 20 trees of up
to 400 points on a grid of 4 by 4, with many equal points; the far corners of `i32`, boxes of one point and of one
line, and an empty tree; 8 trees of 1,500 points around five centres; and 40 trees of up to 2,000 points in a square
of side 20,000. Then 50 trees are built by inserts and removals in turn, 30 on a grid of 25 by 25 and 20 in a square
of side 20,000: points that are there, also of many equal ones, and random points that may not be, each removal
with its answer and the size, until each tree is emptied and filled again. Each tree is searched with random boxes, random points and points that are there, every 97 insertions
and at the end, and, where the coordinates differ by at most 20,000, with nearest searches from points in the tree and
near it. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>The proofs refused 45 of 45 planted bugs, 30 of them in a way that counts</b></summary>

Each bug changed one or a few lines of the code and kept its contracts. A refusal counts when the build leaves a
contract goal open, or when a proof stops at a value that the bug made wrong.

| Bug | Where | Refused by |
|:--|:--|:--|
| `contains_point` leaves out the left edge | the tests of a box | goal `returns` |
| `intersects` leaves out boxes that only touch | the tests of a box | goal `returns` |
| `from_point` takes the top edge from x | the box of a point | goal `returns` |
| `from_corners` takes the greater x for the lower edge | the box of two corners | goal `returns` |
| `lower` gives its coordinates swapped | the corners of a box | goal `returns` |
| `upper` gives the lower edge of y | the corners of a box | goal `returns` |
| `merged` keeps the right edge of the first box | growing a box | goal `returns` |
| `envelope_for_children` skips the last child | the box of a node | the proof of `envelope_for_children`, over the index |
| `split_off` puts another point in the place of what it takes | splitting | the proof of `split_off`, over the node |
| `get_nodes_for_reinsertion` splits past the end | reinsertion | goal `split_off-result-requires` |
| A split root is put together without its new half | insert | the proof of `insert`, over the node |
| `insert` counts two points | insert | the proof of `insert`, over the size |
| `size` counts one too many | size | goal `returns` |
| `remove` gives up when the root box holds the point | remove | goal `returns-then-contains_point-clause-missing` |
| `remove` says `None` after it took a point | remove | goal `returns-clause-missing` |
| `remove_first_recursive` says `None` after it took a point | remove | goal `returns-in-Some-clause-missing` |
| `remove_first_recursive` begins at the second child | remove | goal `loop-index-init` |
| `remove_first_recursive` skips the last child | remove | the proof of the loop, over the length |
| `is_spent` says a leaf stays | remove | goal `returns` |
| `is_spent` says a parent with one child is spent | remove | goal `returns` |
| `locate_node` keeps another point in the place of each it finds | locate_in_envelope | the proof of `locate_node`, over the point |
| `locate_in_envelope` searches with the box of one corner | locate_in_envelope | goal `returns` |
| `contains_node` says no at a point that it finds | contains | goal `returns-then-contains_point` |
| `contains` looks for the point moved by one | contains | goal `returns` |
| `point_distance_2` multiplies the two axes | nearest_neighbor | goal `returns` |
| `clamp` keeps a value that is below the box | nearest_neighbor | goal `returns` |
| `box_distance_2` takes the top of the box at its bottom | nearest_neighbor | goal `returns` |
| The heap gives the farthest node first | nearest_neighbor | goal `returns` of `cmp` |
| `nearest_neighbor` gives the point found, moved by one | nearest_neighbor | the proof of `nearest_neighbor`, over the point |
| `nearest_neighbor` gives a point when the heap is empty | nearest_neighbor | goal `returns-clause-nearest` |

Fifteen more are left out of the count, since they were refused where a proof names a step or a branch that the bug
took away or changed: `recursive_insert` that doesn't grow the box, or forgets the half that a split gives back;
`locate_node` that searches the children whose boxes miss the query, and `contains_node` that searches a child
without asking whether its box meets; `extend_heap` that puts every node at place 0, a leaf at distance 0, or a box
one farther than it is; `nearest_neighbor` that passes over the leaves, or doesn't go into a node; `remove_from_child`
that takes a point by its first coordinate only, gives it moved by one, or searches no parent; `remove_first_recursive`
that keeps a spent child, or the old box; and `remove` that doesn't lower the size.

</details>

## Benchmarks

Nanoseconds for one call, and the lower the better. `Rust` is `rstar` 0.14.0's `RTree<[i32; 2]>`, compiled by rustc
1.97 with LTO, and in the last column also with `-C target-feature=+avx2`, which Rattle always assumes. The points are
spread over a square of side 20,000; a window is a square of side 100, with a few points; the points for `contains`,
absent, and for `nearest_neighbor` are random.

| | Points | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|--:|
| `insert`, from an empty tree | 1,000 | 913 | **913** | 919 |
|  | 100,000 | **1,348** | 1,361 | 1,377 |
| `remove`, each point of a full tree | 1,000 | 204 | **195** | 199 |
|  | 100,000 | **442** | 488 | 482 |
| `locate_in_envelope`, a small window | 100,000 | **842** | 970 | 970 |
| `contains`, a point that is there | 1,000 | **109** | 223 | 214 |
|  | 100,000 | **377** | 606 | 613 |
| `contains`, a point that isn't | 1,000 | 159 | 171 | **158** |
|  | 100,000 | **605** | 614 | 620 |
| `nearest_neighbor` | 1,000 | 954 | 613 | **583** |
|  | 100,000 | 1,654 | 1,473 | **1,361** |

**Where it's slower.** `nearest_neighbor` takes up to 1.6 times as long: it puts every child of a node on the heap,
where the crate skips those that its min-max distance rules out, and it keeps the nodes in a `Vec` of references
beside the heap. `insert` and `remove` take about as long as the crate's. The searches of boxes and `contains` are
faster here, and these numbers don't say why; the code of `locate_in_envelope` gives a `Vec`, where the crate's
gives an iterator that the benchmark collects.

These are the best of five runs on a shared cloud machine, so small differences mean little. `bazel run //bench` and
`cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Why only points of two `i32`s?

The crate is generic over the objects that it holds and their dimension, through its traits `RTreeObject` and
`Point`. A proof for every such type needs laws of those traits that this port doesn't state yet. Points of two
`i32`s are the case that the proofs cover fully.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `rstar` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //rstar:rstar.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/rstar-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.
