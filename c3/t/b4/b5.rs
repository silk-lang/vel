struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
fn main() {
    let mut bp = mk(1);
    take(bp.b);
    bp.b = E(9);
    let whole: Box<P> = bp;
    println!("reassembled {}", whole.b.0);
    let mut q = mk(20);
    let P { a, b, c } = *q;
    println!("destructured {} {} {}", a.0, b.0, (c.0).0);
    *q = P { a: E(30), b: E(31), c: (E(32), E(33)) };
    println!("end");
}
