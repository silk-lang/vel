// Drop order: shadowing, match bindings, let-else, while-let temporaries, closures' captures, enum fields.
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
enum En { Two(D, Z, D), Named { a: D, z: Z }, Unit }
struct Outer { first: D, z: Z, last: D }
impl Drop for Outer { fn drop(&mut self) { println!("drop Outer"); } }
fn pick(n: u8) -> Option<D> { if n > 0 { Some(D("picked")) } else { None } }
fn main() {
    let x = D("shadow1");
    let x = (x, D("shadow2"));
    let _ = &x;
    match En::Two(D("t0"), Z, D("t2")) {
        En::Two(a, _, c) => println!("two {} {}", a.0, c.0),
        _ => {}
    }
    println!("after match1");
    match (En::Named { a: D("na"), z: Z }) {
        En::Named { z, .. } => { println!("named"); drop(z); }
        _ => {}
    }
    println!("after match2");
    let Some(p) = pick(1) else { return; };
    println!("let-else {}", p.0);
    let mut n = 2;
    while let Some(d) = pick(n) { println!("loop {}", d.0); n -= 1; }
    println!("after while-let");
    let a = D("cap-a"); let z = Z; let b = D("cap-b");
    let c = move || { let _ = (&b, &z, &a); };
    drop(c);
    println!("after closure drop");
    let o = Outer { first: D("first"), z: Z, last: D("last") };
    drop(o);
    let e = En::Unit;
    let v = vec![En::Two(D("v0"), Z, D("v0b")), En::Unit, En::Named { a: D("v2"), z: Z }];
    drop(v);
    let _ = e;
    println!("end");
}
