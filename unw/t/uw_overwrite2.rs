// Overwrite drops whose old value panics: the new value is written and the frame keeps unwinding.
use std::panic::{self, AssertUnwindSafe};
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); if self.0 % 2 == 1 { panic!("bomb"); } } }
struct S { a: Bomb, b: E }
fn main() {
    panic::set_hook(Box::new(|_| println!("hook")));
    let mut v = vec![Bomb(2), Bomb(3)];
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(1);
        v[1] = Bomb(4);
        println!("unreachable");
    }));
    println!("index {} {}", r.is_err(), v[1].0);
    let mut s = S { a: Bomb(5), b: E(6) };
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(7);
        s.a = Bomb(8);
        println!("unreachable");
    }));
    println!("field {} {}", r.is_err(), s.a.0);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut o = Some(Bomb(9));
        let _g = E(10);
        o = None;
        println!("unreachable {}", o.is_none());
    }));
    println!("opt {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut b = Bomb(11);
        let _g = E(12);
        for i in 0..3 { b = Bomb(14 + 2 * i); }
        println!("unreachable {}", b.0);
    }));
    println!("loop {}", r.is_err());
    println!("end {}", v.len());
}
