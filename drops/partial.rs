// Partial moves, reinit, conditional moves and overwrites, Box moves.
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E, c: (E, E) }
fn take(e: E) { println!("take E{}", e.0); }
fn cond(b: bool) -> bool { std::hint::black_box(b) }
fn main() {
    let mut p = P { a: E(1), b: E(2), c: (E(3), E(4)) };
    take(p.a);
    p.a = E(5);
    take(p.c.0);
    p = P { a: E(6), b: E(7), c: (E(8), E(9)) };
    println!("after p reassign");
    let mut q = P { a: E(10), b: E(11), c: (E(12), E(13)) };
    if cond(true) { take(q.b); }
    q.b = E(14);
    println!("after q.b");
    if cond(false) { take(q.c.1); }
    q = P { a: E(15), b: E(16), c: (E(17), E(18)) };
    println!("after q reassign");
    let mut x = E(20);
    if cond(true) { take(x); }
    x = E(21);
    println!("after x");
    let mut b = Box::new(E(30));
    let inner = *b;
    println!("moved out of box {}", inner.0);
    *b = E(31);
    println!("reinit box");
    let mut arr = [E(50), E(51)];
    for i in 0..2 { arr[i] = E(52 + i as u8); }
    println!("end");
}
