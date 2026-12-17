struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn make(n: &'static str) -> D { println!("make {}", n); D(n) }
fn make_panic(_n: &'static str) -> D { println!("make_panic"); panic!("boom") }
struct P(&'static str);
impl Drop for P {
    fn drop(&mut self) { println!("dropP {}", self.0); if self.0 == "bad" { panic!("drop panic"); } }
}
fn mkp(n: &'static str) -> P { println!("mkp {}", n); P(n) }
struct S { a: D, b: D }
fn main() {
    let mut x = make("a");
    x = make("b");
    println!("after1");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut y = make("c");
        y = make_panic("d");
        println!("unreached {}", y.0);
    }));
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _g = make("guard");
        let mut p = P("bad");
        p = mkp("new");
        println!("unreached {}", p.0);
    }));
    println!("caught2 {}", r.is_err());
    let mut s = S { a: make("sa"), b: make("sb") };
    s.a = make("sa2");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        s.b = make_panic("sb2");
    }));
    println!("caught3 {}", r.is_err());
    let mut v = vec![make("v0")];
    v[0] = make("v1");
    let mut bx = Box::new(make("bx"));
    *bx = make("bx2");
    let mut o: Option<D> = None;
    o = Some(make("o1"));
    o = Some(make("o2"));
    let mut uninit: D;
    uninit = make("u");
    println!("end {} {} {} {}", x.0, v[0].0, bx.0, uninit.0);
    drop(o);
}
