struct R(u8);
fn main() { let b = Box::new(R(1)); println!("{}", b.nothing()); }
