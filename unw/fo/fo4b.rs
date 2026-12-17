struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
fn run(f: Box<dyn FnOnce() -> String>) -> String { let r = f(); println!("after"); r }
fn run_arg(f: Box<dyn FnOnce(u32, String) -> (u32, String)>) -> (u32, String) { f(7, "x".into()) }
fn main() {
    let a = D("a");
    // Fn closure returning a String
    println!("{}", run(Box::new(move || { format!("{}", a.0) })));
    let b = D("b"); let mut n = 0;
    // FnMut closure
    println!("{}", run(Box::new(move || { n += 1; format!("{} {}", b.0, n) })));
    // FnOnce closure (moves out)
    let c = D("c");
    println!("{}", run(Box::new(move || { let c2 = c; format!("{}", c2.0) })));
    // ZST capture with drop
    let z = Z;
    println!("{}", run(Box::new(move || { let _ = &z; String::from("z") })));
    // args and pair return
    let d = D("d");
    println!("{:?}", run_arg(Box::new(move |x, s| { let _ = &d; (x + 1, s + "y") })));
    // boxed dyn FnOnce never called: dropped normally
    let e = D("e");
    let f: Box<dyn FnOnce()> = Box::new(move || { let _ = &e; });
    drop(f);
    // Box<dyn FnMut> called twice then dropped
    let g = D("g");
    let mut h: Box<dyn FnMut()> = Box::new(move || { println!("g {}", g.0); });
    h(); h(); drop(h);
    // Vec of FnOnce
    let v: Vec<Box<dyn FnOnce()>> = vec![Box::new({ let p = D("p"); move || { let _ = &p; } }), Box::new({ let q = D("q"); move || drop(q) })];
    for f in v { f(); println!("-"); }
    println!("end");
}
