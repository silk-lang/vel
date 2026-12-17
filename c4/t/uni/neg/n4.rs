union U { a: u32, b: (u8, u8, u16) }
fn main() { let u = U { a: 5 }; let U { b: (_, _, _) } = u; }
