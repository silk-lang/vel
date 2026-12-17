union U { a: u32, b: f32 }
fn main() { let mut u = U { b: 1.0 }; let x = (u.a = 3); println!("{:?}", x); let y = u.b; }
