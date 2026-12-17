struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn mk(n: &'static str) -> D { println!("mk {}", n); D(n) }
fn pair(a: &'static str, b: &'static str) -> (D, D) { (mk(a), mk(b)) }
struct W(D, D, D);
fn main() {
    {
        let (x, _) = pair("a", "w");
        println!("after let1 {}", x.0);
    }
    {
        let (.., y) = (mk("r0"), mk("r1"), mk("y"));
        println!("after let2 {}", y.0);
    }
    {
        let W(p, _, q) = W(mk("p"), mk("x"), mk("q"));
        println!("after let3 {} {}", p.0, q.0);
    }
    {
        let [m, n] = [mk("m"), mk("n")];
        println!("after let4 {} {}", m.0, n.0);
    }
    {
        let t = (mk("t0"), mk("t1"));
        let (u, _) = t;
        println!("after let5 {}", u.0);
    }
    {
        let _ = mk("u");
        println!("after let6");
    }
    {
        let (_, _) = pair("v0", "v1");
        println!("after let7");
    }
}
