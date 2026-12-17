fn a1(x: u32) -> u32 { x * 2 }
fn b1(x: u32) -> u32 { x * 3 }
fn main() { let v: (u32, fn(u32) -> u32) = (1, a1); let w: &(u32, fn(u32) -> u32) = &(2, b1); println!("{}", (v.1)(w.0)); }
