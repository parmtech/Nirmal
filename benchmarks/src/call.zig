// SPDX-License-Identifier: Apache-2.0
fn add(a: i32, b: i32) i32 { return a + b; }
pub fn main() u8 { var t: i32 = 0; var i: i32 = 1; while (i <= 20_000_000) : (i += 1) { t = add(t, @mod(i, 89)); } return @intCast(@mod(t, 251)); }
