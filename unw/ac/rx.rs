use std::sync::Arc;
struct Cache(usize);
impl Cache { fn new(p: &Arc<u8>) -> Cache { Cache(**p as usize) } }
type F = Box<dyn Fn() -> Cache + Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>;
fn mk(f: F) -> usize { f().0 }
fn main() {
    let p = Arc::new(3u8);
    let create = Box::new(move || Cache::new(&p));
    println!("{}", mk(create));
}
