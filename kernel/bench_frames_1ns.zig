// SPDX-License-Identifier: Apache-2.0
// Same 4 KiB bitmap+cache design as bench_frames_1ns.c, Zig
// ReleaseSafe (safety checks on).
const std = @import("std");
const FIRST = 512;
const LIMIT = 32768;
const FRAMES = LIMIT - FIRST;
var bits: [1024]u32 = [_]u32{0} ** 1024; // exactly 4096 B

inline fn allocFrame() i32 {
    if (bits[0] > 0) {
        bits[0] -= 1;
        return @intCast(bits[2 + bits[0]]);
    }
    var w: usize = bits[1];
    while (w < 1024 and bits[0] < 14) {
        if (bits[w] == 0) {
            w += 1;
            continue;
        }
        const b: u5 = @intCast(@ctz(bits[w]));
        bits[w] &= ~(@as(u32, 1) << b);
        bits[2 + bits[0]] = @intCast(w * 32 + b);
        bits[0] += 1;
        if (bits[w] == 0) w += 1;
    }
    bits[1] = @intCast(w);
    if (bits[0] > 0) {
        bits[0] -= 1;
        return @intCast(bits[2 + bits[0]]);
    }
    return -1;
}
inline fn freeFrame(f: i32) void {
    if (bits[0] < 14) {
        bits[2 + bits[0]] = @intCast(f);
        bits[0] += 1;
        return;
    }
    const fu: usize = @intCast(f);
    bits[fu / 32] |= @as(u32, 1) << @intCast(fu % 32);
    if (fu / 32 < bits[1]) bits[1] = @intCast(fu / 32);
}
pub fn main() !void {
    var f: usize = FIRST;
    while (f < LIMIT) : (f += 1) bits[f / 32] |= @as(u32, 1) << @intCast(f % 32);
    bits[0] = 0;
    bits[1] = FIRST / 32;
    var held: [FRAMES]i32 = undefined;
    var samples: [9]f64 = undefined;
    var sum: i64 = 0;
    for (0..9) |r| {
        var timer = try std.time.Timer.start();
        sum = 0;
        for (0..FRAMES) |i| {
            held[i] = allocFrame();
            sum += held[i];
        }
        var i: usize = FRAMES;
        while (i > 0) {
            i -= 1;
            freeFrame(held[i]);
        }
        samples[r] = @as(f64, @floatFromInt(timer.read())) / (2.0 * FRAMES);
    }
    std.sort.block(f64, &samples, {}, std.sort.asc(f64));
    std.debug.print("zig drain median {d:.3} ns/op state=4096 B checksum={d}\n", .{ samples[4], sum });
    for (0..9) |r| {
        var set: [8]i32 = undefined;
        for (0..8) |i| set[i] = allocFrame();
        var timer = try std.time.Timer.start();
        sum = 0;
        for (0..2_000_000) |i| {
            const idx = i & 7;
            freeFrame(set[idx]);
            set[idx] = allocFrame();
            sum += set[idx];
        }
        samples[r] = @as(f64, @floatFromInt(timer.read())) / 4_000_000.0;
        for (0..8) |i| freeFrame(set[i]);
    }
    std.sort.block(f64, &samples, {}, std.sort.asc(f64));
    std.debug.print("zig hot churn median {d:.3} ns/op state=4096 B checksum={d}\n", .{ samples[4], sum });
}
