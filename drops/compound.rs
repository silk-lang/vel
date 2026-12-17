// RHS panics / moves out of destination / partial moves / loops.
use std::panic;
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct P { a: E, b: E }
fn mk(n: u8, p: bool) -> E { if p { panic!("boom {}", n); } E(n) }
fn grow(e: E) -> E { E(e.0 + 1) }
fn set_via(r: &mut E, p: bool) { *r = mk(9, p); println!("set_via done"); }
fn main() {
    panic::set_hook(Box::new(|_| println!("panic hook")));
    let mut x = E(1);
    x = grow(x);
    println!("after x = grow(x) {}", x.0);
    let r = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let mut y = E(2);
        y = mk(3, true);
        println!("unreachable {}", y.0);
    }));
    println!("caught {}", r.is_err());
    let mut z = E(4);
    let r2 = panic::catch_unwind(panic::AssertUnwindSafe(|| { set_via(&mut z, true); }));
    println!("caught2 {} z={}", r2.is_err(), z.0);
    set_via(&mut z, false);
    let mut p = P { a: E(10), b: E(11) };
    let moved = p.a;
    println!("moved {}", moved.0);
    p.a = E(12);
    println!("reinit p.a");
    p = P { a: E(13), b: E(14) };
    println!("after p =");
    let mut q = P { a: E(15), b: E(16) };
    drop(q.b);
    q = P { a: E(17), b: E(18) };
    println!("after q =");
    let mut acc = E(20);
    for i in 0..3u8 {
        acc = E(21 + i);
        println!("loop {}", i);
    }
    let mut v = vec![E(30), E(31)];
    let rr = &mut v[0];
    for i in 0..2u8 { *rr = E(40 + i); }
    println!("after loop rr");
    let mut c = Some(E(50));
    let mut cl = || { c = None; println!("in closure"); };
    cl();
    println!("after closure");
    let mut d = E(60);
    let mut cl2 = |n| { d = E(n); };
    cl2(61);
    cl2(62);
    println!("end {}", acc.0);
}
