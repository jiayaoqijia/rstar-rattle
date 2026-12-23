// Copyright 2026 The rstar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. A search gives its points in the order of the
// tree, which depends on how the tree was built, so a line shows them in a way that does not depend on that order.

use crate::tree::{contains, insert, locate, nearest, new, remove, size, Tree};

pub const GROUPS: usize = 8;

pub const NAMES: [&str; 8] = [
    "small, with searches",
    "many points, wide",
    "many equal points",
    "edges and odd boxes",
    "clusters",
    "nearest points",
    "removals, few values",
    "removals, spread",
];

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    // A number from `low` to `high`, both included.
    fn between(&mut self, low: i32, high: i32) -> i32 {
        let span = (high as i64 - low as i64 + 1) as u64;
        (low as i64 + (self.next() % span) as i64) as i32
    }
}

// A number for a point, the same in any order of the points.
fn mix(p: [i32; 2]) -> u64 {
    let x = p[0] as u32 as u64;
    let y = p[1] as u32 as u64;
    let mut z = x.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ y.wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    z = (z ^ (z >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z ^ (z >> 32)
}

// What a search found: how many points, and two sums over them that don't depend on their order.
fn shown(found: &Vec<[i32; 2]>) -> String {
    let mut sum: u64 = 0;
    let mut xor: u64 = 0;
    for p in found {
        sum = sum.wrapping_add(mix(*p));
        xor ^= mix(*p).rotate_left(17);
    }
    format!("{} {} {}", found.len(), sum, xor)
}

pub fn group(number: usize) -> Vec<String> {
    let mut random = Random { state: number as u64 + 1 };
    let mut out = Vec::new();
    match number {
        0 => rounds(&mut random, &mut out, 60, 120, -40, 40),
        1 => rounds(&mut random, &mut out, 4, 3000, -1_000_000, 1_000_000),
        2 => rounds(&mut random, &mut out, 20, 400, 0, 3),
        3 => edges(&mut random, &mut out),
        4 => clusters(&mut random, &mut out),
        5 => rounds(&mut random, &mut out, 40, 2000, -10_000, 10_000),
        6 => removals(&mut random, &mut out, 30, -12, 12),
        _ => removals(&mut random, &mut out, 20, -10_000, 10_000),
    }
    out
}

// The squared distance between two points, exactly.
fn distance_2(a: [i32; 2], b: [i32; 2]) -> u128 {
    let dx = (a[0] as i64 - b[0] as i64).unsigned_abs() as u128;
    let dy = (a[1] as i64 - b[1] as i64).unsigned_abs() as u128;
    dx * dx + dy * dy
}

// What a search for the nearest point found: its distance, since of points at the same distance either may come.
fn shown_nearest(found: Option<[i32; 2]>, q: [i32; 2]) -> String {
    match found {
        Some(p) => format!("at {}", distance_2(p, q)),
        None => format!("none"),
    }
}

// Searches of a tree: some boxes, some points that are there or not, and, in a square of side up to 20,000, the
// nearest points to some others.
fn searches(random: &mut Random, out: &mut Vec<String>, tree: &Tree, low: i32, high: i32, points: &Vec<[i32; 2]>) {
    let mut k = 0;
    while k < 6 {
        let a = [random.between(low, high), random.between(low, high)];
        let b = [random.between(low, high), random.between(low, high)];
        out.push(format!("locate {:?} {:?}: {}", a, b, shown(&locate(tree, a, b))));
        k += 1;
    }
    let mut k = 0;
    while k < 6 {
        let p = if k % 2 == 0 && !points.is_empty() {
            points[(random.next() % points.len() as u64) as usize]
        } else {
            [random.between(low, high), random.between(low, high)]
        };
        out.push(format!("contains {:?}: {}", p, contains(tree, p)));
        k += 1;
    }
    if high - low <= 20_000 {
        let mut k = 0;
        while k < 8 {
            let q = if k % 4 == 0 && !points.is_empty() {
                points[(random.next() % points.len() as u64) as usize]
            } else {
                [random.between(low - 50, high + 50), random.between(low - 50, high + 50)]
            };
            out.push(format!("nearest {:?}: {}", q, shown_nearest(nearest(tree, q), q)));
            k += 1;
        }
    }
}

fn rounds(random: &mut Random, out: &mut Vec<String>, count: u32, points_in: u32, low: i32, high: i32) {
    let mut round = 0;
    while round < count {
        let mut tree = new();
        let mut points = Vec::new();
        let n = 1 + (random.next() % points_in as u64) as u32;
        let mut i = 0;
        while i < n {
            let p = [random.between(low, high), random.between(low, high)];
            insert(&mut tree, p);
            points.push(p);
            i += 1;
            if i % 97 == 0 {
                out.push(format!("round {} size {}", round, size(&tree)));
                searches(random, out, &tree, low, high, &points);
            }
        }
        out.push(format!("round {} size {}", round, size(&tree)));
        out.push(format!("all: {}", shown(&locate(&tree, [low, low], [high, high]))));
        searches(random, out, &tree, low, high, &points);
        round += 1;
    }
}

// The far corners of the numbers, boxes of one point and of one line, and an empty tree.
fn edges(random: &mut Random, out: &mut Vec<String>) {
    let tree = new();
    out.push(format!("empty size {} locate {} contains {} nearest {}", size(&tree),
        shown(&locate(&tree, [i32::MIN, i32::MIN], [i32::MAX, i32::MAX])), contains(&tree, [0, 0]),
        shown_nearest(nearest(&tree, [0, 0]), [0, 0])));
    let mut tree = new();
    let corners = [[i32::MIN, i32::MIN], [i32::MIN, i32::MAX], [i32::MAX, i32::MIN], [i32::MAX, i32::MAX], [0, 0],
        [-1, 1], [1, -1], [i32::MAX, 0], [0, i32::MIN]];
    for p in corners {
        insert(&mut tree, p);
        out.push(format!("size {} all {}", size(&tree),
            shown(&locate(&tree, [i32::MIN, i32::MIN], [i32::MAX, i32::MAX]))));
    }
    for p in corners {
        out.push(format!("point {:?}: {} {}", p, shown(&locate(&tree, p, p)), contains(&tree, p)));
    }
    let mut i = 0;
    while i < 300 {
        let p = [random.between(-20, 20), random.between(-20, 20)];
        insert(&mut tree, p);
        i += 1;
    }
    let mut k = 0;
    while k < 200 {
        let x = random.between(-25, 25);
        let y = random.between(-25, 25);
        out.push(format!("line x {}: {}", x, shown(&locate(&tree, [x, -30], [x, 30]))));
        out.push(format!("line y {}: {}", y, shown(&locate(&tree, [-30, y], [30, y]))));
        out.push(format!("point {} {}: {} {}", x, y, shown(&locate(&tree, [x, y], [x, y])), contains(&tree, [x, y])));
        k += 1;
    }
}

// Points around a few centres, and boxes around the centres.
fn clusters(random: &mut Random, out: &mut Vec<String>) {
    let mut round = 0;
    while round < 8 {
        let mut tree = new();
        let mut centres = Vec::new();
        let mut c = 0;
        while c < 5 {
            centres.push([random.between(-100_000, 100_000), random.between(-100_000, 100_000)]);
            c += 1;
        }
        let mut i = 0;
        while i < 1500 {
            let c = centres[(random.next() % 5) as usize];
            insert(&mut tree, [c[0] + random.between(-300, 300), c[1] + random.between(-300, 300)]);
            i += 1;
        }
        for c in &centres {
            let r = random.between(0, 400);
            out.push(format!("round {} around {:?} by {}: {}", round, c, r,
                shown(&locate(&tree, [c[0] - r, c[1] - r], [c[0] + r, c[1] + r]))));
        }
        round += 1;
    }
}

// Points put in and taken out in turn: points that are there, some of them many times, and points that may not be.
// At the end the tree is emptied, and filled again.
fn removals(random: &mut Random, out: &mut Vec<String>, count: u32, low: i32, high: i32) {
    let mut round = 0;
    while round < count {
        let mut tree = new();
        let mut points: Vec<[i32; 2]> = Vec::new();
        let steps = 200 + (random.next() % 1500) as u32;
        let mut i = 0;
        while i < steps {
            let r = random.next() % 10;
            if r < 6 || points.is_empty() {
                let p = [random.between(low, high), random.between(low, high)];
                insert(&mut tree, p);
                points.push(p);
            } else if r < 9 {
                let k = (random.next() % points.len() as u64) as usize;
                let p = points.swap_remove(k);
                let got = remove(&mut tree, p);
                out.push(format!("remove {:?}: {:?} size {}", p, got, size(&tree)));
            } else {
                let p = [random.between(low, high), random.between(low, high)];
                let got = remove(&mut tree, p);
                if got.is_some() {
                    let mut k = 0;
                    while k < points.len() && points[k] != p {
                        k += 1;
                    }
                    if k < points.len() {
                        points.swap_remove(k);
                    }
                }
                out.push(format!("remove any {:?}: {:?} size {}", p, got, size(&tree)));
            }
            i += 1;
            if i % 101 == 0 {
                out.push(format!("round {} size {}", round, size(&tree)));
                searches(random, out, &tree, low, high, &points);
            }
        }
        out.push(format!("round {} size {} all: {}", round, size(&tree), shown(&locate(&tree, [low, low], [high, high]))));
        let mut k = 0;
        while let Some(p) = points.pop() {
            let got = remove(&mut tree, p);
            if k % 5 == 0 {
                out.push(format!("emptying {:?}: {:?} size {}", p, got, size(&tree)));
            }
            k += 1;
        }
        out.push(format!("round {} emptied: size {} all: {} again: {:?}", round, size(&tree),
            shown(&locate(&tree, [low, low], [high, high])), remove(&mut tree, [low, high])));
        let mut k = 0;
        while k < 50 {
            let p = [random.between(low, high), random.between(low, high)];
            insert(&mut tree, p);
            points.push(p);
            k += 1;
        }
        out.push(format!("round {} filled again: size {}", round, size(&tree)));
        searches(random, out, &tree, low, high, &points);
        round += 1;
    }
}
