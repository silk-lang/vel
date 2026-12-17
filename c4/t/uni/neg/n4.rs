union U { a: u32, b: [u8; 4] }
fn main() { let u = U { a: 5 }; let U { b: [_, _, _, _] } = u; }
