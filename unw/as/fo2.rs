struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { x: D, y: D }
fn call<F: FnOnce() -> u32>(f: F) -> u32 { let r = f(); println!("after call"); r }
fn main() {
    let a = D("a"); let b = D("b"); let c = D("c");
    println!("{}", call(move || { let _y = b; drop(c); 1 }));
    drop(a);
    let p = P { x: D("px"), y: D("py") };
    let q = D("q");
    println!("{}", call(move || { let x = p.x; let _k = &q; let _w = &p.y; println!("got {}", x.0); 2 }));
    let r = D("r");
    let bx: Box<dyn FnOnce() -> u32> = Box::new(move || { println!("boxed {}", r.0); 3 });
    println!("{}", bx());
    let s = D("s"); let t = D("t");
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || { let _t = t; if s.0.len() == 1 { panic!("boom"); } 4 }));
    println!("{:?}", res.is_err());
    let u = D("u");
    let f = move || { println!("never {}", u.0); };
    drop(f);
    println!("end");
}
