const X: u32 = 5u32.abs_diff(3);
const Y: u32 = 100u32.div_ceil(7);
const Z: i32 = (-7i32).rem_euclid(3);
fn main() { println!("{} {} {}", X, Y, Z); }
