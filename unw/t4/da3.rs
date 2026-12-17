struct D(&'static str);
impl Drop for D {
    fn drop(&mut self) { println!("drop {}", self.0); if self.0.starts_with("bad") { panic!("drop {}", self.0); } }
}
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn pair(a: &'static str, b: &'static str) -> (D, D) { (mk(a), mk(b)) }
struct S { f: D, g: D }
struct W(D, D, D);
fn boom() -> D { panic!("boom") }
fn main() {
    let mut a = mk("a0");
    let mut b = mk("b0");
    println!("-- pair");
    (a, b) = pair("a1", "b1");
    println!("-- swap");
    (a, b) = (b, a);
    println!("-- wild");
    (a, _) = pair("a2", "w2");
    println!("-- rest");
    (.., b) = (mk("r0"), mk("r1"), mk("b3"));
    println!("-- struct");
    let mut s = S { f: mk("f0"), g: mk("g0") };
    S { f: s.g, g: s.f } = S { f: mk("f1"), g: mk("g1") };
    println!("-- tuple struct");
    W(a, _, b) = W(mk("a4"), mk("x4"), mk("b4"));
    println!("-- slice");
    let mut v = vec![mk("v0"), mk("v1")];
    [v[1], v[0]] = [mk("v1n"), mk("v0n")];
    println!("-- nested");
    ((a, b), s.f) = ((mk("a5"), mk("b5")), mk("f5"));
    println!("-- deref");
    let mut bx = Box::new(mk("bx0"));
    (*bx, a) = (mk("bx1"), mk("a6"));
    println!("-- uninit");
    let (c, d): (D, D);
    (c, d) = pair("c", "d");
    println!("-- moved");
    drop(a);
    (a, _) = (mk("a7"), mk("w7"));
    println!("-- panic in rhs");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut e = mk("e0");
        let mut f = mk("f0");
        (e, f) = (mk("e1"), boom());
        println!("unreached {} {}", e.0, f.0);
    }));
    println!("caught {}", r.is_err());
    println!("-- panic in old drop");
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut e = D("bad-e");
        let mut f = mk("f8");
        (e, f) = (mk("e9"), mk("f9"));
        println!("unreached {} {}", e.0, f.0);
    }));
    println!("caught {}", r.is_err());
    println!("-- end {} {} {} {} {} {} {} {}", a.0, b.0, s.f.0, s.g.0, v[0].0, bx.0, c.0, d.0);
}
