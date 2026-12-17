struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn pair(a: &'static str, b: &'static str) -> (D, D) { (mk(a), mk(b)) }
fn main() {
    let mut v = Vec::new();
    for (i, (a, _)) in [pair("f0", "g0"), pair("f1", "g1")].into_iter().enumerate() {
        println!("loop {} {}", i, a.0);
        v.push(a);
    }
    println!("after8 {}", v.len());
}
