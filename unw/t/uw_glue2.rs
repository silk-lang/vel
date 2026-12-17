// Drop glue continues after a panicking destructor: enums, tuples, closures, boxed slices, arrays of structs.
use std::panic::{self, AssertUnwindSafe};
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); if self.0 % 2 == 1 { panic!("bomb {}", self.0); } } }
enum En { A(E, Bomb, E), B(Bomb, E), C }
struct Pair { b: Bomb, e: E }
fn run(name: &str, f: impl FnOnce()) {
    let r = panic::catch_unwind(AssertUnwindSafe(f));
    println!("{} {}", name, r.is_err());
}
fn main() {
    panic::set_hook(Box::new(|i| println!("hook {:?}", i.payload().downcast_ref::<String>())));
    run("enumA", || { let _g = E(1); let _x = En::A(E(2), Bomb(3), E(4)); });
    run("enumB", || { let _x = En::B(Bomb(5), E(6)); let _g = E(7); });
    run("enumC", || { let _x = En::C; let _g = E(8); });
    run("tuple", || { let _t = (E(9), Bomb(11), E(10), Bomb(12)); });
    run("closure", || { let b = Bomb(13); let e = E(14); let c = move || { let _ = (&b, &e); }; drop(c); });
    run("boxslice", || { let v: Box<[Bomb]> = vec![Bomb(16), Bomb(17), Bomb(18)].into_boxed_slice(); drop(v); });
    run("arrpairs", || { let _a = [Pair { b: Bomb(19), e: E(20) }, Pair { b: Bomb(22), e: E(21) }]; });
    run("vecvec", || { let _v = vec![vec![Bomb(24), Bomb(25), Bomb(26)], vec![Bomb(28)]]; });
    run("option", || { let _o = Some((Bomb(27), E(30))); });
    println!("end");
}
