#[derive(Clone, Copy)]
union U { a: u32, b: f32 }
fn main() { let u = U { a: 1 }; unsafe { match u { U { a: 1 } => {} } } }
