fn a1(x: u32) -> u32 { x * 2 }
fn b1(x: u32) -> u32 { x * 3 }
fn main() { let v: Vec<(u32, fn(u32) -> u32)> = vec![(1, a1), (2, b1)]; println!("{}", (v[1].1)(v[0].0)); }
