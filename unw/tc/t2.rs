fn a1(x: u32) -> u32 { x * 2 }
fn b1(x: u32) -> u32 { x * 3 }
fn main() { let v: &[fn(u32) -> u32] = &[a1, b1]; println!("{}", (v[1])(2)); }
