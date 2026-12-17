struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
struct Q(u8);
impl Drop for Q { fn drop(&mut self) { println!("drop Q{}", self.0); if self.0 == 1 { panic!("boom"); } } }
struct R { a: E, q: Q, b: E }
fn main() {
    let r = std::panic::catch_unwind(|| {
        let bx = Box::new(R { a: E(1), q: Q(1), b: E(2) });
        take(bx.a);
        println!("before end");
    });
    println!("caught {}", r.is_err());
    let r2 = std::panic::catch_unwind(|| {
        let bx = mk(5);
        take(bx.a);
        if bx.b.0 == 6 { panic!("p2"); }
    });
    println!("caught2 {}", r2.is_err());
}
