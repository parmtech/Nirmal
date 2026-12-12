fn main() {
    let mut x: f64 = 1.0;
    for _ in 0..50000000 {
        x = x * 1.0000001 + 0.5;
        if x > 1000000.0 { x -= 999999.0; }
    }
    std::process::exit((x as i32) % 251);
}
