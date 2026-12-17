struct B(u8);
fn d(s: &Box<B>) -> u8 { s.0 }
fn main() { let b = Box::new(B(3)); println!("{}", d(&b)); }
