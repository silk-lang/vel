struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn main() {
    let mut v = Vec::new();
    for (a, _) in [(mk("f0"), mk("g0")), (mk("f1"), mk("g1"))] {
        println!("loop {}", a.0);
        v.push(a);
    }
    println!("after {}", v.len());
    let mut w = Vec::new();
    for (i, a) in [mk("h0"), mk("h1")].into_iter().enumerate() {
        println!("loop2 {} {}", i, a.0);
        w.push(a);
    }
    println!("after2 {}", w.len());
}
