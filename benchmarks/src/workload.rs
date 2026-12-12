// SPDX-License-Identifier: Apache-2.0
fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}
fn main() {
    let mut total: i32 = 0;
    let mut i: i32 = 1;
    while i <= 10_000_000 {
        total += i % 97;
        i += 1;
    }
    std::process::exit((total % 251 + fib(28) % 251) % 251);
}
