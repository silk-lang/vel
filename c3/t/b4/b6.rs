struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn take(e: E) { println!("take E{}", e.0); }
struct Q(u8);
impl Drop for Q { fn drop(&mut self) { println!("drop Q{}", self.0); if self.0 == 1 { panic!("boom"); } } }
struct R { a: E, q: Q, b: E }
fn main() {
    let r = std::panic::catch_unwind(|| {
        let bx = R { a: E(1), q: Q(1), b: E(2) };
        take(bx.a);
        println!("before end");
    });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| {
        let bx = Box::new(R { a: E(1), q: Q(1), b: E(2) });
        println!("before end");
        let _ = &bx;
    });
    println!("caught {}", r.is_err());
}
