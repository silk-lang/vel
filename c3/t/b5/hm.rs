fn f() -> f64 { let r = &(1.5f32 as f64); *r }
fn g() -> (i8, u64, char) { let r = &(-3i32 as i8, -1i8 as u64, 97u8 as char); *r }
fn h() -> i32 { let r = &(-3i32); *r }
fn main() { println!("{} {:?} {}", f(), g(), h()); }
