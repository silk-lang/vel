use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Twice(u32);
impl Future for Twice {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        println!("poll {}", self.0);
        if self.0 >= 2 { Poll::Ready(self.0 * 10) } else { self.0 += 1; cx.waker().wake_by_ref(); Poll::Pending }
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    println!("a");
    let mut t = Twice(0);
    println!("{:?}", Pin::new(&mut t).poll(&mut cx));
    let mut f = Box::pin(Twice(0));
    println!("{:?}", f.as_mut().poll(&mut cx));
}
