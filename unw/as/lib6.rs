use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Twice(u32);
impl Future for Twice {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> { Poll::Ready(self.0) }
}
fn block_on<F: Future>(f: F) -> F::Output {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = Box::pin(f);
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } }
}
fn main() {
    let b0 = Box::pin(Twice(1));
    println!("{}", block_on(b0));
    let b: Pin<Box<dyn Future<Output = u32>>> = Box::pin(Twice(2));
    println!("{}", block_on(b));
}
