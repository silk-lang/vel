struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn name(d: &D) -> &'static str { d.0 }
fn opt(n: &'static str, some: bool) -> Option<(D, D)> { if some { Some((mk(n), mk("w"))) } else { println!("none {}", n); None } }
fn f(some: bool) {
    let Some((a, _)) = opt(name(&mk("arg")), some) else {
        println!("else");
        return;
    };
    println!("ok {}", a.0);
}
fn main() {
    f(true);
    f(false);
    let r = std::panic::catch_unwind(|| {
        let (a, _b) = (mk("pa"), name(&mk("pt")));
        let (c, _) = (mk("pc"), mk("pw"));
        let _g = mk("g");
        if a.0.len() > 0 { panic!("p"); }
        println!("{}", c.0);
    });
    println!("caught {}", r.is_err());
}
