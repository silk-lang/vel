struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
fn f(c: u8) {
    println!("-- f {}", c);
    let bp = mk(10 * c);
    if c == 1 { take(bp.a); } else if c == 2 { drop(bp); println!("dropped whole"); return; }
    if c == 3 { take(bp.c.1); }
    println!("end f");
}
fn g(c: bool) {
    println!("-- g {}", c);
    let bp = mk(70);
    if c { take(bp.b); } else { let x = bp; println!("moved {}", x.a.0); }
    println!("end g");
}
fn main() { for c in 0..4 { f(c); } g(true); g(false); }
