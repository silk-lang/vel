struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn main() {
    {
        let a = [mk("a0"), mk("a1")];
        let [m, n] = a;
        println!("after1 {} {}", m.0, n.0);
    }
    {
        let a = [mk("b0"), mk("b1"), mk("b2")];
        let [m, ..] = a;
        println!("after2 {}", m.0);
    }
    {
        let a = (mk("c0"), [mk("c1"), mk("c2")]);
        let (_, [_, q]) = a;
        println!("after3 {}", q.0);
    }
}
