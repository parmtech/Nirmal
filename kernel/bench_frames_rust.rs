// SPDX-License-Identifier: Apache-2.0
// Frame free-list, Rust version: same algorithm/guards as Nirmal
// frames (state array, double-free rejection), drain+release.
use std::time::Instant;
const FIRST: i32 = 512;
const LIMIT: i32 = 32768;
fn main() {
    let mut state = vec![0i32; LIMIT as usize];
    let mut head: i32 = -1;
    let mut count: i32 = 0;
    for f in FIRST..LIMIT {
        state[f as usize] = head;
        head = f;
        count += 1;
    }
    let mut samples = [0f64; 9];
    for rep in 0..9 {
        let start = Instant::now();
        let mut held = Vec::with_capacity((LIMIT - FIRST) as usize);
        let mut sum: i64 = 0;
        while head >= 0 {
            let f = head;
            head = state[f as usize];
            state[f as usize] = -2;
            count -= 1;
            held.push(f);
            sum += f as i64;
        }
        for &f in held.iter().rev() {
            assert!(state[f as usize] == -2);
            state[f as usize] = head;
            head = f;
            count += 1;
        }
        samples[rep] = start.elapsed().as_nanos() as f64
            / (2.0 * (LIMIT - FIRST) as f64);
        println!("rust-freelist rep{} {:.3} ns/op checksum={} count={}",
                 rep, samples[rep], sum, count);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("rust-freelist median {:.3} ns/op", samples[4]);
}
