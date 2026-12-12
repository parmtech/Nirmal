static mut CELLS: [i32; 1024] = [0; 1024];
fn main() {
    unsafe {
        for i in 0..1024 { CELLS[i] = (i % 97) as i32; }
        let mut total: i32 = 0;
        for _ in 0..10000 {
            for j in 0..1024 {
                total += CELLS[j];
                if total > 1000000000 { total %= 1000003; }
            }
        }
        std::process::exit(total % 251);
    }
}
