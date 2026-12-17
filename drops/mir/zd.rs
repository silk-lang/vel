struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P(E, E);
fn ti(_: E) { println!("ti"); }
fn tp((_a, _): (E, E)) { println!("tp"); }
fn tq(E(n): E) { println!("tq {}", n); }
fn order((x, _): (E, E), (_, y): (E, E)) { println!("order {} {}", x.0, y.0); }
fn mixed(a: E, P(_, b): P, c: E) { println!("mixed {} {} {}", a.0, b.0, c.0); }
fn main() {
    ti(E(1));
    println!("after ti");
    tp((E(2), E(3)));
    println!("after tp");
    tq(E(4));
    println!("after tq");
    order((E(10), E(11)), (E(12), E(13)));
    mixed(E(20), P(E(21), E(22)), E(23));
    let c = |(_p, _): (E, E), _: E| println!("closure");
    c((E(30), E(31)), E(32));
    let a = E(40); let b = E(41);
    let f = move || { drop(a); println!("in f {}", b.0); };
    f();
    println!("after f");
    let _ = E(5);
    println!("after let _");
}
