pub fn main() u8 {
    var x: f64 = 1.0;
    for (0..50000000) |_| {
        x = x * 1.0000001 + 0.5;
        if (x > 1000000.0) x -= 999999.0;
    }
    const n: i32 = @intFromFloat(x);
    return @intCast(@mod(n, 251));
}
