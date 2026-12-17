// Overwrite drop panics, then the new value's destructor panics during cleanup: abort.
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Bomb(u32);
impl Drop for Bomb { fn drop(&mut self) { println!("drop Bomb{}", self.0); panic!("bomb {}", self.0); } }
fn main() {
    std::panic::set_hook(Box::new(|i| { let p = i.payload(); println!("hook: {}", p.downcast_ref::<&str>().map(|s| s.to_string()).or(p.downcast_ref::<String>().cloned()).unwrap_or("?".into())); }));
    let r = std::panic::catch_unwind(|| {
        let mut b = Bomb(1);
        let _g = E(2);
        b = Bomb(3);
        println!("unreachable {}", b.0);
    });
    println!("unreachable {}", r.is_err());
}
