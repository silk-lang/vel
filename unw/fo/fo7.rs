struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let d = D("p");
    let f: Box<dyn FnOnce() + std::panic::UnwindSafe> = Box::new(move || { let _ = &d; panic!("boom"); });
    let r = std::panic::catch_unwind(move || f());
    println!("{}", r.is_err());
}
