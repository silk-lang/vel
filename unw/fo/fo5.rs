struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn run(f: Box<dyn FnOnce()>) { f(); println!("after"); }
fn run2(f: Box<dyn FnOnce() -> u32>) -> u32 { f() }
fn main() {
    let c = D("c");
    run(Box::new(move || { let c2 = c; println!("in {}", c2.0); }));
    let c = D("c2");
    println!("{}", run2(Box::new(move || { let c2 = c; c2.0.len() as u32 })));
}
