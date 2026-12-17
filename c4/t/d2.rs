struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { a: D, b: D }
fn main() {
    { let t = (D("t1"), D("t2")); let (x, _) = t; println!("x {}", x.0); }
    println!("--");
    { let p = P { a: D("pa"), b: D("pb") }; let P { a, .. } = p; println!("a {}", a.0); }
    println!("--");
    { let arr = [D("a1"), D("a2"), D("a3")]; let [_, mid, _] = arr; println!("mid {}", mid.0); }
    println!("--");
    { let arr = [D("b1"), D("b2"), D("b3")]; let [f, ..] = arr; println!("f {}", f.0); }
    println!("--");
    { let arr = [D("c1"), D("c2"), D("c3")]; let [.., l] = arr; println!("l {}", l.0); }
    println!("--");
    { let arr = [D("d1"), D("d2"), D("d3")]; let [f, rest @ ..] = arr; println!("f {} {}", f.0, rest.len()); }
    println!("--");
    { let arr = [D("e1"), D("e2")]; match arr { [x, _] => println!("m {}", x.0) } }
    println!("--");
    { let arr = [D("g1"), D("g2")]; let x = arr[0..1].len(); let [_, y] = arr; println!("{} {}", x, y.0); }
}
