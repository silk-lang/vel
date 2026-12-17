fn a1(x: u32) -> u32 { x * 2 }
fn main() { let u: &[fn(u32) -> u32] = &[a1; 3]; }
