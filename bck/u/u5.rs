union U { a: [u32; 2], b: u64 }
fn main() { let mut u = U { b: 1 }; let i = 0; u.a[i] = 3; }
