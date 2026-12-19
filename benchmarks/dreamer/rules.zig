const std = @import("std");
const slots = 64;
const rules = 128;
const choices = 8;
const Facts = [slots]?i32;
const Answer = union(enum) { value: i32, malformed, conflict, uncertain };
const Choice = struct { slot: usize, values: [2]i32 };

const Model = struct {
    goal: usize = slots,
    equations: [rules][3]usize = undefined,
    either: [choices]Choice = undefined,
    head: [slots]usize = @splat(0),
    next: [3 * rules + 1]usize = undefined,
    nrules: usize = 0,
    nchoices: usize = 0,

    fn settle(self: *const Model, facts: *Facts) bool {
        var pending: [rules]usize = undefined;
        var queued: [rules]bool = @splat(false);
        for (0..self.nrules) |i| {
            pending[i] = i;
            queued[i] = true;
        }
        var pos: usize = 0;
        var tail = self.nrules;
        while (pos < tail) : (pos += 1) {
            const index = pending[pos % rules];
            queued[index] = false;
            const out, const a, const b = self.equations[index];
            const x, const y, const z = .{ facts[out], facts[a], facts[b] };
            var slot: usize = undefined;
            var operation: struct { i32, u1 } = undefined;
            if (y != null and z != null) {
                slot = out;
                operation = @addWithOverflow(y.?, z.?);
            } else if (x != null and y != null) {
                slot = b;
                operation = @subWithOverflow(x.?, y.?);
            } else if (x != null and z != null) {
                slot = a;
                operation = @subWithOverflow(x.?, z.?);
            } else continue;
            if (operation[1] != 0) return false;
            const changed = bind(facts, slot, operation[0]) catch return false;
            if (!changed) continue;
            var edge = self.head[slot];
            while (edge != 0) : (edge = self.next[edge]) {
                const affected = (edge - 1) / 3;
                if (!queued[affected]) {
                    pending[tail % rules] = affected;
                    tail += 1;
                    queued[affected] = true;
                }
            }
        }
        return true;
    }

    fn evaluate(self: *const Model, facts: Facts, depth: usize) Answer {
        if (depth == self.nchoices) {
            for (self.equations[0..self.nrules]) |equation| {
                for (equation) |slot| {
                    if (facts[slot] == null) return .uncertain;
                }
            }
            return if (facts[self.goal]) |value| .{ .value = value } else .uncertain;
        }
        const choice = self.either[depth];
        var answer: Answer = .conflict;
        for (choice.values) |value| {
            var branch = facts;
            const changed = bind(&branch, choice.slot, value) catch continue;
            if (changed and !self.settle(&branch)) continue;
            switch (self.evaluate(branch, depth + 1)) {
                .uncertain => return .uncertain,
                .value => |n| {
                    if (answer == .value and answer.value != n) return .uncertain;
                    answer = .{ .value = n };
                },
                else => {},
            }
            if (choice.values[0] == choice.values[1]) break;
        }
        return answer;
    }
};

fn bind(facts: *Facts, slot: usize, value: i32) error{Conflict}!bool {
    if (facts[slot]) |known| {
        if (known != value) return error.Conflict;
        return false;
    }
    facts[slot] = value;
    return true;
}

fn number(word: ?[]const u8) ?i32 {
    const text = word orelse return null;
    if (text.len == 0 or text[0] == '+') return null;
    return std.fmt.parseInt(i32, text, 10) catch null;
}

fn parseSlot(word: ?[]const u8) ?usize {
    const text = word orelse return null;
    if (text.len < 2 or text[0] != 'v' or !std.ascii.isDigit(text[1])) return null;
    if (text[1] == '0' and text.len != 2) return null;
    const index = std.fmt.parseInt(usize, text[1..], 10) catch return null;
    return if (index < slots) index else null;
}

fn solve(line: []const u8) Answer {
    if (line.len > 16384) return .malformed;
    var model: Model = .{};
    var facts: Facts = @splat(null);
    var conflict = false;
    var statements = std.mem.splitScalar(u8, line, ';');
    while (statements.next()) |statement| {
        var words = std.mem.tokenizeAny(u8, statement, " \t\r");
        const op = words.next() orelse continue;
        const a = parseSlot(words.next()) orelse return .malformed;
        if (std.mem.eql(u8, op, "dream")) {
            if (model.goal != slots) return .malformed;
            model.goal = a;
        } else if (std.mem.eql(u8, op, "remember")) {
            const value = number(words.next()) orelse return .malformed;
            _ = bind(&facts, a, value) catch blk: {
                conflict = true;
                break :blk false;
            };
        } else if (std.mem.eql(u8, op, "either")) {
            if (model.nchoices == choices) return .malformed;
            const x = number(words.next()) orelse return .malformed;
            const y = number(words.next()) orelse return .malformed;
            model.either[model.nchoices] = .{ .slot = a, .values = .{ x, y } };
            model.nchoices += 1;
        } else if (std.mem.eql(u8, op, "together")) {
            if (model.nrules == rules) return .malformed;
            const b = parseSlot(words.next()) orelse return .malformed;
            const c = parseSlot(words.next()) orelse return .malformed;
            if (a == b or a == c or b == c) return .malformed;
            const keys = [_]usize{ a, b, c };
            model.equations[model.nrules] = keys;
            for (keys, 0..) |key, j| {
                const edge = 3 * model.nrules + j + 1;
                model.next[edge] = model.head[key];
                model.head[key] = edge;
            }
            model.nrules += 1;
        } else return .malformed;
        if (words.next() != null) return .malformed;
    }
    if (model.goal == slots) return .malformed;
    if (conflict or !model.settle(&facts)) return .conflict;
    return model.evaluate(facts, 0);
}

pub fn main() u8 {
    const allocator = std.heap.page_allocator;
    const args = std.process.argsAlloc(allocator) catch return 2;
    defer std.process.argsFree(allocator, args);
    if (args.len != 2) return 2;
    const content = std.fs.cwd().readFileAlloc(allocator, args[1], 1048576) catch return 2;
    defer allocator.free(content);
    var output_buffer: [8192]u8 = undefined;
    var writer = std.fs.File.stdout().writer(&output_buffer);
    const output = &writer.interface;
    var lines = std.mem.splitScalar(u8, content, '\n');
    var cursor: usize = 0;
    while (lines.next()) |line| {
        if (line.len == 0 and cursor == content.len) break;
        cursor += line.len + 1;
        switch (solve(line)) {
            .value => |value| output.print("{d}\n", .{value}) catch return 2,
            .malformed => output.writeAll("!2\n") catch return 2,
            .conflict => output.writeAll("!3\n") catch return 2,
            .uncertain => output.writeAll("!4\n") catch return 2,
        }
    }
    output.flush() catch return 2;
    return 0;
}
