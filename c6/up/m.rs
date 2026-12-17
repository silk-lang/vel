#[allow(unconditional_panic, arithmetic_overflow)]
fn main() { let a = [1, 2, 3]; let x: u8 = 255 + 1; if a.len() > 10 { println!("{} {}", a[5], x); } }
