#[derive(Clone, Copy)] struct P { x: u32, y: u32 }
union U { a: P, b: u64 }
fn main() { let mut u = U { b: 0 }; u.a.x = 3; u.a.y = 4; let s = unsafe { u.a.x + u.a.y }; println!("{}", s); }
