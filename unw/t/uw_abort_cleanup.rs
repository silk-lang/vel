// A destructor that panics while the frame is already unwinding aborts.
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); panic!("bomb {}", self.0); } }
fn main() {
    std::panic::set_hook(Box::new(|i| { let p = i.payload(); println!("hook: {}", p.downcast_ref::<&str>().map(|s| s.to_string()).or(p.downcast_ref::<String>().cloned()).unwrap_or("?".into())); }));
    let _o = E(1);
    let r = std::panic::catch_unwind(|| {
        let _a = E(2);
        let _b = Bomb(3);
        let _c = E(4);
        panic!("first");
    });
    println!("unreachable {}", r.is_err());
}
