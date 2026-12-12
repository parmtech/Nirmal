// SPDX-License-Identifier: Apache-2.0
// Zig port of the bench.c tick policy, same guards and state layout.
// Benchmark comparison only; not part of the kernel image.
const TASKS: i32 = 8;

const Policy = struct {
    state: [9]i32 = [_]i32{0} ** 9,
    weight: [9]i32 = [_]i32{0} ** 9,
    delay: [9]i32 = [_]i32{0} ** 9,
    used: [9]i32 = [_]i32{0} ** 9,
    count: i32 = 0,
    current: i32 = 0,
    last: i32 = 0,
    budget: i32 = 0,
    clock: i32 = 0,
    sleeping: i32 = 0,
};

var p: Policy = .{};

export fn zig_init() void {
    const weights = [_]i32{ 0, 1, 2, 3, 4, 1, 2, 3, 4 };
    p.count = TASKS;
    var id: usize = 1;
    while (id <= TASKS) : (id += 1) {
        p.state[id] = 1;
        p.weight[id] = weights[id];
    }
    p.last = 1;
    p.current = 1;
    p.budget = 1;
}

export fn zig_step(event: i32) i32 {
    if (event != 1 or p.clock >= 1_000_000_000) return -1;
    if (@as(u32, @bitCast(p.count)) > TASKS or
        @as(u32, @bitCast(p.current)) > TASKS or
        @as(u32, @bitCast(p.last)) > TASKS) @trap();
    p.clock += 1;
    const cur: usize = @intCast(p.current);
    p.used[cur] = @addWithOverflow(p.used[cur], 1)[0];
    if (p.sleeping > 0) {
        var i: usize = 1;
        while (i <= @as(usize, @intCast(p.count))) : (i += 1) {
            if (p.state[i] != 2) continue;
            p.delay[i] -= 1;
            if (p.delay[i] == 0) {
                p.state[i] = 1;
                p.sleeping -= 1;
            }
        }
    }
    if (p.budget > 1) {
        p.budget -= 1;
        return p.current;
    }
    var id = p.last;
    var remaining = p.count;
    while (remaining > 0) : (remaining -= 1) {
        id = if (id >= p.count) 1 else id + 1;
        if (p.state[@intCast(id)] == 1) {
            p.last = id;
            p.current = id;
            p.budget = p.weight[@intCast(id)];
            return id;
        }
    }
    p.current = 0;
    p.budget = 0;
    return 0;
}
