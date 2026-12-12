var cells: [1024]i32 = undefined;
pub fn main() u8 {
    for (0..1024) |i| cells[i] = @intCast(i % 97);
    var total: i32 = 0;
    for (0..10000) |_| {
        for (0..1024) |j| {
            total += cells[j];
            if (total > 1000000000) total = @mod(total, 1000003);
        }
    }
    return @intCast(@mod(total, 251));
}
