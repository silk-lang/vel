// Panics inside Drop impls reached through drop glue (fields, Vec elements, drop_in_place).
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::mem::ManuallyDrop;
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); if self.0 % 2 == 1 { panic!("bomb {}", self.0); } } }
struct Holder { a: E, b: Bomb, c: E }
struct Outer { h: Holder, d: E }
impl Drop for Outer { fn drop(&mut self) { println!("drop Outer"); } }
struct SelfBomb { x: E, y: E }
impl Drop for SelfBomb { fn drop(&mut self) { println!("drop SelfBomb"); panic!("selfbomb"); } }
fn main() {
    panic::set_hook(Box::new(|_| println!("hook")));
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(1);
        let h = Holder { a: E(2), b: Bomb(3), c: E(4) };
        let _g2 = E(5);
        drop(h);
        println!("unreachable");
    }));
    println!("field {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(6);
        let _o = Outer { h: Holder { a: E(7), b: Bomb(9), c: E(8) }, d: E(10) };
        println!("scope end");
    }));
    println!("outer {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(11);
        let v = vec![Bomb(12), Bomb(13), Bomb(14)];
        let _g2 = E(15);
        drop(v);
        println!("unreachable");
    }));
    println!("vec {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(16);
        let mut m = ManuallyDrop::new(Holder { a: E(17), b: Bomb(19), c: E(18) });
        let _g2 = E(20);
        unsafe { ptr::drop_in_place(&mut *m as *mut Holder) };
        println!("unreachable");
    }));
    println!("dip {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(21);
        let mut arr = ManuallyDrop::new([Bomb(22), Bomb(23), Bomb(24)]);
        let _g2 = E(25);
        unsafe { ptr::drop_in_place(&mut *arr as *mut [Bomb; 3]) };
        println!("unreachable");
    }));
    println!("arr {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(26);
        let s = SelfBomb { x: E(27), y: E(28) };
        let _g2 = E(29);
        drop(s);
    }));
    println!("selfbomb {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| {
        let _g = E(30);
        let b: Box<dyn std::any::Any> = Box::new(Bomb(31));
        let _g2 = E(32);
        drop(b);
    }));
    println!("dyn {}", r.is_err());
    println!("end");
}
