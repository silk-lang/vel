// Panics during assignment, inside Drop, and unwinding through overwrites.
use std::panic::{self, AssertUnwindSafe};
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
struct Bomb(u8);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); if self.0 == 1 { panic!("bomb"); } } }
fn mk(p: bool) -> E { if p { panic!("mk") } E(9) }
fn main() {
    panic::set_hook(Box::new(|_| println!("panic hook")));
    let mut slot = E(1);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _z = Z;
        let _e = E(2);
        slot = mk(true);
    }));
    println!("caught {} slot={}", r.is_err(), slot.0);
    let mut v = vec![E(3), E(4)];
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        v[1] = mk(true);
    }));
    println!("caught {} v1={}", r.is_err(), v[1].0);
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _a = E(5);
        let _z = Z;
        let _b = Bomb(1);
        let _c = E(6);
    }));
    println!("caught bomb {}", r.is_err());
    let r = panic::catch_unwind(|| {
        let _v = vec![Z, Z, Z];
        let _o = Some(Z);
        let _t = (Z, E(7));
        panic!("zst unwind");
    });
    println!("caught zst {}", r.is_err());
    println!("end");
}
