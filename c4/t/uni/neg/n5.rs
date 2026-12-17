union U { a: u32, b: f32 }
fn main() { let u = U { a: 5 }; match u { U { a: 1 | _ } => {} } }
