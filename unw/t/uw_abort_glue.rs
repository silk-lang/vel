// A destructor panicking inside drop glue that already runs during unwinding aborts.
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); panic!("bomb {}", self.0); } }
fn main() {
    std::panic::set_hook(Box::new(|i| { let p = i.payload(); println!("hook: {}", p.downcast_ref::<&str>().map(|s| s.to_string()).or(p.downcast_ref::<String>().cloned()).unwrap_or("?".into())); }));
    let r = std::panic::catch_unwind(|| {
        let _a = E(1);
        let v = vec![Bomb(2), Bomb(3), Bomb(4)];
        let _c = E(5);
        drop(v);
    });
    println!("unreachable {}", r.is_err());
}
