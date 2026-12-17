// KNOWN DIVERGENCE: a destructor that panics while an assignment drops the old value.
// rustc writes the new value into the place and keeps unwinding (dropping it and the other
// locals); vel unwinds out of the frame without running any of its cleanup.
use std::panic::{self, AssertUnwindSafe};
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u8);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); if self.0 == 1 { panic!("bomb"); } } }
fn main() {
    panic::set_hook(Box::new(|_| println!("panic hook")));
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _other = E(9);
        let mut b = Bomb(1);
        println!("before assign");
        b = Bomb(2);
        println!("unreachable {}", b.0);
    }));
    println!("caught assign bomb {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut bx = Box::new(Bomb(1));
        *bx = Bomb(3);
        println!("unreachable");
    }));
    println!("caught deref bomb {}", r.is_err());
}
