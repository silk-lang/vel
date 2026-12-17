struct E(u8);
fn main() { let b = Box::new(Box::new(E(1))); let x = **b; println!("{} {}", x.0, b.0); }
