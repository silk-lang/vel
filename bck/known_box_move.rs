// KNOWN DIVERGENCE: moving out of (part of) a Box. rustc drops the parts of *b that are still
// initialized and frees the allocation; vel marks the whole box moved, so the remaining fields are
// never dropped and the allocation leaks (also for a whole `let x = *b;`, visible under valgrind).
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn main() {
    let mut bp = Box::new(P { a: E(40), b: E(41), c: (E(42), E(43)) });
    bp.a = E(44);
    take(bp.b);
    println!("partial box");
    let whole = Box::new(E(50));
    let inner = *whole;
    println!("moved whole {}", inner.0);
    println!("end");
}
