// Copyright 2026 The hickory-proto-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(name: &str, xs: &[u8]) {
    let x = crate::read(xs);
    let mut best_read = u64::MAX;
    let mut best_emit = u64::MAX;
    for _ in 0..9 {
        let t = Instant::now();
        for _ in 0..1000000 { black_box(crate::read(black_box(xs))); }
        best_read = best_read.min(t.elapsed().as_nanos() as u64);
        let u = Instant::now();
        for _ in 0..1000000 { black_box(crate::emit(black_box(x))); }
        best_emit = best_emit.min(u.elapsed().as_nanos() as u64);
    }
    println!("{}: {} ps/read, {} ps/emit", name, best_read / 1000, best_emit / 1000);
}

pub fn all() {
    measure("query", &[0x2a, 1, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    measure("response", &[0x42, 0, 0x85, 0xb0, 0, 1, 1, 0, 0, 4, 0, 1]);
    measure("all ones", &[255; 12]);
}
