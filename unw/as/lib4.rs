use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Twice(u32);
impl Future for Twice {
    type Output = u32;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        println!("in poll");
        Poll::Ready(3)
    }
}
fn direct(p: Pin<&mut Twice>) { println!("direct {}", p.0); }
fn main() {
    let mut t = Twice(0);
    direct(Pin::new(&mut t));
    let mut cx = Context::from_waker(Waker::noop());
    let r = Twice::poll(Pin::new(&mut t), &mut cx);
    println!("{:?}", r);
    println!("{:?}", Pin::new(&mut t).poll(&mut cx));
}
