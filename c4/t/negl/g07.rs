const A: f64 = -1.5; const B: i32 = -0b1; const C: isize = -0o17;
enum E { M = -128, N = -(127) }
fn main() { println!("{} {} {} {} {}", A, B, C, E::M as i32, E::N as i8); }
