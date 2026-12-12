// SPDX-License-Identifier: Apache-2.0
fn main() { let mut t: i32 = 0; let mut i: i32 = 1; while i <= 10_000_000 { t += (i * 7) / 13 + i % 97; if t > 1_000_000_000 { t %= 1_000_003; } i += 1; } std::process::exit(t % 251); }
