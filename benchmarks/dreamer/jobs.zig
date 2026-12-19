const std = @import("std");

pub fn main() u8 {
    const allocator = std.heap.page_allocator;
    const args = std.process.argsAlloc(allocator) catch return 2;
    defer std.process.argsFree(allocator, args);
    if (args.len != 2) return 2;
    const contents = std.fs.cwd().readFileAlloc(allocator, args[1], 1048576) catch return 2;
    defer allocator.free(contents);
    var lines = std.mem.tokenizeScalar(u8, contents, '\n');
    var buffer: [8192]u8 = undefined;
    var writer = std.fs.File.stdout().writer(&buffer);
    const out = &writer.interface;
    while (lines.next()) |line| {
        var fields = std.mem.tokenizeScalar(u8, line, ' ');
        var values: [5]i32 = undefined;
        for (&values) |*value| {
            value.* = std.fmt.parseInt(i32, fields.next() orelse return 2, 10) catch return 2;
        }
        const first = @subWithOverflow(values[0], values[1]);
        const second = @subWithOverflow(values[0], values[2]);
        const one = (values[3] == 0 or values[1] == values[4]) and first[1] == 0;
        const two = (values[3] == 0 or values[2] == values[4]) and second[1] == 0;
        if (!one and !two) {
            out.writeAll("!3\n") catch return 2;
        } else if (one and two and first[0] != second[0]) {
            out.writeAll("!4\n") catch return 2;
        } else {
            out.print("{d}\n", .{if (one) first[0] else second[0]}) catch return 2;
        }
    }
    out.flush() catch return 2;
    return 0;
}
