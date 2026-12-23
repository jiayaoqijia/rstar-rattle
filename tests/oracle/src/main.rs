// Copyright 2026 The rstar-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `rstar` 0.14.0 gives for each case of `tests/vector_test/src/cases.rs`, one line for each
//! case, into `tests/vectors/rstar.txt`.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;
mod tree;

fn main() {
    std::fs::create_dir_all("tests/vectors").unwrap();
    let file = std::fs::File::create("tests/vectors/rstar.txt").unwrap();
    let mut out = std::io::BufWriter::new(file);
    let mut count = 0;
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
            count += 1;
        }
    }
    println!("oracle: wrote {} cases to tests/vectors/rstar.txt", count);
}
