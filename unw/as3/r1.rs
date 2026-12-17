use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct G<T>(Option<T>);
impl<T> Future for G<T> where T: Unpin {
    type Output = T;
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<T> { Poll::Ready(self.0.take().unwrap()) }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut g = G(Some(3u8));
    println!("{:?}", Pin::new(&mut g).poll(&mut cx));
}
