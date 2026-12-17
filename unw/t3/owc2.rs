struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) { println!("drop {}", self.0); if self.0.starts_with("bad") { panic!("drop panic {}", self.0); } }
}
fn make(n: &'static str) -> D { println!("make {}", n); D(n) }
fn boom(n: &'static str) -> D { println!("boom {}", n); panic!("boom {}", n) }
fn set(r: &mut D, n: &'static str) { *r = make(n); }
fn set_boom(r: &mut D) { *r = boom("deref"); }
fn cond(c: bool) {
    let mut x = make("c0");
    if c { drop(x); }
    x = make("c1");
    println!("cond {} {}", c, x.0);
}
fn main() {
    let mut a = D("bad-a");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| set(&mut a, "new-a")));
    println!("r1 {} {}", r.is_err(), a.0);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| set_boom(&mut a)));
    println!("r2 {} {}", r.is_err(), a.0);
    cond(true);
    cond(false);
    let x: D;
    x = make("uninit");
    let mut y = make("y0");
    drop(y);
    y = make("y1");
    let mut z = make("z0");
    for i in 0..3 {
        z = make(if i == 0 { "z1" } else if i == 1 { "z2" } else { "z3" });
    }
    let mut w = Some(make("w0"));
    let _t = w.take();
    w = Some(make("w1"));
    let mut v = vec![make("v0"), make("bad-v1")];
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { v[1] = make("v1new"); }));
    println!("r3 {} {}", r.is_err(), v[1].0);
    println!("end {} {} {} {}", x.0, y.0, z.0, w.as_ref().unwrap().0);
}
