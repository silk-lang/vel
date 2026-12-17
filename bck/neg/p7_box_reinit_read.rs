struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let mut b = Box::new(E(1)); let x = *b; println!("{}", x.0); *b = E(2); println!("{}", b.0); let r = &b; println!("{}", r.0); }
