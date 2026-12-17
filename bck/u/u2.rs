union U { a: u32, p: *mut u32 }
fn main() { let mut x = 1u32; let mut u = U { p: &mut x }; *u.p = 5; }
