fn a1(x: u32) -> u32 { x * 2 }
fn main() { let v: &(u32, fn(u32) -> u64) = &(1, a1); }
