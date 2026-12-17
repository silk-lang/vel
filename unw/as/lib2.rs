use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Wake, Waker};
struct Counter(AtomicUsize);
impl Wake for Counter {
    fn wake(self: Arc<Self>) { println!("wake"); self.0.fetch_add(1, Ordering::SeqCst); }
}
fn main() {
    let c = Arc::new(Counter(AtomicUsize::new(0)));
    println!("a");
    let waker = Waker::from(c.clone());
    println!("b {}", Arc::strong_count(&c));
    waker.wake_by_ref();
    println!("c {}", c.0.load(Ordering::SeqCst));
    let w2 = waker.clone();
    println!("d {}", Arc::strong_count(&c));
    w2.wake();
    println!("e {}", Arc::strong_count(&c));
    drop(waker);
    println!("f {} {}", Arc::strong_count(&c), c.0.load(Ordering::SeqCst));
}
