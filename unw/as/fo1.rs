struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn call<F: FnOnce() -> u32>(f: F) -> u32 { let r = f(); println!("after call"); r }
fn main() {
    let a = D("a"); let b = D("b");
    let f = move || { let _x = &a; println!("in"); let _y = b; 1 };
    println!("{}", call(f));
}
