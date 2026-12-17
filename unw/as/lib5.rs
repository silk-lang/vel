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
trait My { fn mp(self: Pin<&mut Self>) -> u32; }
impl My for Twice { fn mp(self: Pin<&mut Self>) -> u32 { println!("mp"); 4 } }
fn main() {
    let mut t = Twice(0);
    let mut cx = Context::from_waker(Waker::noop());
    let p = Pin::new(&mut t);
    println!("{}", p.mp());
    let p = Pin::new(&mut t);
    println!("{:?}", p.poll(&mut cx));
}
