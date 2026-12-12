// SPDX-License-Identifier: Apache-2.0
// Frame free-list, Zig version: same algorithm/guards as Nirmal.
const std = @import("std");
const FIRST: i32 = 512;
const LIMIT: i32 = 32768;
pub fn main() !void {
    var state: [LIMIT]i32 = undefined;
    var head: i32 = -1;
    var count: i32 = 0;
    var f: i32 = FIRST;
    while (f < LIMIT) : (f += 1) {
        state[@intCast(f)] = head;
        head = f;
        count += 1;
    }
    var held: [LIMIT - FIRST]i32 = undefined;
    var samples: [9]f64 = undefined;
    for (0..9) |rep| {
        var timer = try std.time.Timer.start();
        var n: usize = 0;
        var sum: i64 = 0;
        while (head >= 0) {
            const fr = head;
            head = state[@intCast(fr)];
            state[@intCast(fr)] = -2;
            count -= 1;
            held[n] = fr;
            n += 1;
            sum += fr;
        }
        var i: usize = n;
        while (i > 0) {
            i -= 1;
            const fr = held[i];
            std.debug.assert(state[@intCast(fr)] == -2);
            state[@intCast(fr)] = head;
            head = fr;
            count += 1;
        }
        samples[rep] = @as(f64, @floatFromInt(timer.read())) /
            (2.0 * @as(f64, @floatFromInt(LIMIT - FIRST)));
        std.debug.print("zig-freelist rep{} {d:.3} ns/op checksum={} count={}\n",
                        .{ rep, samples[rep], sum, count });
    }
    std.sort.block(f64, &samples, {}, std.sort.asc(f64));
    std.debug.print("zig-freelist median {d:.3} ns/op\n", .{samples[4]});
}
