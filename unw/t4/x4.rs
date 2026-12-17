struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn name(d: &D) -> &'static str { d.0 }
fn pair(a: &'static str, b: &'static str) -> (D, D) { (mk(a), mk(b)) }
fn main() {
    {
        let (a, b) = (name(&mk("tmp1")), mk("b1"));
        println!("after1 {} {}", a, b.0);
    }
    {
        let (ref a, _) = pair("ra", "rw");
        println!("after2 {}", a.0);
    }
    {
        let (a, _) = &pair("ea", "ew");
        println!("after3 {}", a.0);
    }
    {
        let Some((a, _)) = Some(pair("la", "lw")) else { return; };
        println!("after4 {}", a.0);
    }
    {
        let (a, _) = (&mk("ta"), mk("tw"));
        println!("after5 {}", a.0);
    }
    {
        let ((a, _), c) = (pair("na", "nw"), mk("nc"));
        println!("after6 {} {}", a.0, c.0);
    }
    {
        let t = pair("pa", "pw");
        let (a, _) = t;
        println!("after7 {}", a.0);
    }
    {
        let mut v = Vec::new();
        for (i, (a, _)) in [pair("f0", "g0"), pair("f1", "g1")].into_iter().enumerate() {
            println!("loop {} {}", i, a.0);
            v.push(a);
        }
        println!("after8 {}", v.len());
    }
    {
        let (x, y) = match 1 { 1 => (mk("m1"), mk("m2")), _ => pair("z", "z") };
        println!("after9 {} {}", x.0, y.0);
    }
    {
        let [a, b, ..] = [mk("s0"), mk("s1"), mk("s2"), mk("s3")];
        println!("after10 {} {}", a.0, b.0);
    }
    {
        let [.., a] = [mk("e0"), mk("e1")];
        println!("after11 {}", a.0);
        let arr = [mk("q0"), mk("q1"), mk("q2")];
        let [first, rest @ ..] = arr;
        println!("after12 {} {}", first.0, rest.len());
    }
}
