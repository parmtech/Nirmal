// SPDX-License-Identifier: Apache-2.0
fn main() { let mut t: i32 = 0; let mut i: i32 = 1; while i <= 50_000 { let mut n = i; while n > 1 { n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 }; t += 1; if t > 1_000_000_000 { t %= 1_000_003; } } i += 1; } std::process::exit(t % 251); }
