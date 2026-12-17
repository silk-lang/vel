struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn take(e: E) { println!("take E{}", e.0); }
struct Q(u8);
impl Drop for Q { fn drop(&mut self) { println!("drop Q{}", self.0); if self.0 == 1 { panic!("boom"); } } }
struct R { a: E, q: Q, b: E }
struct O { x: E, inner: R, y: E }
enum En { A(E, Q, E), B(E) }
fn main() {
    let r = std::panic::catch_unwind(|| {
        let o = O { x: E(1), inner: R { a: E(2), q: Q(1), b: E(3) }, y: E(4) };
        take(o.inner.a); take(o.x); println!("end1");
    });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| {
        let o = Box::new(O { x: E(5), inner: R { a: E(6), q: Q(1), b: E(7) }, y: E(8) });
        take(o.inner.a); println!("end2");
    });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| {
        let e = En::A(E(9), Q(1), E(10));
        if let En::A(a, _, _) = e { take(a); }
        println!("end3");
    });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| {
        let c = std::cell::Cell::new(0);
        let o = R { a: E(11), q: Q(2), b: E(12) };
        if c.get() == 0 { take(o.a); }
        println!("end4");
    });
    println!("caught {}", r.is_err());
}
