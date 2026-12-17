#[derive(Clone, Copy)] struct P { x: u32, y: u32 }
union U { a: P, b: u64 }
fn main() { let mut u = U { b: 1 }; u.a.x = 3; }
