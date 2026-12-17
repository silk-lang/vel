use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};
struct Counter(AtomicUsize);
impl Wake for Counter {
    fn wake(self: Arc<Self>) { self.0.fetch_add(1, Ordering::SeqCst); }
}
struct Twice(u32);
impl Future for Twice {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        if self.0 >= 2 { Poll::Ready(self.0 * 10) } else { self.0 += 1; cx.waker().wake_by_ref(); Poll::Pending }
    }
}
fn block_on<F: Future>(f: F) -> F::Output {
    let c = Arc::new(Counter(AtomicUsize::new(0)));
    let waker = Waker::from(c.clone());
    let mut cx = Context::from_waker(&waker);
    let mut f = Box::pin(f);
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            println!("wakes={} strong={}", c.0.load(Ordering::SeqCst), Arc::strong_count(&c));
            return v;
        }
    }
}
fn main() {
    println!("{}", block_on(Twice(0)));
    let b0 = Box::pin(Twice(1)); let b: Pin<Box<dyn Future<Output = u32>>> = b0;
    println!("{}", block_on(b));
    let w2 = Waker::noop().clone();
    let mut cx = Context::from_waker(&w2);
    let mut t = Twice(5);
    println!("{:?}", Pin::new(&mut t).poll(&mut cx));
    println!("{:?}", std::future::ready(7).await_free());
}
trait AF { fn await_free(self) -> Poll<i32>; }
impl AF for std::future::Ready<i32> { fn await_free(mut self) -> Poll<i32> { let mut cx = Context::from_waker(Waker::noop()); Pin::new(&mut self).poll(&mut cx) } }
