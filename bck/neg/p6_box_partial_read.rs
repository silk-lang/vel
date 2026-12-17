struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { a: E, b: E }
fn main() { let bp = Box::new(P { a: E(1), b: E(2) }); let x = bp.b; println!("{} {}", x.0, bp.a.0); }
