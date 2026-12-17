union U { a: u32, b: f32, p: &'static mut u32 }
fn main() { let mut u = U { a: 1 }; u.b = 2.0; }
