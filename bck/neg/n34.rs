struct E(u8);
fn f(c: bool) { let b = Box::new(E(1)); if c { let x = *b; println!("{}", x.0); } println!("{}", b.0); }
fn main() { f(true); }
