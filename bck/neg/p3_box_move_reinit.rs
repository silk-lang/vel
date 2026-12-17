struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let mut b = Box::new(E(1)); let x = *b; *b = E(2); println!("{} {}", x.0, b.0); }
