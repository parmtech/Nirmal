// SPDX-License-Identifier: Apache-2.0
fn fib(n: i32) i32 {
    return if (n < 2) n else fib(n - 1) + fib(n - 2);
}
pub fn main() u8 {
    var total: i32 = 0;
    var i: i32 = 1;
    while (i <= 10_000_000) : (i += 1) {
        total += @mod(i, 97);
    }
    return @intCast(@mod(@mod(total, 251) + @mod(fib(28), 251), 251));
}
