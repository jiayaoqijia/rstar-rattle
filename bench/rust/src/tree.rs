// Copyright 2026 The rstar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The tree of the Rust crate, for the benchmarks.

pub type Tree = rstar::RTree<[i32; 2]>;

pub fn new() -> Tree {
    Tree::new()
}
pub fn insert(tree: &mut Tree, p: [i32; 2]) {
    tree.insert(p)
}
pub fn size(tree: &Tree) -> usize {
    tree.size()
}
pub fn locate(tree: &Tree, a: [i32; 2], b: [i32; 2]) -> Vec<[i32; 2]> {
    tree.locate_in_envelope(rstar::AABB::from_corners(a, b)).copied().collect()
}
pub fn contains(tree: &Tree, p: &[i32; 2]) -> bool {
    tree.contains(p)
}
pub fn remove(tree: &mut Tree, p: &[i32; 2]) -> Option<[i32; 2]> {
    tree.remove(p)
}
pub fn nearest(tree: &Tree, q: [i32; 2]) -> Option<[i32; 2]> {
    tree.nearest_neighbor(q).copied()
}
