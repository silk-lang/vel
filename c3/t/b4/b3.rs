struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
struct S { bx: Box<P>, e: E }
fn arg(bp: Box<P>) { take(bp.c.0); println!("arg end"); }
fn main() {
    for i in 0..3u8 {
        let bp = mk(10 * i);
        if i % 2 == 0 { take(bp.a); }
        println!("iter {}", i);
    }
    arg(mk(40));
    let nb: Box<Box<P>> = Box::new(mk(50));
    take(nb.b);
    println!("nested");

    let nb2: Box<Box<P>> = Box::new(mk(60));
    let inner: Box<P> = *nb2;
    println!("nested whole {}", inner.a.0);
    let s = S { bx: mk(80), e: E(89) };
    take(s.bx.a);
    println!("struct");
    drop(s.e);
    println!("end");
}
