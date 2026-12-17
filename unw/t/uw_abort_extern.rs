// A panic escaping an `extern "C" fn` aborts.
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
extern "C" fn boom(x: u32) -> u32 { let _g = E(2); if x > 0 { panic!("boom {}", x); } x }
fn main() {
    std::panic::set_hook(Box::new(|i| { let p = i.payload(); println!("hook: {}", p.downcast_ref::<&str>().map(|s| s.to_string()).or(p.downcast_ref::<String>().cloned()).unwrap_or("?".into())); }));
    let _o = E(1);
    let r = std::panic::catch_unwind(|| boom(std::hint::black_box(3)));
    println!("unreachable {}", r.is_err());
}
