struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Pair { a: D, b: D }
fn make(n: &'static str) -> D { println!("make {}", n); D(n) }
fn main() {
    let _x = D("x");
    let _y = D("y");
    let p = Pair { b: make("b"), a: make("a") };
    let v = vec![D("v1"), D("v2"), D("v3")];
    let t = (D("t1"), D("t2"));
    let _ = D("underscore");
    let _z = D("z");
    {
        let inner = D("inner");
        let moved = inner;
        println!("scope end {}", moved.0);
    }
    let mut r = D("r1");
    r = D("r2");
    println!("reassigned {}", r.0);
    let bx: Box<dyn std::any::Any> = Box::new(D("boxed"));
    let o = Some(D("opt"));
    if let Some(ref d) = o { println!("peek {}", d.0); }
    std::mem::drop(t);
    let arr = [D("a1"), D("a2")];
    let [first, _] = arr;
    println!("first {}", first.0);
    let _tmp = make("temp").0;
    println!("{}", make("expr").0);
    match make("scrut") { D(n) => println!("matched {}", n) }
    let _ = (bx, v, p, o);
    println!("end");
}
