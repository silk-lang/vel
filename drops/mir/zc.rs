struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn ti(_: E) { println!("ti"); }
fn tp((_a, _): (E, E)) { println!("tp"); }
fn tq(E(n): E) { println!("tq {}", n); }
fn main() {
    ti(E(1));
    println!("after ti");
    tp((E(2), E(3)));
    println!("after tp");
    tq(E(4));
    println!("after tq");
    let _ = E(5);
    println!("after let _");
}
