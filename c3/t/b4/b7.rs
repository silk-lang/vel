struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn mk(n: u8) -> Box<P> { Box::new(P { a: E(n), b: E(n + 1), c: (E(n + 2), E(n + 3)) }) }
trait Tr { fn id(&self) -> u8; }
impl Tr for E { fn id(&self) -> u8 { self.0 } }
struct G<T> { x: T, y: E }
fn gen<T: Tr>(b: Box<G<T>>, c: bool) -> u8 {
    let r = if c { let x = b.x; x.id() } else { b.y.0 };
    println!("gen end");
    r
}
fn dynb(c: bool) {
    let b: Box<dyn Tr> = Box::new(E(90));
    if c { let o: Box<dyn Tr> = b; println!("moved {}", o.id()); } else { println!("id {}", b.id()); }
    println!("dyn end");
}
fn main() {
    println!("{}", gen(Box::new(G { x: E(1), y: E(2) }), true));
    println!("{}", gen(Box::new(G { x: E(3), y: E(4) }), false));
    dynb(true); dynb(false);
    let b = mk(10);
    let f = move || { let b = b; take(b.a); println!("closure"); };
    f();
    println!("after closure");
    let ob: Option<Box<P>> = Some(mk(20));
    if let Some(bb) = ob { take(bb.c.1); println!("opt"); }
    let mut v = vec![mk(30)];
    let last = v.pop().unwrap();
    take(last.b);
    println!("end");
}
