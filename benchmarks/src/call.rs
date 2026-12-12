// SPDX-License-Identifier: Apache-2.0
fn add(a: i32, b: i32) -> i32 { a + b }
fn main() { let mut t: i32 = 0; let mut i: i32 = 1; while i <= 20_000_000 { t = add(t, i % 89); i += 1; } std::process::exit(t % 251); }
