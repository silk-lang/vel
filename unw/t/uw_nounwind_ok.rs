// extern "C" fns and destructors that catch their own panics do not abort.
use std::panic::{self, AssertUnwindSafe};
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Careful(u32);
impl Drop for Careful {
    fn drop(&mut self) {
        let r = panic::catch_unwind(|| { let _x = E(100 + self.0); panic!("inner"); });
        println!("careful {} caught {}", self.0, r.is_err());
    }
}
extern "C" fn safe(x: u32) -> u32 {
    let r = panic::catch_unwind(|| { let _g = E(50); if x > 0 { panic!("x") } x });
    if r.is_err() { 7 } else { 0 }
}
extern "C-unwind" fn unwinds(x: u32) -> u32 { let _g = E(60); if x > 0 { panic!("cu") } x }
fn main() {
    panic::set_hook(Box::new(|_| println!("hook")));
    println!("safe {}", safe(std::hint::black_box(1)));
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _c = Careful(1); let _e = E(2); panic!("outer"); }));
    println!("careful outer {}", r.is_err());
    let r = panic::catch_unwind(AssertUnwindSafe(|| { let _e = E(3); unwinds(std::hint::black_box(1)) }));
    println!("c-unwind {}", r.is_err());
    println!("end");
}
