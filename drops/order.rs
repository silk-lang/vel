// Drop order of locals/fields/temporaries with ZSTs mixed in, including during unwinding.
use std::panic;
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Z1;
impl Drop for Z1 { fn drop(&mut self) { println!("drop Z1"); } }
struct Z2;
impl Drop for Z2 { fn drop(&mut self) { println!("drop Z2"); } }
struct Mixed { _a: D, _z: Z1, _b: D, _z2: Z2 }
impl Drop for Mixed { fn drop(&mut self) { println!("drop Mixed"); } }
struct Pan;
impl Drop for Pan { fn drop(&mut self) { println!("drop Pan"); } }
fn tmp(s: &'static str) -> D { D(s) }
fn ztmp() -> Z1 { Z1 }
fn len_of(_: &D, _: &Z1) -> usize { 1 }
fn main() {
    panic::set_hook(Box::new(|_| println!("panic hook")));
    {
        let _a = D("a");
        let _z = Z1;
        let _m = Mixed { _a: D("m.a"), _z: Z1, _b: D("m.b"), _z2: Z2 };
        let _t = (Z2, D("t.1"), Z1);
        let _arr = [D("arr0"), D("arr1")];
    }
    println!("-- temporaries");
    let n = len_of(&tmp("tmp1"), &ztmp());
    println!("n={}", n);
    let _ = (ztmp(), tmp("tmp2"));
    println!("after let _ tuple");
    match ztmp() { _ => println!("in match") }
    println!("after match");
    if let Some(_) = Some(Z2) { println!("in if let"); }
    println!("after if let");
    println!("-- unwinding");
    let r = panic::catch_unwind(|| {
        let _a = D("u.a");
        let _z = Z1;
        let _m = Mixed { _a: D("u.m.a"), _z: Z1, _b: D("u.m.b"), _z2: Z2 };
        let _z2 = Z2;
        panic!("boom");
    });
    println!("caught {}", r.is_err());
    let r = panic::catch_unwind(|| {
        let _a = D("p.a");
        let _t = (Z1, D("p.t"), Z2, if true { panic!("mid") } else { D("never") });
    });
    println!("caught {}", r.is_err());
    let r = panic::catch_unwind(|| {
        let _v = vec![Z1, Z1];
        let _z = Z2;
        let _ = std::hint::black_box(Pan);
        panic!("x");
    });
    println!("caught {}", r.is_err());
    println!("end");
}
