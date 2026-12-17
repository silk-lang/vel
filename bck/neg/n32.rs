struct E(u8);
fn main() { let mut b = Box::new(E(1)); let x = *b; let r = &b; println!("{} {}", x.0, r.0); }
