const std = @import("std");

pub fn main() u8 {
    const allocator = std.heap.page_allocator;
    const args = std.process.argsAlloc(allocator) catch return 2;
    defer std.process.argsFree(allocator, args);
    if (args.len != 2) return 2;
    const contents = std.fs.cwd().readFileAlloc(allocator, args[1], 1048576) catch return 2;
    defer allocator.free(contents);
    if (!std.mem.startsWith(u8, contents, "DRMF\x01\x02\x00\x00")) return 2;
    const payload = contents[8..];
    if (payload.len == 0 or payload.len % 8 != 0) return 2;
    var buffer: [8192]u8 = undefined;
    var writer = std.fs.File.stdout().writer(&buffer);
    const out = &writer.interface;
    out.writeAll("DRMR\x01\x02\x00\x00") catch return 2;
    var i: usize = 0;
    while (i < payload.len) : (i += 8) {
        const a = std.mem.readInt(i32, payload[i..][0..4], .little);
        const b = std.mem.readInt(i32, payload[i+4..][0..4], .little);
        const end = @as(i64, a) + 60 * @as(i64, b);
        const err = end < std.math.minInt(i32) or end > std.math.maxInt(i32);
        var pair: [8]u8 = undefined;
        std.mem.writeInt(i32,pair[0..4],if (err) 0 else @intCast(end),.little);
        std.mem.writeInt(i32,pair[4..8],if (err) 3 else 0,.little);
        out.writeAll(&pair) catch return 2;
    }
    out.flush() catch return 2;
    return 0;
}
