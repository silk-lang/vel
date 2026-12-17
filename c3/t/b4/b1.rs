struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
fn main() {
    let mut bp = mk(10);
    take(bp.b);
    bp.b = E(15);
    take(bp.a);
    println!("1");
    bp = mk(20);
    take(bp.c.0);
    println!("2");
    bp = mk(30);
    println!("3");
    let w = Box::new(E(50));
    let i = *w;
    println!("whole {}", i.0);
    let mut w2 = Box::new(E(60));
    let i2 = *w2;
    *w2 = E(61);
    println!("reinit {}", i2.0);
    drop(w2);
    println!("end");
}
