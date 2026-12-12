// SPDX-License-Identifier: Apache-2.0
pub fn main() u8 { var t: i32 = 0; var i: i32 = 1; while (i <= 10_000_000) : (i += 1) { t += @divTrunc(i * 7, 13) + @mod(i, 97); if (t > 1_000_000_000) t = @mod(t, 1_000_003); } return @intCast(@mod(t, 251)); }
