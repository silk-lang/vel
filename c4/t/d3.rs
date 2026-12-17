struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { a: D, b: D }
fn pick(c: bool) {
    let arr = [D("c1"), D("c2"), D("c3")];
    if c { let [x, ..] = arr; println!("took {}", x.0); }
    println!("end pick {}", c);
}
fn arms(k: u8) {
    let arr = [D("m1"), D("m2"), D("m3"), D("m4")];
    match k {
        0 => { let [x, _, _, _] = arr; println!("{}", x.0); }
        1 => { let [_, _, _, z] = arr; println!("{}", z.0); }
        _ => { let [a, mid @ .., z] = arr; println!("{} {} {}", a.0, mid.len(), z.0); }
    }
    println!("end arms {}", k);
}
fn main() {
    pick(true); pick(false);
    arms(0); arms(1); arms(2);
    { let arr = [P { a: D("pa1"), b: D("pb1") }, P { a: D("pa2"), b: D("pb2") }]; let [P { a, .. }, _] = arr; println!("got {}", a.0); }
    println!("--");
    { let arr = [[D("n11"), D("n12")], [D("n21"), D("n22")]]; let [[_, x], _] = arr; println!("got {}", x.0); }
    println!("--");
    { let arr = [D("r1"), D("r2"), D("r3"), D("r4"), D("r5")]; let [ref a, b, .., e] = arr; println!("{} {} {}", a.0, b.0, e.0); }
    println!("--");
    { let arr = [D("s1"), D("s2"), D("s3"), D("s4")]; let [_, rest @ ..] = arr; println!("{}", rest.len()); }
    println!("--");
    { let arr = [Some(D("o1")), None, Some(D("o3"))]; if let [Some(x), _, _] = arr { println!("o {}", x.0); } }
    println!("--");
    { let t = ([D("t1"), D("t2")], D("t3")); let ([_, y], _) = t; println!("{}", y.0); }
    println!("end");
}
