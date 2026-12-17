union U { a: u32, b: f32 }
fn main() { let u = U { a: 5 }; if let U { a: 3 } = u {} }
