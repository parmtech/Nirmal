// SPDX-License-Identifier: Apache-2.0
pub fn main() u8 { var t: i32 = 0; var i: i32 = 1; while (i <= 50_000) : (i += 1) { var n = i; while (n > 1) { n = if (@mod(n, 2) == 0) @divTrunc(n, 2) else n * 3 + 1; t += 1; if (t > 1_000_000_000) t = @mod(t, 1_000_003); } } return @intCast(@mod(t, 251)); }
