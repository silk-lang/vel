struct D(u32);
impl Drop for D { fn drop(&mut self) { println!("drop D{}", self.0); } }
fn run<F: FnOnce() -> u32>(f: F) -> u32 { println!("run"); f() }
fn main() {
    let a = D(1); let b = D(2);
    let f = move || { let x = a.0; drop(a); x + 10 };
    println!("{}", run(f));
    let g = || b.0 * 2;
    println!("{}", g());
    let c = D(3);
    let h = move || c.0;
    println!("{}", h());
    println!("{}", h());
    let v: Vec<Box<dyn FnOnce() -> String>> = vec![Box::new(|| "one".to_string()), Box::new(move || format!("two{}", D(4).0))];
    for f in v { println!("{}", f()); }
    let opt: Option<Box<dyn FnOnce()>> = Some(Box::new(|| println!("called")));
    if let Some(f) = opt { f(); }
    println!("end");
}
