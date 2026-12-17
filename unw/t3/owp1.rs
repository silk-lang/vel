struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn make(n: u8) -> D { println!("make {}", n); D(n) }
fn pair(n: u8) -> (D, D) { (make(n), make(n + 1)) }
fn main() {
    let mut a = make(1);
    let mut b = make(2);
    let mut i = 0;
    loop {
        let x = make(10 + i);
        i += 1;
        if i < 2 { continue; }
        if i > 3 { break; }
        let _ = x.0;
    }
    let mut v: Vec<D> = Vec::new();
    v = Vec::from([make(20)]);
    let mut o = Some(make(30));
    o = o.map(|d| make(d.0 + 1));
    let mut s = String::from("x");
    s = s.clone() + "y";
    s = format!("{}", s);
    let mut bx: Box<D> = Box::new(make(40));
    bx = Box::new(make(41));
    struct W { d: D }
    let mut w = W { d: make(50) };
    w.d = make(51);
    w = W { d: make(52) };
    let r = &mut w;
    r.d = make(53);
    *r = W { d: make(54) };
    let mut t = (make(60), 1);
    t.0 = make(61);
    let mut arr = [make(70), make(71)];
    arr[1] = make(72);
    arr = [make(73), make(74)];
    println!("{} {} {} {} {} {}", a.0, b.0, s, bx.0, w.d.0, t.0 .0);
    drop((v, o, arr));
}
