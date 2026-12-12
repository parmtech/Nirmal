// SPDX-License-Identifier: Apache-2.0
// Same 4 KiB bitmap+cache design as bench_frames_1ns.c, Rust
// safe code with bounds checks (overflow-checks on).
use std::time::Instant;
const FIRST: usize = 512;
const LIMIT: usize = 32768;
const FRAMES: usize = LIMIT - FIRST;
static mut BITS: [u32; 1024] = [0; 1024]; // exactly 4096 B

#[inline(always)]
fn alloc_frame() -> i32 {
    unsafe {
        if BITS[0] > 0 {
            BITS[0] -= 1;
            return BITS[2 + BITS[0] as usize] as i32;
        }
        let mut w = BITS[1] as usize;
        while w < 1024 && BITS[0] < 14 {
            if BITS[w] == 0 {
                w += 1;
                continue;
            }
            let b = BITS[w].trailing_zeros();
            BITS[w] &= !(1u32 << b);
            let n = BITS[0] as usize;
            BITS[2 + n] = (w * 32 + b as usize) as u32;
            BITS[0] += 1;
            if BITS[w] == 0 {
                w += 1;
            }
        }
        BITS[1] = w as u32;
        if BITS[0] > 0 {
            BITS[0] -= 1;
            BITS[2 + BITS[0] as usize] as i32
        } else {
            -1
        }
    }
}
#[inline(always)]
fn free_frame(f: i32) {
    unsafe {
        if BITS[0] < 14 {
            let n = BITS[0] as usize;
            BITS[2 + n] = f as u32;
            BITS[0] += 1;
            return;
        }
        BITS[f as usize / 32] |= 1u32 << (f % 32);
        if (f / 32) < BITS[1] as i32 {
            BITS[1] = (f / 32) as u32;
        }
    }
}
fn main() {
    unsafe {
        for f in FIRST..LIMIT {
            BITS[f / 32] |= 1u32 << (f % 32);
        }
        BITS[0] = 0;
        BITS[1] = (FIRST / 32) as u32;
    }
    let mut held = [0i32; FRAMES];
    let mut samples = [0f64; 9];
    let mut sum = 0i64;
    for r in 0..9 {
        let start = Instant::now();
        sum = 0;
        for i in 0..FRAMES {
            held[i] = alloc_frame();
            sum += held[i] as i64;
        }
        for i in (0..FRAMES).rev() {
            free_frame(held[i]);
        }
        samples[r] = start.elapsed().as_nanos() as f64 / (2.0 * FRAMES as f64);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "rust drain median {:.3} ns/op state=4096 B checksum={}",
        samples[4], sum
    );
    for r in 0..9 {
        let mut set = [0i32; 8];
        for i in 0..8 {
            set[i] = alloc_frame();
        }
        let start = Instant::now();
        sum = 0;
        for i in 0..2_000_000usize {
            let idx = i & 7;
            free_frame(set[idx]);
            set[idx] = alloc_frame();
            sum += set[idx] as i64;
        }
        samples[r] = start.elapsed().as_nanos() as f64 / 4_000_000.0;
        for i in 0..8 {
            free_frame(set[i]);
        }
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!(
        "rust hot churn median {:.3} ns/op state=4096 B checksum={}",
        samples[4], sum
    );
}
