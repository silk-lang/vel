struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
fn main() { let mut b = mk(1); let r = &b.b; take(b.a); b = mk(2); println!("{}", r.0); }
