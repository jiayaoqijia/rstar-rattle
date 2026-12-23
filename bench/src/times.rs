// Copyright 2026 The rstar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times an R*-tree of points. This file also compiles against the Rust crate `rstar`, with which it compares: see
// README.md.

use crate::tree::{contains, insert, locate, nearest, new, remove, Tree};
use std::hint::black_box;
use std::time::Instant;

fn report(name: &str, size: usize, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", name, size, hundredths / 100, hundredths % 100);
}

const STEPS: usize = 1_000_000;

// A point of the square from -10,000 to 9,999, the same each run.
fn point(i: u64) -> [i32; 2] {
    let z = i.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let x = ((z >> 40) % 20_000) as i32 - 10_000;
    let y = (((z >> 16) & 0xff_ffff) % 20_000) as i32 - 10_000;
    [x, y]
}

fn filled(size: usize) -> Tree {
    let mut tree = new();
    let mut i = 0;
    while i < size {
        insert(&mut tree, point(i as u64));
        i += 1;
    }
    tree
}

// Trees of `size` points, built by `insert` from empty.
fn build(size: usize) {
    let rounds = if STEPS / size == 0 { 1 } else { STEPS / size };
    let start = Instant::now();
    let mut round = 0;
    while round < rounds {
        black_box(filled(black_box(size)));
        round += 1;
    }
    report("insert, per point", size, start, rounds * size);
}

// Small windows of a tree, each with a few points.
fn windows(size: usize) {
    let tree = filled(size);
    let side = 100;
    let steps = 100_000;
    let start = Instant::now();
    let mut found = 0;
    let mut i = 0;
    while i < steps {
        let c = point(i as u64 + 7_000_000);
        found += locate(&tree, black_box([c[0], c[1]]), [c[0] + side, c[1] + side]).len();
        i += 1;
    }
    black_box(found);
    report("locate_in_envelope, small window", size, start, steps);
}

// Points that are in the tree, and points that are not.
fn lookups(size: usize) {
    let tree = filled(size);
    let steps = 200_000;
    let start = Instant::now();
    let mut hits = 0;
    let mut i = 0;
    while i < steps {
        if contains(&tree, &black_box(point((i % size) as u64))) {
            hits += 1;
        }
        i += 1;
    }
    report("contains, present", size, start, steps);
    let start = Instant::now();
    let mut i = 0;
    while i < steps {
        if contains(&tree, &black_box(point(i as u64 + 9_000_000))) {
            hits += 1;
        }
        i += 1;
    }
    black_box(hits);
    report("contains, absent", size, start, steps);
}

// The nearest point to points that are mostly not in the tree.
fn neighbours(size: usize) {
    let tree = filled(size);
    let steps = 100_000;
    let start = Instant::now();
    let mut found = 0;
    let mut i = 0;
    while i < steps {
        if let Some(p) = nearest(&tree, black_box(point(i as u64 + 5_000_000))) {
            found += p[0] as i64;
        }
        i += 1;
    }
    black_box(found);
    report("nearest_neighbor", size, start, steps);
}

// Every point of a tree taken out again, in the order that they were put in. Only the removals are timed.
fn removals(size: usize) {
    let rounds = if STEPS / size == 0 { 1 } else { STEPS / size };
    let mut spent: u128 = 0;
    let mut found = 0;
    let mut round = 0;
    while round < rounds {
        let mut tree = filled(size);
        let start = Instant::now();
        let mut i = 0;
        while i < size {
            if let Some(p) = remove(&mut tree, black_box(&point(i as u64))) {
                found += p[0] as i64;
            }
            i += 1;
        }
        spent += start.elapsed().as_nanos();
        black_box(&tree);
        round += 1;
    }
    black_box(found);
    let hundredths = spent as u64 * 100 / (rounds * size) as u64;
    println!("{:<34} {:>8} {:>5}.{:02} ns", "remove, per point", size, hundredths / 100, hundredths % 100);
}

pub fn all() {
    build(1_000);
    build(100_000);
    windows(100_000);
    lookups(1_000);
    lookups(100_000);
    neighbours(1_000);
    neighbours(100_000);
    removals(1_000);
    removals(100_000);
}
