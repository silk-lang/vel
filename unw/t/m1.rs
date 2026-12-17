struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn f(a: u8, b: u8) -> u8 { let mut x = E(1); let c = a + b; x = E(2); let _y = E(3); c }
fn main() { f(1, 2); }
